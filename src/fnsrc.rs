//! ADLC DR (#48, DR20): the sidecar of function source texts.
//!
//! JS answers `String(f)` with the source text of `f`. The compiled Python keeps no such text, and
//! the emitted module must not change, so the compiler writes the texts to a sidecar beside the
//! module (`<stem>.crabpot-src.json`), which the runtime reads when a function is converted.
//!
//! Two halves, both sound-or-silent (an entry is written only when it is certain, never guessed):
//! - the text: the span of the function (or class) node in the TypeScript source, with every
//!   TypeScript-only range replaced as Node 26.13's type stripper replaces it (DR20.2). The
//!   ranges come from the AST (its `Debug` form is walked, so no node kind is skipped by
//!   accident). A TypeScript node the walk does not know writes no entry, and the stripped text
//!   must parse as plain JavaScript, or no entry is written either;
//! - the identity: the final module text is scanned for every `def`, `async def` and `class`
//!   (indentation-scoped, strings included, DR20.4a). An entry is written only for a name the
//!   scan sees exactly once, with the line CPython gives that header.

use std::cell::OnceCell;
use std::collections::{HashMap, HashSet};

use oxc_allocator::Allocator;
use oxc_ast::ast::Program;
use oxc_parser::{ParseOptions, Parser};
use oxc_span::{GetSpan, SourceType, Span};

use crate::pyfmt::py_nfkc;

/// What a recorded node is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FnKind {
    /// A function declaration (`function f() {}`, `async function`, `function*`).
    Function,
    /// An arrow function, bound to a module `const` or lowered to a nested `def`.
    Arrow,
    /// A class declaration.
    Class,
}

/// The lowering's note of one function value or class it wrote as a `def` or a `class`.
#[derive(Clone, Debug)]
pub struct FnRecord {
    /// The Python name of the `def` or `class` (its last qualname component).
    pub leaf: String,
    /// The TypeScript node's span.
    pub span: Span,
    pub kind: FnKind,
    /// Written at module level: its qualname is its name.
    pub module_level: bool,
    /// J105-FM2b (FM1 spec 2.2, 5.2): its JS `length`, the count of its parameters before the
    /// first one with a default (the rest parameter not counted), from the syntax; `None` for a
    /// class.
    pub length: Option<u32>,
}

/// The sidecar for one module: `Some(json)` when at least one entry is certain.
pub fn sidecar(
    source: &str,
    program: &Program<'_>,
    records: &[FnRecord],
    code: &str,
    source_sha256: &str,
) -> Option<String> {
    if records.is_empty() {
        return None;
    }
    let known = Known::of(records, scan(code));
    // J105-G1F: the functions a class extends.
    let heritage: HashSet<&str> = code
        .split("_js_cls_heritage(")
        .skip(1)
        .filter_map(|rest| rest.split_once(", ").map(|(leaf, _)| leaf))
        .collect();
    let mut entries: Vec<Entry> = Vec::new();
    // Per top-level statement, the parsed form of its AST, made only when a record lies in it, and its functions.
    let trees: Vec<OnceCell<Option<Tree>>> = program.body.iter().map(|_| OnceCell::new()).collect();
    let mut places: HashMap<usize, HashMap<At, Place<'_>>> = HashMap::new();
    for record in records {
        // J105-G1F: a function a class extends is looked for harder: the runtime reads its `name`.
        let found = resolve(record, &known).or_else(|| {
            let harder = heritage.contains(record.leaf.as_str());
            harder.then(|| resolve_in(record, records, &known))?
        });
        let Some((qualname, line)) = found else {
            continue;
        };
        // The statement that holds it: the last to start of those that do before it.
        let started = program
            .body
            .partition_point(|s| s.span().start <= record.span.start);
        let Some(index) = started
            .checked_sub(1)
            .filter(|&i| record.span.end <= program.body[i].span().end)
        else {
            continue;
        };
        let tree = trees[index].get_or_init(|| Tree::parse(&format!("{:?}", program.body[index])));
        let Some(tree) = tree else { continue };
        let place = places
            .entry(index)
            .or_insert_with(|| tree.functions())
            .get(&at_of(record));
        let text = place.and_then(|p| text(p.node, source, record));
        // J105-FM2b: the face (`name`, `length`) of a function whose text is not certain is
        // still written; such an entry gives no text (`String(f)` stays refused).
        let name = place.and_then(|p| face_name(p, source, record));
        if text.is_none() && (name.is_none() || record.length.is_none()) {
            continue;
        }
        entries.push(Entry {
            start: record.span.start,
            line,
            python: py_nfkc(&qualname),
            text,
            name,
            length: record.length,
        });
    }
    // One qualname, one entry: two records that resolved to the same one are both dropped.
    let mut seen: HashMap<&str, usize> = HashMap::new();
    for e in &entries {
        *seen.entry(&e.python).or_insert(0) += 1;
    }
    let mut keep: Vec<&Entry> = entries
        .iter()
        .filter(|e| seen[e.python.as_str()] == 1)
        .collect();
    keep.sort_by_key(|e| (e.start, e.line));
    if keep.is_empty() {
        return None;
    }
    let mut json = format!(
        "{{\"crabpot_function_sources\": 1, \"source_sha256\": \"{source_sha256}\", \"functions\": [\n"
    );
    for (i, e) in keep.iter().enumerate() {
        if i > 0 {
            json.push_str(",\n");
        }
        json.push_str(&format!(
            "{{\"qualname\": {}, \"line\": {}, \"text\": {}",
            json_str(&e.python),
            e.line,
            e.text.as_deref().map_or("null".to_string(), json_str)
        ));
        if let Some(name) = &e.name {
            json.push_str(&format!(", \"name\": {}", json_str(name)));
        }
        if let Some(length) = e.length {
            json.push_str(&format!(", \"length\": {length}"));
        }
        json.push('}');
    }
    json.push_str("\n]}\n");
    Some(json)
}

/// One entry of the sidecar: where its node starts, its `def` line and qualname, its source text
/// (when certain) and its face (J105-FM2b).
struct Entry {
    start: u32,
    line: usize,
    /// The qualname as CPython keeps it, in NFKC.
    python: String,
    text: Option<String>,
    name: Option<String>,
    length: Option<u32>,
}

/// The sidecar's file beside a module's `file`: `<stem>.crabpot-src.json`, the stem being the
/// file name up to its first `.`.
pub fn sidecar_file(file: &str) -> String {
    let (dir, name) = match file.rfind('/') {
        Some(at) => (&file[..=at], &file[at + 1..]),
        None => ("", file),
    };
    let stem = name.split('.').next().unwrap_or(name);
    format!("{dir}{stem}.crabpot-src.json")
}

/// A JSON string literal (UTF-8, no `\u` escape but for control characters).
fn json_str(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

// ------------------------------------------------------------------------------ the scan

/// One `def`, `async def` or `class` token of the module text.
#[derive(Debug)]
struct Token {
    qualname: String,
    leaf: String,
    /// CPython's line for the header (the first decorator's, when decorated).
    line: usize,
    /// The token starts its line (a real header, unless inside a string).
    header: bool,
}

/// A letter of a Python name. The compiler writes any other letter outside ASCII in strings and comments only, so
/// each counts (a combining mark is a letter of a name, and no `char::is_alphanumeric`).
fn is_ident(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || !c.is_ascii()
}

/// The identifier that starts `text`.
fn ident_at(text: &str) -> &str {
    let end = text
        .char_indices()
        .find(|&(_, c)| !is_ident(c))
        .map_or(text.len(), |(i, _)| i);
    &text[..end]
}

/// Every `def` and `class` token of `code`, with the qualname the indentation gives it. A token
/// in a string, a comment or a docstring counts too (an over-approximation, which only ever takes
/// an entry away).
fn scan(code: &str) -> Vec<Token> {
    let lines: Vec<&str> = code.split('\n').collect();
    let mut tokens = Vec::new();
    // (indent, is a def, name)
    let mut stack: Vec<(usize, bool, String)> = Vec::new();
    let mut triple: Option<&str> = None;
    for (i, line) in lines.iter().enumerate() {
        let trimmed = line.trim_start_matches(' ');
        let indent = line.len() - trimmed.len();
        let in_string = triple.is_some();
        let code_line = !in_string && !trimmed.is_empty() && !trimmed.starts_with('#');
        if code_line {
            while stack.last().is_some_and(|(at, _, _)| *at >= indent) {
                stack.pop();
            }
        }
        // The header of this line, when it starts with `def`, `async def` or `class`.
        let mut header_end = 0;
        if code_line {
            let (keyword, rest) = if let Some(rest) = trimmed.strip_prefix("async def ") {
                (Some(true), rest)
            } else if let Some(rest) = trimmed.strip_prefix("def ") {
                (Some(true), rest)
            } else if let Some(rest) = trimmed.strip_prefix("class ") {
                (Some(false), rest)
            } else {
                (None, "")
            };
            if let Some(is_def) = keyword {
                let rest_trim = rest.trim_start();
                let name = ident_at(rest_trim);
                if !name.is_empty() {
                    let mut first = i;
                    while first > 0 {
                        let before = lines[first - 1];
                        let t = before.trim_start_matches(' ');
                        if t.starts_with('@') && before.len() - t.len() == indent {
                            first -= 1;
                        } else {
                            break;
                        }
                    }
                    tokens.push(Token {
                        qualname: qualname(&stack, name),
                        leaf: name.to_string(),
                        line: first + 1,
                        header: true,
                    });
                    stack.push((indent, is_def, name.to_string()));
                    header_end = line.len() - rest_trim.len() + name.len();
                }
            }
        }
        // Every other `def NAME` / `class NAME` of the line: not a header.
        let bytes: Vec<(usize, char)> = line.char_indices().collect();
        for k in 0..bytes.len() {
            let (at, _) = bytes[k];
            if at < header_end {
                continue;
            }
            let rest = &line[at..];
            let word = if rest.starts_with("def") {
                "def"
            } else if rest.starts_with("class") {
                "class"
            } else {
                continue;
            };
            let before_ok = k == 0 || !is_ident(bytes[k - 1].1);
            let after = &rest[word.len()..];
            if !before_ok || !after.starts_with([' ', '\t']) {
                continue;
            }
            let name = ident_at(after.trim_start());
            if name.is_empty() || name.starts_with(|c: char| c.is_ascii_digit()) {
                continue;
            }
            tokens.push(Token {
                qualname: qualname(&stack, name),
                leaf: name.to_string(),
                line: i + 1,
                header: false,
            });
        }
        // Triple-quoted strings open and close across lines.
        let mut at = 0;
        while at < line.len() {
            let rest = &line[at..];
            match triple {
                None => {
                    if rest.starts_with('#') {
                        break;
                    }
                    if rest.starts_with("\"\"\"") {
                        triple = Some("\"\"\"");
                        at += 3;
                    } else if rest.starts_with("'''") {
                        triple = Some("'''");
                        at += 3;
                    } else if rest.starts_with(['"', '\'']) {
                        // An ordinary one-line string: a triple quote inside it opens nothing.
                        at += single_line_string(rest);
                    } else {
                        at += rest.chars().next().map_or(1, char::len_utf8);
                    }
                }
                Some(delim) => {
                    if rest.starts_with(delim) {
                        triple = None;
                        at += 3;
                    } else {
                        at += rest.chars().next().map_or(1, char::len_utf8);
                    }
                }
            }
        }
    }
    tokens
}

/// The byte length of the one-line string literal that starts `rest` (at its opening quote): up
/// to and including the closing quote, a backslash escaping the next character, or to the end of
/// the line when it is not closed there.
fn single_line_string(rest: &str) -> usize {
    let mut chars = rest.char_indices();
    let (_, quote) = chars.next().unwrap_or((0, '"'));
    while let Some((at, c)) = chars.next() {
        if c == '\\' {
            chars.next();
        } else if c == quote {
            return at + 1;
        }
    }
    rest.len()
}

fn qualname(stack: &[(usize, bool, String)], name: &str) -> String {
    let mut out = String::new();
    for (_, is_def, n) in stack {
        out.push_str(n);
        out.push_str(if *is_def { ".<locals>." } else { "." });
    }
    out.push_str(name);
    out
}

/// The tokens of the scan and the records, by name.
struct Known<'r> {
    tokens: HashMap<String, Vec<Token>>,
    records: HashMap<&'r str, Vec<&'r FnRecord>>,
}

impl<'r> Known<'r> {
    fn of(records: &'r [FnRecord], scanned: Vec<Token>) -> Self {
        let mut tokens: HashMap<String, Vec<Token>> = HashMap::new();
        for token in scanned {
            tokens.entry(token.leaf.clone()).or_default().push(token);
        }
        let mut by_leaf: HashMap<&str, Vec<&FnRecord>> = HashMap::new();
        for record in records {
            by_leaf.entry(&record.leaf).or_default().push(record);
        }
        Known {
            tokens,
            records: by_leaf,
        }
    }

    fn tokens(&self, leaf: &str) -> &[Token] {
        self.tokens.get(leaf).map_or(&[], Vec::as_slice)
    }

    fn records(&self, leaf: &str) -> &[&'r FnRecord] {
        self.records.get(leaf).map_or(&[], Vec::as_slice)
    }
}

/// The qualname and the header line of a record, when the scan identifies it for certain.
fn resolve(record: &FnRecord, known: &Known<'_>) -> Option<(String, usize)> {
    let same = known.tokens(&record.leaf);
    // A token that is no header (in a string, say) with this name could be anything.
    if same.iter().any(|t| !t.header) {
        return None;
    }
    if record.module_level {
        let top: Vec<&Token> = same.iter().filter(|t| t.qualname == record.leaf).collect();
        return match top.as_slice() {
            [t] => Some((t.qualname.clone(), t.line)),
            _ => None,
        };
    }
    // Nested: the one header of that name written inside a function, for a name that no other
    // recorded node of a different span shares.
    if known
        .records(&record.leaf)
        .iter()
        .any(|o| o.span != record.span || o.module_level != record.module_level)
    {
        return None;
    }
    let inner: Vec<&Token> = same
        .iter()
        .filter(|t| t.qualname.contains("<locals>"))
        .collect();
    match inner.as_slice() {
        [t] => Some((t.qualname.clone(), t.line)),
        _ => None,
    }
}

/// J105-G1F: a nested record whose name other functions share: the one header of that name written
/// directly inside the `def` of the innermost recorded function around it, when that one is certain
/// and holds no other record of the name directly.
fn resolve_in(record: &FnRecord, all: &[FnRecord], known: &Known<'_>) -> Option<(String, usize)> {
    let around = |r: &FnRecord| {
        all.iter()
            .filter(|o| {
                o.span != r.span && o.span.start <= r.span.start && r.span.end <= o.span.end
            })
            .min_by_key(|o| o.span.end - o.span.start)
            .map(|o| o.span)
    };
    if record.module_level || known.tokens(&record.leaf).iter().any(|t| !t.header) {
        return None;
    }
    let outer = around(record)?;
    if known
        .records(&record.leaf)
        .iter()
        .any(|o| o.span != record.span && around(o) == Some(outer))
    {
        return None;
    }
    let outer = all.iter().find(|o| o.span == outer)?;
    let (scope, _) = resolve(outer, known).or_else(|| resolve_in(outer, all, known))?;
    let qualname = format!("{scope}.<locals>.{}", record.leaf);
    let same = known.tokens(&record.leaf);
    let mut found = same.iter().filter(|t| t.qualname == qualname);
    match (found.next(), found.next()) {
        (Some(t), None) => Some((qualname, t.line)),
        _ => None,
    }
}

// ------------------------------------------------------------------------------ the AST, as text

/// A parsed `Debug` form of an AST node (`{:?}`: `Name { field: value, .. }`, `Name(values)`,
/// `[values]`, a string or a bare token).
#[derive(Debug)]
enum V {
    Node(N),
    Tuple(Vec<V>),
    List(Vec<V>),
    Tok(String),
}

#[derive(Debug)]
struct N {
    name: String,
    fields: Vec<(String, V)>,
}

impl N {
    fn get(&self, key: &str) -> Option<&V> {
        self.fields.iter().find(|(k, _)| k == key).map(|(_, v)| v)
    }

    fn flag(&self, key: &str) -> bool {
        matches!(self.get(key), Some(V::Tok(t)) if t == "true")
    }

    /// The field is `None`.
    fn is_none(&self, key: &str) -> bool {
        matches!(self.get(key), Some(V::Tok(t)) if t == "None")
    }

    fn span(&self) -> Option<(usize, usize)> {
        span_of(self.get("span")?)
    }
}

/// The span of a value: a `Span { start, end }` itself, or of the node it wraps.
fn span_of(v: &V) -> Option<(usize, usize)> {
    match v {
        V::Node(n) if n.name == "Span" => {
            let num = |k: &str| match n.get(k) {
                Some(V::Tok(t)) => t.parse::<usize>().ok(),
                _ => None,
            };
            Some((num("start")?, num("end")?))
        }
        V::Node(n) => n.span(),
        V::Tuple(items) if items.len() == 1 => span_of(&items[0]),
        _ => None,
    }
}

/// The node a value is (through the `Some(..)` and enum wrappers).
fn node_of(v: &V) -> Option<&N> {
    match v {
        V::Node(n) => Some(n),
        V::Tuple(items) if items.len() == 1 => node_of(&items[0]),
        _ => None,
    }
}

struct Reader<'a> {
    b: &'a [u8],
    i: usize,
    text: &'a str,
}

impl<'a> Reader<'a> {
    fn ws(&mut self) {
        while self.i < self.b.len() && matches!(self.b[self.i], b' ' | b'\n' | b'\t') {
            self.i += 1;
        }
    }

    fn peek(&self) -> Option<u8> {
        self.b.get(self.i).copied()
    }

    fn token(&mut self) -> &'a str {
        let start = self.i;
        while self.i < self.b.len()
            && !matches!(
                self.b[self.i],
                b' ' | b'\n' | b'\t' | b',' | b'(' | b')' | b'[' | b']' | b'{' | b'}'
            )
        {
            self.i += 1;
        }
        &self.text[start..self.i]
    }

    fn value(&mut self, depth: usize) -> Option<V> {
        if depth > 1200 {
            return None;
        }
        self.ws();
        match self.peek()? {
            b'"' => {
                self.i += 1;
                let start = self.i;
                while self.i < self.b.len() && self.b[self.i] != b'"' {
                    if self.b[self.i] == b'\\' {
                        self.i += 1;
                    }
                    self.i += 1;
                }
                self.text.get(start..self.i)?;
                self.i += 1;
                Some(V::Tok("\"str\"".to_string()))
            }
            b'\'' => {
                self.i += 1;
                while self.i < self.b.len() && self.b[self.i] != b'\'' {
                    if self.b[self.i] == b'\\' {
                        self.i += 1;
                    }
                    self.i += 1;
                }
                self.i += 1;
                Some(V::Tok("'char'".to_string()))
            }
            b'[' => {
                self.i += 1;
                Some(V::List(self.items(b']', depth)?))
            }
            b'(' => {
                self.i += 1;
                let items = self.items(b')', depth)?;
                Some(V::Tuple(items))
            }
            _ => {
                let name = self.token();
                if name.is_empty() {
                    return None;
                }
                self.ws();
                match self.peek() {
                    Some(b'{') => {
                        self.i += 1;
                        let mut fields = Vec::new();
                        loop {
                            self.ws();
                            if self.peek()? == b'}' {
                                self.i += 1;
                                break;
                            }
                            let key_start = self.i;
                            while self.peek()? != b':' {
                                self.i += 1;
                            }
                            let key = self.text.get(key_start..self.i)?.trim().to_string();
                            self.i += 1;
                            let v = self.value(depth + 1)?;
                            fields.push((key, v));
                            self.ws();
                            if self.peek()? == b',' {
                                self.i += 1;
                            }
                        }
                        Some(V::Node(N {
                            name: name.to_string(),
                            fields,
                        }))
                    }
                    Some(b'(') => {
                        self.i += 1;
                        let mut items = self.items(b')', depth)?;
                        if name == "Vec" && items.len() == 1 && matches!(items[0], V::List(_)) {
                            return Some(items.remove(0));
                        }
                        Some(V::Tuple(items))
                    }
                    _ => {
                        // a flags value prints as `G | I`
                        let mut tok = name.to_string();
                        while self.peek() == Some(b'|') {
                            self.i += 1;
                            self.ws();
                            tok.push('|');
                            tok.push_str(self.token());
                            self.ws();
                        }
                        Some(V::Tok(tok))
                    }
                }
            }
        }
    }

    fn items(&mut self, close: u8, depth: usize) -> Option<Vec<V>> {
        let mut items = Vec::new();
        loop {
            self.ws();
            if self.peek()? == close {
                self.i += 1;
                return Some(items);
            }
            items.push(self.value(depth + 1)?);
            self.ws();
            if self.peek()? == b',' {
                self.i += 1;
            }
        }
    }
}

/// The parsed AST of one top-level statement.
struct Tree {
    root: V,
}

impl Tree {
    fn parse(debug: &str) -> Option<Tree> {
        let mut reader = Reader {
            b: debug.as_bytes(),
            i: 0,
            text: debug,
        };
        let root = reader.value(0)?;
        reader.ws();
        if reader.i != debug.len() {
            return None;
        }
        Some(Tree { root })
    }

    /// Each function and class of the statement, by kind and span (the first in source order).
    fn functions(&self) -> HashMap<At, Place<'_>> {
        let mut found = HashMap::new();
        places(&self.root, None, &mut found);
        found
    }
}

/// A function's kind and span.
type At = (&'static str, usize, usize);

fn at_of(record: &FnRecord) -> At {
    let kind = match record.kind {
        FnKind::Function => "Function",
        FnKind::Arrow => "ArrowFunctionExpression",
        FnKind::Class => "Class",
    };
    (kind, record.span.start as usize, record.span.end as usize)
}

/// A function's node and where it stands: the nearest parent that is not a parenthesis or a TypeScript-only wrapper
/// (Node's type stripper blanks `as T`, `satisfies T` and `!`, so the function stands where they stood), with the field
/// that holds it.
struct Place<'t> {
    node: &'t N,
    parent: Option<(&'t N, &'t str)>,
}

fn places<'t>(v: &'t V, parent: Option<(&'t N, &'t str)>, found: &mut HashMap<At, Place<'t>>) {
    match v {
        V::Node(n) => {
            let kind = ["Function", "ArrowFunctionExpression", "Class"]
                .into_iter()
                .find(|k| *k == n.name);
            if let Some(kind) = kind
                && let Some((start, end)) = n.span()
            {
                let place = Place { node: n, parent };
                found.entry((kind, start, end)).or_insert(place);
            }
            let wraps = matches!(
                n.name.as_str(),
                "ParenthesizedExpression"
                    | "TSAsExpression"
                    | "TSSatisfiesExpression"
                    | "TSNonNullExpression"
            );
            for (key, field) in &n.fields {
                let through = wraps && key == "expression";
                let at = if through { parent } else { Some((n, &**key)) };
                places(field, at, found);
            }
        }
        V::Tuple(items) | V::List(items) => items.iter().for_each(|i| places(i, parent, found)),
        V::Tok(_) => {}
    }
}

/// The text of the record: its span of the source, the TypeScript-only ranges blanked.
fn text(node: &N, source: &str, record: &FnRecord) -> Option<String> {
    let (mut start, end) = (record.span.start as usize, record.span.end as usize);
    let mut walk = Walk {
        source,
        ranges: Vec::new(),
    };
    match record.kind {
        FnKind::Function => {
            let at = &source[start..];
            if !(at.starts_with("function") || at.starts_with("async")) {
                return None;
            }
            if node.flag("declare") || !node.is_none("this_param") || node.is_none("body") {
                return None;
            }
            if !matches!(node.get("type"), Some(V::Tok(t)) if t == "FunctionDeclaration" || t == "FunctionExpression")
            {
                return None;
            }
        }
        FnKind::Class => {
            if !source[start..].starts_with("class") {
                return None;
            }
            if node.flag("abstract") || node.flag("declare") {
                return None;
            }
        }
        FnKind::Arrow => {
            // The text of an arrow starts at its parameters (or at `async`): its type
            // parameters, blanked, are not part of it.
            if let Some(tp) = node.get("type_parameters").and_then(node_of)
                && !node.is_none("type_parameters")
                && !node.flag("async")
            {
                let (_, tp_end) = tp.span()?;
                let gap = source.get(tp_end..end)?;
                let skip = gap.len() - gap.trim_start_matches([' ', '\t', '\n', '\r']).len();
                if !gap[skip..].starts_with('(') || gap[..skip].contains('\n') {
                    return None;
                }
                start = tp_end + skip;
            }
        }
    }
    walk.node(node).ok()?;
    // an arrow's own type parameters lie before its text
    walk.ranges.retain(|r| r.1 > start);
    let text = blank(source, start, end, walk.ranges)?;
    parses_as_js(&text).then_some(text)
}

/// J105-FM2b (FM1 spec 2.2, 5.1): the function's JS `name`, by ECMAScript's rules from the
/// syntax: its own name, `default` for an anonymous `export default function`, else the name
/// NamedEvaluation gives it from where it stands (a binding, an assignment to a name, a
/// property key, a default value), else `''` where it stands in a place that names nothing
/// (an argument, an array element, a return, an operand). `None` (no face: reading `name`
/// stays a loud stop) for a class and for any place these rules do not list.
fn face_name(place: &Place<'_>, source: &str, record: &FnRecord) -> Option<String> {
    let node = place.node;
    if record.kind == FnKind::Class {
        return None;
    }
    if record.kind == FnKind::Function {
        if !node.is_none("id") {
            return ident(source, node.get("id").and_then(node_of)?);
        }
        match node.get("type") {
            Some(V::Tok(t)) if t == "FunctionDeclaration" => return Some("default".into()),
            Some(V::Tok(t)) if t == "FunctionExpression" => {}
            _ => return None,
        }
    }
    let (parent, key) = place.parent?;
    named_by(source, parent, key)
}

/// The source text of an identifier node, when it is a plain one (no escape).
fn ident(source: &str, n: &N) -> Option<String> {
    let (a, b) = n.span()?;
    let text = source.get(a..b)?;
    // An escape (`\u0041bc`) is the letter it names (J105-LMX3).
    let mut name = String::new();
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        rest = &rest[c.len_utf8()..];
        if c != '\\' {
            let letter = matches!(c, '_' | '$' | '#') || c.is_ascii_alphanumeric();
            if !letter && (c.is_ascii() || c.is_whitespace()) {
                return None;
            }
            name.push(c);
            continue;
        }
        let hex = rest.strip_prefix('u')?;
        let (digits, after) = match hex.strip_prefix('{') {
            Some(open) => open.split_once('}')?,
            None => hex.split_at_checked(4)?,
        };
        name.push(char::from_u32(u32::from_str_radix(digits, 16).ok()?)?);
        rest = after;
    }
    (!name.is_empty()).then_some(name)
}

/// The name a function value standing in `parent`'s field `key` gets (`face_name`).
fn named_by(source: &str, parent: &N, key: &str) -> Option<String> {
    let field = |k: &str| parent.get(k).and_then(node_of);
    let tok = |k: &str| match parent.get(k) {
        Some(V::Tok(t)) => Some(t.as_str()),
        _ => None,
    };
    // A binding target: its name, or `''` for a destructuring pattern (no NamedEvaluation).
    let target = |n: &N| match n.name.as_str() {
        "BindingIdentifier" | "IdentifierReference" => ident(source, n),
        "ObjectPattern" | "ArrayPattern" | "ObjectAssignmentTarget" | "ArrayAssignmentTarget" => {
            Some(String::new())
        }
        _ => None,
    };
    match (parent.name.as_str(), key) {
        ("VariableDeclarator", "init") => target(field("id")?),
        ("AssignmentExpression", "right") => match tok("operator")? {
            "Assign" | "LogicalAnd" | "LogicalOr" | "LogicalNullish" => {
                let left = field("left")?;
                match left.name.as_str() {
                    "IdentifierReference" => ident(source, left),
                    "StaticMemberExpression"
                    | "ComputedMemberExpression"
                    | "PrivateFieldExpression"
                    | "ObjectAssignmentTarget"
                    | "ArrayAssignmentTarget" => Some(String::new()),
                    _ => None,
                }
            }
            "Addition" | "Subtraction" | "Multiplication" | "Division" | "Remainder"
            | "Exponential" | "ShiftLeft" | "ShiftRight" | "ShiftRightZeroFill" | "BitwiseOR"
            | "BitwiseXOR" | "BitwiseAnd" => Some(String::new()),
            _ => None,
        },
        ("ObjectProperty", "value") => {
            if tok("kind")? != "Init" || tok("computed")? != "false" {
                return None;
            }
            let k = field("key")?;
            let name = match k.name.as_str() {
                "IdentifierName" => ident(source, k)?,
                "StringLiteral" => {
                    let (a, b) = k.span()?;
                    let raw = source.get(a..b)?;
                    if raw.len() < 2 || raw.contains('\\') {
                        return None;
                    }
                    raw[1..raw.len() - 1].to_string()
                }
                _ => return None,
            };
            // `__proto__: v` sets the prototype; it names nothing the rules here list
            (name != "__proto__").then_some(name)
        }
        ("PropertyDefinition", "value") => {
            if tok("computed")? != "false" {
                return None;
            }
            let k = field("key")?;
            match k.name.as_str() {
                "IdentifierName" | "PrivateIdentifier" => ident(source, k),
                _ => None,
            }
        }
        ("FormalParameter", "initializer") => target(field("pattern")?),
        ("AssignmentPattern", "right") => target(field("left")?),
        ("AssignmentTargetWithDefault", "init") => target(field("binding")?),
        ("AssignmentTargetPropertyIdentifier", "init") => target(field("binding")?),
        ("ExportDefaultDeclaration", "declaration") => Some("default".into()),
        (
            "ArrayExpression"
            | "CallExpression"
            | "NewExpression"
            | "ReturnStatement"
            | "ConditionalExpression"
            | "LogicalExpression"
            | "SequenceExpression"
            | "SpreadElement"
            | "ExpressionStatement"
            | "AwaitExpression"
            | "BinaryExpression"
            | "UnaryExpression"
            | "TemplateLiteral"
            | "StaticMemberExpression"
            | "ComputedMemberExpression"
            | "ChainExpression"
            | "ThrowStatement"
            | "YieldExpression",
            _,
        ) => Some(String::new()),
        _ => None,
    }
}

struct Walk<'a> {
    source: &'a str,
    ranges: Vec<(usize, usize)>,
}

type Walked = Result<(), ()>;

impl Walk<'_> {
    fn range(&mut self, a: usize, b: usize) {
        if a < b {
            self.ranges.push((a, b));
        }
    }

    fn blank_span(&mut self, n: &N) -> Walked {
        let (a, b) = n.span().ok_or(())?;
        self.range(a, b);
        Ok(())
    }

    fn value(&mut self, v: &V) -> Walked {
        match v {
            V::Node(n) => self.node(n),
            V::Tuple(items) | V::List(items) => items.iter().try_for_each(|i| self.value(i)),
            _ => Ok(()),
        }
    }

    /// `ch` is the next character after `from` (the gap between holds nothing but spaces when
    /// `exact` is false).
    fn char_after(&self, from: usize, ch: char) -> Option<usize> {
        let rest = self.source.get(from..)?;
        rest.starts_with(ch).then_some(from)
    }

    fn fields(&mut self, n: &N) -> Walked {
        n.fields.iter().try_for_each(|(_, v)| self.value(v))
    }

    fn node(&mut self, n: &N) -> Walked {
        let name = n.name.as_str();
        match name {
            "TSTypeAnnotation" | "TSTypeParameterDeclaration" | "TSTypeParameterInstantiation" => {
                self.blank_span(n)
            }
            "TSAsExpression" | "TSSatisfiesExpression" => {
                let expr = n.get("expression").ok_or(())?;
                let (_, e_end) = span_of(expr).ok_or(())?;
                let (_, end) = n.span().ok_or(())?;
                let gap = self.source.get(e_end..end).ok_or(())?;
                let keyword = if name == "TSAsExpression" {
                    "as"
                } else {
                    "satisfies"
                };
                let skip = gap.len() - gap.trim_start_matches(' ').len();
                if !gap[skip..].starts_with(keyword)
                    || !gap[skip + keyword.len()..].starts_with([' ', '\n', '\r'])
                {
                    return Err(());
                }
                self.value(expr)?;
                self.range(e_end + skip, end);
                Ok(())
            }
            "TSInstantiationExpression" => {
                let expr = n.get("expression").ok_or(())?;
                let (_, e_end) = span_of(expr).ok_or(())?;
                let (_, end) = n.span().ok_or(())?;
                let gap = self.source.get(e_end..end).ok_or(())?;
                if !gap.starts_with('<') {
                    return Err(());
                }
                self.value(expr)?;
                self.range(e_end, end);
                Ok(())
            }
            "TSNonNullExpression" => {
                let expr = n.get("expression").ok_or(())?;
                let (_, end) = n.span().ok_or(())?;
                self.char_after(end.checked_sub(1).ok_or(())?, '!')
                    .ok_or(())?;
                self.value(expr)?;
                self.range(end - 1, end);
                Ok(())
            }
            "Class" => {
                if n.flag("abstract") || n.flag("declare") {
                    return Err(());
                }
                for (key, v) in &n.fields {
                    if key == "decorators" && !matches!(v, V::List(l) if l.is_empty()) {
                        return Err(());
                    }
                    if key == "implements" {
                        self.implements(v)?;
                    } else {
                        self.value(v)?;
                    }
                }
                Ok(())
            }
            "Function" => {
                if n.flag("declare") || !n.is_none("this_param") {
                    return Err(());
                }
                if !matches!(n.get("type"), Some(V::Tok(t)) if t == "FunctionDeclaration" || t == "FunctionExpression")
                {
                    return Err(());
                }
                if n.is_none("body") {
                    return Err(());
                }
                self.fields(n)
            }
            "FormalParameter" => {
                if !n.is_none("accessibility") || n.flag("readonly") || n.flag("override") {
                    return Err(());
                }
                if n.flag("optional") {
                    let pattern = n.get("pattern").ok_or(())?;
                    let (_, end) = span_of(pattern).ok_or(())?;
                    self.char_after(end, '?').ok_or(())?;
                    self.range(end, end + 1);
                }
                self.fields(n)
            }
            "VariableDeclarator" => {
                if n.flag("definite") {
                    let id = n.get("id").ok_or(())?;
                    let (_, end) = span_of(id).ok_or(())?;
                    self.char_after(end, '!').ok_or(())?;
                    self.range(end, end + 1);
                }
                self.fields(n)
            }
            "VariableDeclaration" => {
                if n.flag("declare") {
                    return Err(());
                }
                self.fields(n)
            }
            "PropertyDefinition" | "MethodDefinition" => self.member(n),
            _ if name.starts_with("TS")
                || name.starts_with("JSX")
                || name == "AccessorProperty" =>
            {
                Err(())
            }
            _ => {
                for (key, v) in &n.fields {
                    if key == "decorators" && !matches!(v, V::List(l) if l.is_empty()) {
                        return Err(());
                    }
                }
                self.fields(n)
            }
        }
    }

    /// `implements A, B`: from the keyword to the end of the last one.
    fn implements(&mut self, v: &V) -> Walked {
        let V::List(items) = v else { return Err(()) };
        let (Some(first), Some(last)) = (items.first(), items.last()) else {
            return Ok(());
        };
        let (first_start, _) = span_of(first).ok_or(())?;
        let (_, last_end) = span_of(last).ok_or(())?;
        let before = self.source.get(..first_start).ok_or(())?;
        let trimmed = before.trim_end_matches([' ', '\t', '\n', '\r']);
        let keyword = trimmed.strip_suffix("implements").ok_or(())?;
        // the keyword is a word of its own
        if keyword.ends_with(is_ident) {
            return Err(());
        }
        self.range(keyword.len(), last_end);
        Ok(())
    }

    /// A class member: the modifiers, an optional `?`, a definite `!`, a `declare` member.
    fn member(&mut self, n: &N) -> Walked {
        let want = if n.name == "PropertyDefinition" {
            "PropertyDefinition"
        } else {
            "MethodDefinition"
        };
        if !matches!(n.get("type"), Some(V::Tok(t)) if t == want) {
            return Err(());
        }
        let (start, end) = n.span().ok_or(())?;
        let key = n.get("key").ok_or(())?;
        let (key_start, key_end) = span_of(key).ok_or(())?;
        if n.flag("declare") {
            // a `declare` field is no JavaScript at all: the whole member goes
            self.range(start, end);
            return Ok(());
        }
        let computed = n.flag("computed");
        let optional = n.flag("optional");
        let definite = n.flag("definite");
        // the modifiers, written before the key
        let region_end = if computed {
            self.source
                .get(start..key_start)
                .ok_or(())?
                .rfind('[')
                .map(|k| start + k)
                .ok_or(())?
        } else {
            key_start
        };
        let region = self.source.get(start..region_end).ok_or(())?;
        let mut wanted = 0;
        if !n.is_none("accessibility") {
            wanted += 1;
        }
        if n.flag("readonly") {
            wanted += 1;
        }
        if n.flag("override") {
            wanted += 1;
        }
        let mut found = 0;
        let mut offset = 0;
        for word in region.split_inclusive([' ', '\t', '\n', '\r']) {
            let w = word.trim_end_matches([' ', '\t', '\n', '\r']);
            if !w.is_empty() {
                match w {
                    "static" | "async" | "get" | "set" | "*" => {}
                    "public" | "private" | "protected" | "readonly" | "override" => {
                        self.range(start + offset, start + offset + w.len());
                        found += 1;
                    }
                    _ => return Err(()),
                }
            }
            offset += word.len();
        }
        if found != wanted {
            return Err(());
        }
        if (optional || definite) && computed {
            return Err(());
        }
        if optional {
            self.char_after(key_end, '?').ok_or(())?;
            self.range(key_end, key_end + 1);
        }
        if definite {
            self.char_after(key_end, '!').ok_or(())?;
            self.range(key_end, key_end + 1);
        }
        for (k, v) in &n.fields {
            if k == "decorators" && !matches!(v, V::List(l) if l.is_empty()) {
                return Err(());
            }
            if k == "key" && !computed {
                continue;
            }
            self.value(v)?;
        }
        Ok(())
    }
}

/// `source[start..end]` with each range replaced by whitespace of the same UTF-8 length, as
/// Node's type stripper does it: U+0020 for one byte, U+00A0 for two, U+2002 for three and a
/// U+0020 U+FEFF pair for four. Line terminators stay.
fn blank(
    source: &str,
    start: usize,
    end: usize,
    mut ranges: Vec<(usize, usize)>,
) -> Option<String> {
    ranges.sort_unstable();
    let mut out = String::with_capacity(end - start);
    let mut at = start;
    for (a, b) in ranges {
        if a < at || b > end || !source.is_char_boundary(a) || !source.is_char_boundary(b) {
            return None;
        }
        out.push_str(&source[at..a]);
        for c in source[a..b].chars() {
            match c {
                '\n' | '\r' | '\u{2028}' | '\u{2029}' => out.push(c),
                c => match c.len_utf8() {
                    1 => out.push(' '),
                    2 => out.push('\u{a0}'),
                    3 => out.push('\u{2002}'),
                    _ => {
                        out.push(' ');
                        out.push('\u{feff}');
                    }
                },
            }
        }
        at = b;
    }
    out.push_str(source.get(at..end)?);
    // V8 ends a function's text at its last token: a blanked tail (`as T`, `!`) is not in it.
    out.truncate(
        out.trim_end_matches([
            ' ', '\t', '\n', '\r', '\u{a0}', '\u{2002}', '\u{feff}', '\u{2028}', '\u{2029}',
        ])
        .len(),
    );
    Some(out)
}

/// The blanked text must be plain JavaScript: a TypeScript construct the walk did not know would
/// not parse. It is parsed as an expression (in parentheses), so that the text of an anonymous
/// function or class expression (`function (x) {}`, which is no statement) is kept too
/// (J105-G1C: lodash's `baseRest` reads one's text); a declaration's text is an expression as well.
fn parses_as_js(text: &str) -> bool {
    let allocator = Allocator::default();
    let program = format!("({text})");
    let parsed = Parser::new(&allocator, &program, SourceType::mjs())
        .with_options(ParseOptions {
            parse_regular_expression: false,
            ..ParseOptions::default()
        })
        .parse();
    !parsed.fatal_error && parsed.diagnostics.is_empty()
}

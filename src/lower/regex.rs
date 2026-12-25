//! regular-expression literals and their translation to Python `re` (split out of `src/lower.rs` by J105-LS; no logic changed).

use super::*;

impl<'s> Lowerer<'s> {
    /// `new RegExp(`...`)` (J86): a template literal whose every substitution is a whole `{n}`
    /// repeat count, so the pattern is checked against the whitelist grammar at compile time and
    /// only the count is supplied at run time (`_js_regexp_dynamic` checks it is an integer and builds
    /// a `_JsRegExp` over the JS pattern text).
    pub(super) fn dynamic_regex(&mut self, n: &NewExpression<'_>) -> Py {
        if n.arguments
            .iter()
            .any(|a| matches!(a, Argument::SpreadElement(_)))
        {
            return self.refuse(n.span, "new RegExp with a spread argument");
        }
        if n.arguments.len() > 2 {
            return self.refuse(n.span, "new RegExp with more than two arguments");
        }
        // DR-T4: a single template literal keeps the J86 path; every other shape is a run-time
        // `_JsRegExp`, each argument lowered in order.
        let template = match n.arguments.as_slice() {
            [arg] => match arg.as_expression().map(strip) {
                Some(Expression::TemplateLiteral(t)) => t,
                _ => return self.dynamic_regexp_object(n),
            },
            _ => return self.dynamic_regexp_object(n),
        };
        let mut source = String::new();
        for (i, quasi) in template.quasis.iter().enumerate() {
            match quasi
                .value
                .cooked
                .and_then(|c| c.as_str().map(str::to_string))
            {
                Some(text) => source.push_str(&text),
                None => return self.refuse(quasi.span, "template escape"),
            }
            if i + 1 < template.quasis.len() {
                source.push(REGEX_HOLE);
            }
        }
        // ADLC DR (#48, DR1): a template J86's translation refuses is a run-time pattern.
        // The translation is only the compile-time check; the run time gets the JS pattern text.
        if translate_regex(&source).is_err() {
            return self.dynamic_regexp_object(n);
        }
        let mut parts = Vec::new();
        for (i, piece) in source.split(REGEX_HOLE).enumerate() {
            if i > 0 {
                let value = self.expr(&template.expressions[i - 1]);
                parts.push(value.code);
            }
            parts.push(py_str(piece));
        }
        Py::atom(format!("_js_regexp_dynamic({})", parts.join(", ")))
    }

    /// DR1/DR4: `new RegExp(p, f)` outside the J86 template form: `_js_regexp_new(p, f)`.
    fn dynamic_regexp_object(&mut self, n: &NewExpression<'_>) -> Py {
        // `dynamic_regex` refused a spread before it got here, so every argument is an expression.
        let mut args: Vec<String> = Vec::new();
        for arg in &n.arguments {
            args.push(self.expr(arg.to_expression()).code);
        }
        while args.len() < 2 {
            args.push("_JS_UNDEFINED".to_string());
        }
        Py::atom(format!("_js_regexp_new({})", args.join(", ")))
    }

    /// J94-7P: a `replace` pattern argument's text and whether it is `g`: a regex literal with no
    /// flag or `g`.
    pub(super) fn regex_pattern(&self, arg: Option<&Argument<'_>>) -> Option<(String, bool)> {
        match arg.and_then(|a| a.as_expression()).map(strip)? {
            Expression::RegExpLiteral(r)
                if r.regex.flags.is_empty() || r.regex.flags == RegExpFlags::G =>
            {
                Some((
                    r.regex.pattern.text.to_string(),
                    r.regex.flags == RegExpFlags::G,
                ))
            }
            _ => None,
        }
    }

    pub(super) fn regex(&mut self, r: &RegExpLiteral<'_>) -> Py {
        // ADLC DR (#48, DR8): every regex literal is a run-time RegExp: a shared program and a
        // fresh object per evaluation.
        self.regex_program(r)
    }

    /// ADLC DR (#48, DR8.2): a regex literal is the module constant
    /// `_JS_REP_<n>` (its shared program, built at load) and each evaluation makes a fresh
    /// RegExp object over it, as JS does: its own identity, its own `lastIndex` 0. The value
    /// is a run-time `_JsRegExp`, so every method on it takes that path.
    /// The flag `v` is refused (DR4); `\p` / `\P` under `u` are written out (`regex_properties`).
    fn regex_program(&mut self, r: &RegExpLiteral<'_>) -> Py {
        let flags = r.regex.flags;
        let source = r.regex.pattern.text.as_str();
        if flags.contains(RegExpFlags::V) {
            return self.refuse(r.span, "regex flag v");
        }
        let mut expanded = None;
        if flags.contains(RegExpFlags::U) && has_property_escape(source) {
            expanded = regex_properties::expand(source);
            if expanded.is_none() {
                return self.refuse(r.span, "regex property escape \\p");
            }
        }
        // DR-T12F1 (M2): the runtime parser stops at 256 nested groups; refuse where it is read.
        if group_depth(source) > 256 {
            return self.refuse(r.span, "regex nesting deeper than 256 groups");
        }
        // `\c` before a non-letter under `u` is not refused here: `regex_literal_diagnostics`
        // (src/lib.rs) reports it as a syntax error before the literal is lowered.
        let text: String = [
            (RegExpFlags::D, 'd'),
            (RegExpFlags::G, 'g'),
            (RegExpFlags::I, 'i'),
            (RegExpFlags::M, 'm'),
            (RegExpFlags::S, 's'),
            (RegExpFlags::U, 'u'),
            (RegExpFlags::Y, 'y'),
        ]
        .iter()
        .filter(|(flag, _)| flags.contains(*flag))
        .map(|(_, c)| *c)
        .collect();
        let key = (source.to_string(), text, expanded);
        let index = match self.regex_programs.iter().position(|p| *p == key) {
            Some(i) => i,
            None => {
                self.regex_programs.push(key);
                self.regex_programs.len() - 1
            }
        };
        Py::atom(format!("_js_regexp_fresh(_JS_REP_{index})"))
    }
}

/// The deepest nesting of `(` in a pattern: escapes and classes skipped.
pub(crate) fn group_depth(source: &str) -> usize {
    let (mut depth, mut deepest, mut class) = (0usize, 0usize, false);
    let mut chars = source.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => {
                chars.next();
            }
            '[' => class = true,
            ']' => class = false,
            '(' if !class => {
                depth += 1;
                deepest = deepest.max(depth);
            }
            ')' if !class => depth = depth.saturating_sub(1),
            _ => {}
        }
    }
    deepest
}

/// Under `u`: a `\c` escape not followed by an ASCII letter (inside a class too).
pub(crate) fn has_bad_control_escape(source: &str) -> bool {
    let mut chars = source.chars();
    while let Some(c) = chars.next() {
        if c == '\\' && chars.next() == Some('c') {
            let mut ahead = chars.clone();
            if !ahead.next().is_some_and(|n| n.is_ascii_alphabetic()) {
                return true;
            }
        }
    }
    false
}

/// DR4: the source holds `\p` or `\P` (an escape, so `\\p` is a backslash and a `p`).
fn has_property_escape(source: &str) -> bool {
    let mut chars = source.chars();
    while let Some(c) = chars.next() {
        if c == '\\' && matches!(chars.next(), Some('p' | 'P')) {
            return true;
        }
    }
    false
}

/// Why a regex is refused: the text after `unsupported ` in the diagnostic.
const REGEX_SYNTAX: &str = "regex syntax";
/// J89-4a: JS's `\s`, every code unit `/\s/` matches (pinned against Node in `tests/g3.rs`).
const JS_SPACE_CLASS: &str = "[\\t\\n\\u000b\\u000c\\r \\u00a0\\u1680\\u2000-\\u200a\\u2028\\u2029\\u202f\\u205f\\u3000\\ufeff]";
/// J89-4a: JS's `\S`, the complement of `JS_SPACE_CLASS`.
const JS_NON_SPACE_CLASS: &str = "[^\\t\\n\\u000b\\u000c\\r \\u00a0\\u1680\\u2000-\\u200a\\u2028\\u2029\\u202f\\u205f\\u3000\\ufeff]";

/// Deepest group nesting accepted: Python's `re` parser recurses per group, so a deep enough
/// nesting is a `RecursionError` at import rather than a pattern.
const REGEX_MAX_DEPTH: usize = 64;

/// Largest `{n,m}` bound accepted: past `re`'s MAXREPEAT a bound is an error at import.
const REGEX_MAX_REPEAT: u32 = 65_535;

/// Stands for a `${...}` substitution while a `new RegExp(`...`)` template is translated (J86): a
/// private-use plane-15 character, accepted only as the whole body of a `{n}` repeat count.
const REGEX_HOLE: char = '\u{F0000}';

fn regex_hole_misplaced() -> String {
    "RegExp substitution anywhere but a whole {n} repeat count".to_string()
}

/// The code unit of a `\xHH` (2 digits) or `\uHHHH` (4 digits) escape starting at `chars[at]`
/// (the `x` or `u`), or None when the digits are not there (Annex B would read it as a literal
/// letter, which is refused rather than relied on).
/// J103-U6 (B6): every literal of a regex's source is ASCII: no character past U+007F, and no
/// `\xHH` / `\uHHHH` escape naming one.
pub(crate) fn ascii_pattern(pattern: &str) -> bool {
    let chars: Vec<char> = pattern.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if !chars[i].is_ascii() {
            return false;
        }
        if chars[i] == '\\' {
            if matches!(chars.get(i + 1), Some('x' | 'u'))
                && hex_escape(&chars, i + 1).is_none_or(|unit| unit >= 0x80)
            {
                return false;
            }
            i += 1;
        }
        i += 1;
    }
    true
}

fn hex_escape(chars: &[char], at: usize) -> Option<u16> {
    let width = if chars.get(at) == Some(&'x') { 2 } else { 4 };
    let digits: String = chars.get(at + 1..at + 1 + width)?.iter().collect();
    if digits.len() != width || !digits.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    u16::from_str_radix(&digits, 16).ok()
}

/// One member of a character class, as written in the translation.
struct ClassAtom {
    text: String,
    /// The single UTF-16 code unit it matches, or None for a class escape (`\d`, `\w`).
    unit: Option<u16>,
    /// An unescaped `-`, which may join two members into a range.
    dash: bool,
}

/// J103-UX3 (review 2, M5): what `translate_regex` knows of one open group (or of the whole
/// pattern) while it reads it.
#[derive(Default)]
pub(super) struct RegexWidth {
    /// The least width of the alternatives already closed by a `|`.
    least: Option<u64>,
    /// The least width of the alternative being read.
    cur: u64,
    /// A capture group is inside it.
    capture: bool,
    /// It is a capture group itself.
    own: bool,
    /// The alternative being read can match something that is not empty.
    cur_some: bool,
    /// An alternative already closed can.
    some: bool,
    /// An alternative already closed can match the empty string.
    empty_alt: bool,
    /// Some empty match of it is tried before a match that is not empty: an alternative that
    /// can be empty stands before one that can be more, or a lazy repeat can take nothing.
    empty_first: bool,
}
impl RegexWidth {
    /// The alternative being read ends (a `|`, or the group's `)`).
    fn alternative(&mut self) {
        if self.empty_alt && self.cur_some {
            self.empty_first = true;
        }
        if self.cur == 0 {
            self.empty_alt = true;
        }
        self.least = Some(self.least.map_or(self.cur, |least| least.min(self.cur)));
        self.some |= self.cur_some;
        self.cur = 0;
        self.cur_some = false;
    }
}

const REGEX_EMPTY_REPEAT: &str = "regex group under a quantifier that can match the empty string before something longer (JS gives up an iteration that matched nothing and tries the group's next alternative; Python's re keeps it and stops)";
const REGEX_EMPTY_CAPTURE: &str = "regex capture group in a repeat that can match the empty string (JS gives up an iteration that matched nothing, so the group keeps what it captured before; Python's re records the empty match)";
const REGEX_CAPTURE_REPEATED: &str = "regex capture group inside a repeated group (JS clears it at each iteration; Python's re keeps what an earlier iteration captured)";

/// One more term of least width `width` in the alternative being read; `some`: it can match
/// something that is not empty.
fn regex_term(widths: &mut [RegexWidth], width: u64, some: bool) {
    let open = widths.last_mut().expect("the pattern's frame");
    open.cur = open.cur.saturating_add(width);
    open.cur_some |= some;
}

/// The term just read (least width `width`) is repeated at least `least` times.
fn regex_repeat(widths: &mut [RegexWidth], width: u64, least: u64) {
    let open = widths.last_mut().expect("the pattern's frame");
    open.cur = open
        .cur
        .saturating_sub(width)
        .saturating_add(width.saturating_mul(least));
}

/// A JS regex (no flags) as a Python `re` pattern compiled with `re.ASCII`, or the reason it is
/// refused. The pattern is parsed against a whitelist grammar, not passed through: every pattern
/// this returns is valid in JS without flags, means the same in both engines, and compiles under
/// `re` (J85-R2 L3). Anything else (syntax whose meaning differs, Annex B leniencies such as a
/// bare `{` or a quantified lookahead, and patterns JS itself rejects) is refused here, at
/// compile time, rather than surfacing as `re.error` when the module is imported.
pub fn translate_regex(pattern: &str) -> Result<String, String> {
    let chars: Vec<char> = pattern.chars().collect();
    let syntax = || REGEX_SYNTAX.to_string();
    let mut out = String::new();
    // Open groups: whether each is a lookaround (which takes no quantifier once closed).
    let mut groups: Vec<bool> = Vec::new();
    // J86: inside a lookbehind only single-width atoms are accepted, so its width is fixed (what
    // Python's `re` requires) and matching it backwards (JS) or forwards (Python) is the same.
    let mut in_lookbehind = false;
    // The previous term is an atom a quantifier may follow, and it has not been quantified yet.
    let mut quantifiable = false;
    // J103-UX3 (review 2, M5): the least width of what is being read, per open group and for the
    // whole pattern, and of the previous term; for a group just closed, whether a capture group
    // is inside it.
    let mut widths: Vec<RegexWidth> = vec![RegexWidth::default()];
    let mut last: u64 = 0;
    // (a capture group is inside it, it is or holds one, an empty match of it is tried first)
    let mut last_group: Option<(bool, bool, bool)> = None;
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        match c {
            '\\' => {
                let next = *chars.get(i + 1).ok_or_else(syntax)?;
                i += 1;
                quantifiable = true;
                last = u64::from(next != 'b');
                last_group = None;
                regex_term(&mut widths, last, last == 1);
                match next {
                    'd' => out.push_str("[0-9]"),
                    'w' => out.push_str("[A-Za-z0-9_]"),
                    'D' => out.push_str("[^0-9]"),
                    'W' => out.push_str("[^A-Za-z0-9_]"),
                    // J89-4a: JS's `\s` (WhiteSpace and LineTerminator), spelled out: Python's
                    // `\s` adds U+001C-U+001F and U+0085 and leaves out U+FEFF.
                    's' => out.push_str(JS_SPACE_CLASS),
                    'S' => out.push_str(JS_NON_SPACE_CLASS),
                    'b' => {
                        out.push_str("\\b");
                        quantifiable = false;
                    }
                    // Python's `\B` never matches in an empty string; JS's does (`/\B/.test('')`).
                    'B' => {
                        return Err(
                            "regex \\B, which Python's re does not match in an empty string"
                                .to_string(),
                        );
                    }
                    'n' | 'r' | 't' => {
                        out.push('\\');
                        out.push(next);
                    }
                    // J86: `\xHH` and `\uHHHH`, one UTF-16 code unit each (no `u` flag).
                    'x' | 'u' => {
                        let unit = hex_escape(&chars, i).ok_or_else(syntax)?;
                        out.push_str(&format!("\\u{unit:04x}"));
                        i += if next == 'x' { 2 } else { 4 };
                    }
                    '/' => out.push('/'),
                    c if "^$\\.*+?()[]{}|-".contains(c) => {
                        out.push('\\');
                        out.push(c);
                    }
                    _ => return Err(syntax()),
                }
            }
            '[' => {
                i = regex_class(&chars, i, &mut out)?;
                quantifiable = true;
                last = 1;
                last_group = None;
                regex_term(&mut widths, last, true);
            }
            '(' => {
                if in_lookbehind {
                    return Err("regex group inside a lookbehind".to_string());
                }
                out.push('(');
                let lookahead = if chars.get(i + 1) == Some(&'?') {
                    let kind = *chars.get(i + 2).ok_or_else(syntax)?;
                    if kind == '<' && matches!(chars.get(i + 3), Some('=' | '!')) {
                        // J86: a lookbehind (not a named group, which stays refused).
                        out.push('?');
                        out.push('<');
                        out.push(chars[i + 3]);
                        i += 3;
                        in_lookbehind = true;
                        groups.push(true);
                        widths.push(RegexWidth::default());
                        if groups.len() > REGEX_MAX_DEPTH {
                            return Err(format!(
                                "regex nesting deeper than {REGEX_MAX_DEPTH} groups"
                            ));
                        }
                        quantifiable = false;
                        i += 1;
                        continue;
                    }
                    if !matches!(kind, ':' | '=' | '!') {
                        return Err(syntax());
                    }
                    out.push('?');
                    out.push(kind);
                    i += 2;
                    widths.push(RegexWidth::default());
                    kind != ':'
                } else {
                    widths.push(RegexWidth {
                        own: true,
                        ..RegexWidth::default()
                    });
                    false
                };
                groups.push(lookahead);
                if groups.len() > REGEX_MAX_DEPTH {
                    return Err(format!(
                        "regex nesting deeper than {REGEX_MAX_DEPTH} groups"
                    ));
                }
                quantifiable = false;
            }
            ')' => {
                let lookahead = groups.pop().ok_or_else(|| {
                    "regex `)` without a matching `(`, a SyntaxError in JS".to_string()
                })?;
                in_lookbehind = false;
                out.push(')');
                quantifiable = !lookahead;
                let mut closed = widths.pop().expect("a frame per open group");
                closed.alternative();
                last = if lookahead {
                    0
                } else {
                    closed.least.unwrap_or(0)
                };
                // A group that is never empty has no empty match to try first.
                let empty_first = !lookahead && last == 0 && closed.empty_first;
                last_group = (!lookahead).then_some((
                    closed.capture,
                    closed.capture || closed.own,
                    empty_first,
                ));
                regex_term(&mut widths, last, !lookahead && closed.some);
                let open = widths.last_mut().expect("the pattern's frame");
                open.capture |= closed.capture || closed.own;
                open.empty_first |= empty_first;
            }
            '|' | '^' | '$' if in_lookbehind => {
                return Err(format!("regex `{c}` inside a lookbehind"));
            }
            '|' => {
                out.push('|');
                quantifiable = false;
                widths
                    .last_mut()
                    .expect("the pattern's frame")
                    .alternative();
            }
            '^' => {
                out.push('^');
                quantifiable = false;
            }
            '$' => {
                out.push_str("\\Z");
                quantifiable = false;
            }
            '.' => {
                out.push_str("[^\\n\\r\\u2028\\u2029]");
                quantifiable = true;
                last = 1;
                last_group = None;
                regex_term(&mut widths, last, true);
            }
            '*' | '+' | '?' | '{' if in_lookbehind => {
                return Err(format!("regex quantifier `{c}` inside a lookbehind"));
            }
            '*' | '+' | '?' | '{' => {
                if !quantifiable {
                    return Err(format!("regex quantifier `{c}` with nothing to repeat"));
                }
                // (least count, greatest count; `None`: no bound.)
                let mut counts: (u64, Option<u64>) = match c {
                    '*' => (0, None),
                    '+' => (1, None),
                    _ => (0, Some(1)),
                };
                if c == '{' {
                    let close = (i..chars.len())
                        .find(|&j| chars[j] == '}')
                        .ok_or_else(syntax)?;
                    let body: String = chars[i + 1..close].iter().collect();
                    if body == REGEX_HOLE.to_string() {
                        // J86: `{${n}}`, the count supplied at run time.
                        out.push('{');
                        out.push(REGEX_HOLE);
                        out.push('}');
                        // An exact count known at run time: 0 or more, the same least and most.
                        if matches!(last_group, Some((true, ..))) {
                            return Err(REGEX_CAPTURE_REPEATED.to_string());
                        }
                        regex_repeat(&mut widths, last, 0);
                        i = close + 1;
                        if chars.get(i) == Some(&'?') {
                            out.push('?');
                            i += 1;
                        }
                        quantifiable = false;
                        continue;
                    }
                    let (min, max) = match body.split_once(',') {
                        None => (body.as_str(), Some(body.as_str())),
                        Some((min, "")) => (min, None),
                        Some((min, max)) => (min, Some(max)),
                    };
                    let bound = |text: &str| -> Result<u32, String> {
                        if text.is_empty() || !text.bytes().all(|b| b.is_ascii_digit()) {
                            return Err(syntax());
                        }
                        match text.parse::<u32>() {
                            Ok(n) if n <= REGEX_MAX_REPEAT => Ok(n),
                            _ => Err(format!("regex repeat count above {REGEX_MAX_REPEAT}")),
                        }
                    };
                    let min = bound(min)?;
                    let max = max.map(bound).transpose()?;
                    if max.is_some_and(|max| min > max) {
                        return Err(format!(
                            "regex repeat {{{body}}} with min above max, a SyntaxError in JS"
                        ));
                    }
                    out.push('{');
                    out.push_str(&body);
                    out.push('}');
                    counts = (u64::from(min), max.map(u64::from));
                    i = close;
                } else {
                    out.push(c);
                }
                let exact = counts.1 == Some(counts.0);
                if chars.get(i + 1) == Some(&'?') {
                    out.push('?');
                    i += 1;
                    // A lazy repeat that can take nothing tries that first.
                    if !exact && last.saturating_mul(counts.0) == 0 {
                        widths.last_mut().expect("the pattern's frame").empty_first = true;
                    }
                }
                quantifiable = false;
                if let Some((nested, captures, empty_first)) = last_group {
                    // An iteration that matched nothing: JS gives it up once the least count
                    // is met (RepeatMatcher's empty check) and goes on to the group's next way
                    // to match; `re` keeps it and stops. The two agree when every match of the
                    // group that is not empty is tried before any empty one, and nothing is
                    // captured in it.
                    if last == 0 && !exact {
                        if captures {
                            return Err(REGEX_EMPTY_CAPTURE.to_string());
                        }
                        if empty_first {
                            return Err(REGEX_EMPTY_REPEAT.to_string());
                        }
                    }
                    // JS clears a group's captures at each iteration; `re` keeps them.
                    if nested && counts.1 != Some(0) && counts.1 != Some(1) {
                        return Err(REGEX_CAPTURE_REPEATED.to_string());
                    }
                }
                regex_repeat(&mut widths, last, counts.0);
            }
            ']' | '}' => return Err(syntax()),
            REGEX_HOLE => return Err(regex_hole_misplaced()),
            // Without the `u` flag JS reads the pattern as UTF-16 code units, so an astral
            // literal is two units (in a class, two members). The subject is split the same
            // way at match time (`_js_code_units`), so `.` and `[^x]` match one unit, as in JS.
            c if c as u32 >= 0x10000 => {
                let mut units = [0u16; 2];
                for unit in c.encode_utf16(&mut units) {
                    out.push_str(&format!("\\u{unit:04x}"));
                }
                quantifiable = true;
                last = 1;
                last_group = None;
                regex_term(&mut widths, last, true);
            }
            _ => {
                out.push(c);
                quantifiable = true;
                last = 1;
                last_group = None;
                regex_term(&mut widths, last, true);
            }
        }
        i += 1;
    }
    if !groups.is_empty() {
        return Err("regex `(` without a matching `)`, a SyntaxError in JS".to_string());
    }
    Ok(out)
}

/// The class opening at `chars[open]`, written to `out`; returns the index of its closing `]`.
fn regex_class(chars: &[char], open: usize, out: &mut String) -> Result<usize, String> {
    let syntax = || REGEX_SYNTAX.to_string();
    let mut i = open + 1;
    out.push('[');
    if chars.get(i) == Some(&'^') {
        out.push('^');
        i += 1;
    }
    // `[]` and `[^]` mean "nothing" and "anything" in JS and are errors in `re`.
    if chars.get(i) == Some(&']') {
        return Err(syntax());
    }
    let mut atoms: Vec<ClassAtom> = Vec::new();
    loop {
        let c = *chars.get(i).ok_or_else(syntax)?;
        match c {
            ']' => break,
            // Doubled, these are set operations under the `v` flag and warnings in `re`.
            '&' | '~' | '|' | '-' if chars.get(i + 1) == Some(&c) => return Err(syntax()),
            '\\' => {
                let next = *chars.get(i + 1).ok_or_else(syntax)?;
                i += 1;
                let (text, unit) = match next {
                    'd' => ("0-9".to_string(), None),
                    'w' => ("A-Za-z0-9_".to_string(), None),
                    'b' => ("\\b".to_string(), Some(0x08)),
                    'n' => ("\\n".to_string(), Some(0x0a)),
                    'r' => ("\\r".to_string(), Some(0x0d)),
                    't' => ("\\t".to_string(), Some(0x09)),
                    // J86: `\xHH` and `\uHHHH`, one code unit each.
                    'x' | 'u' => {
                        let unit = hex_escape(chars, i).ok_or_else(syntax)?;
                        i += if next == 'x' { 2 } else { 4 };
                        (format!("\\u{unit:04x}"), Some(unit))
                    }
                    '/' => ("/".to_string(), Some(u16::from(b'/'))),
                    c if "^$\\.*+?()[]{}|-".contains(c) => (format!("\\{c}"), Some(c as u16)),
                    _ => return Err(syntax()),
                };
                atoms.push(ClassAtom {
                    text,
                    unit,
                    dash: false,
                });
            }
            '[' => atoms.push(ClassAtom {
                text: "\\[".to_string(),
                unit: Some(u16::from(b'[')),
                dash: false,
            }),
            REGEX_HOLE => return Err(regex_hole_misplaced()),
            c => {
                let mut units = [0u16; 2];
                let encoded = c.encode_utf16(&mut units);
                let astral = encoded.len() == 2;
                for &unit in encoded.iter() {
                    atoms.push(ClassAtom {
                        text: if astral {
                            format!("\\u{unit:04x}")
                        } else {
                            c.to_string()
                        },
                        unit: Some(unit),
                        dash: c == '-',
                    });
                }
            }
        }
        i += 1;
    }
    let mut k = 0;
    while k < atoms.len() {
        let is_range = k + 2 < atoms.len() && atoms[k + 1].dash && !atoms[k].dash;
        if !is_range {
            out.push_str(&atoms[k].text);
            k += 1;
            continue;
        }
        let (Some(lo), Some(hi)) = (atoms[k].unit, atoms[k + 2].unit) else {
            // `[a-\d]` is three members in JS (Annex B) and an error in `re`.
            return Err("regex class escape as a range endpoint".to_string());
        };
        if lo > hi {
            return Err(format!(
                "regex range out of order in UTF-16 code units (\\u{lo:04x}-\\u{hi:04x}), a SyntaxError in JS"
            ));
        }
        out.push_str(&atoms[k].text);
        out.push('-');
        out.push_str(&atoms[k + 2].text);
        k += 3;
        // A `-` straight after a range, not last: JS and `re` read `[a-c-e]` alike, but only by
        // grammar details this translator does not lean on.
        if k + 1 < atoms.len() && atoms[k].dash {
            return Err(syntax());
        }
    }
    out.push(']');
    Ok(i)
}

#[cfg(test)]
mod tests {
    use super::translate_regex;

    #[test]
    fn regex_translation() {
        assert_eq!(translate_regex("^[A-Za-z]:").unwrap(), "^[A-Za-z]:");
        assert_eq!(translate_regex("a$").unwrap(), "a\\Z");
        assert_eq!(translate_regex("\\d+").unwrap(), "[0-9]+");
        // J89-4a: `\s` is JS's set spelled out; inside a class it stays refused.
        assert_eq!(
            translate_regex("\\s").unwrap(),
            "[\\t\\n\\u000b\\u000c\\r \\u00a0\\u1680\\u2000-\\u200a\\u2028\\u2029\\u202f\\u205f\\u3000\\ufeff]"
        );
        assert!(translate_regex("[\\s]").is_err());
        assert!(translate_regex("(?<n>a)").is_err());
        // J85-R F3: an astral literal is its two UTF-16 code units, in and out of a class.
        assert_eq!(
            translate_regex("^a.b$").unwrap(),
            "^a[^\\n\\r\\u2028\\u2029]b\\Z"
        );
        assert_eq!(translate_regex("\u{1F600}").unwrap(), "\\ud83d\\ude00");
        assert_eq!(translate_regex("[\u{1F600}]").unwrap(), "[\\ud83d\\ude00]");
    }
}

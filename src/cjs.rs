//! J105-MS2 (C01): static CommonJS. Which `.js` file is CommonJS (Node v26.13.0's rule), and the
//! CommonJS forms the compiler lowers as ES module forms it already knows, by a rewrite of the
//! module's TEXT that keeps every byte offset (as `esm.rs` does), plus what the lowering needs to
//! keep CommonJS's timing:
//!
//! - **Which module is CommonJS** (`module_kind`): `.cjs` is, `.mjs` and `.ts` are not (a `.ts`
//!   file under `"type": "commonjs"`, which Node runs as CommonJS, is refused); a `.js`
//!   file is what the nearest `package.json` above it says (`"type": "commonjs"` / `"module"`),
//!   and with no `"type"` (or no `package.json`) Node 26's syntax detection decides: a file that
//!   parses as a CommonJS script is one, a file that parses only as a module (an `import` or
//!   `export` statement, `import.meta`, a top-level `await`) is an ES module. The nearest
//!   `package.json` ends the search even when it has no `"type"`; one that is not JSON is refused,
//!   as Node refuses to load the module.
//! - **`const X = require('./m')`** (`var`, `let`; one declarator, on one line), `m` a compiled
//!   CommonJS module of the call: `import X from './m';` (the same bytes or fewer), whose import
//!   the lowering writes WHERE the statement stands (`CjsInfo::inplace`), not hoisted: `m` runs
//!   there, once (Python's module cache is Node's), and `X` is `m`'s `module.exports` as it is
//!   then (a copy of the binding, as `require` returns a value). J105-MOX: a `var` / `let` the
//!   module writes again is bound through a fresh name instead (`var X = _rq0`), as below.
//! - **`const { a, b: c } = require('./m')`** and **`module.exports = { k: require('./m'), .. }`**:
//!   each `require('./m')` becomes a fresh name (`_rq0`, ...) bound by an import of `m`'s
//!   `module.exports` written where the statement stands (`CjsInfo::synthetic`).
//! - **A module whose only CommonJS export is one top-level `module.exports = E`** (no other
//!   `module` or `exports`), the *static* form: `export default E` when `E` is a class,
//!   function or `const` the module declares (an importer keeps what it knows of it), else
//!   `const <fresh> = E` exported as `default`. `module.exports` holds `E` from that statement on;
//!   a require of a module in an import cycle before it (which would hand the cycle Node's
//!   partial `{}`) is refused by the lowering (`CjsInfo::export_at`).
//! - **Any other use of `exports` / `module.exports`** (the *dynamic* form): `module.exports`
//!   becomes the name `module$exports` (14 bytes, as `esm.rs` spells `ns$x`); the lowering binds
//!   it and `exports` to one fresh object before the module's first statement, so
//!   `exports.x = v`, `module.exports.x = v`, `module.exports = v` and reads are the module's
//!   own bindings and their properties, and a require hands over the object as it is then
//!   (a cycle sees the partial object, as Node's does).
//!
//! Everything else is left as it is and refused by the lowering as before (`global require`,
//! `global module`, `global exports`): `require(expr)`, `require` read as a value, a require
//! inside a function or of a module that is not compiled, `module.id`, a module that binds
//! `require`, `module` or `exports` itself.
use std::collections::BTreeSet;

use oxc_ast::ast::{
    Argument, AssignmentOperator, AssignmentTarget, BindingPattern, Expression, ObjectPropertyKind,
    Program, Statement, VariableDeclarationKind,
};
use oxc_parser::{Kind, Token};
use oxc_span::GetSpan;

use crate::esm::{FRESH, bound_names, overwrite, top_level_names};
use crate::lower::{Package, resolve_module};

/// How Node 26 loads a module source.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModuleKind {
    Esm,
    Cjs,
}

/// A `package.json` as the compile sees it: the directory it stands in (as paths are printed;
/// empty for the root) and its text.
#[derive(Clone, Debug)]
pub struct Scope {
    pub dir: String,
    pub text: String,
}

/// What the CommonJS rewrite found in one module (carried to the lowering in `esm::Desugar`).
#[derive(Clone, Debug, Default)]
pub struct CjsInfo {
    /// `module.exports` is a binding (`module$exports`) the lowering declares, with `exports`.
    pub dynamic: bool,
    /// The start of each import statement a require became: written where it stands.
    pub inplace: BTreeSet<u32>,
    /// `(statement start, fresh name, specifier)`: a require inside a statement, bound by an
    /// import written where that statement stands.
    pub synthetic: Vec<(u32, String, String)>,
    /// The static form exporting a name the module declares (`export default E`): where
    /// `module.exports = E` stands. Python binds that name before the statement (a function from
    /// the module's start, a class or `const` where it is declared), so a cycle back into the
    /// module before it would read the name where Node reads the partial `{}`: the lowering
    /// refuses a require of a module in a cycle before it. (A fresh `const` is bound by the
    /// statement itself: read earlier, Python's import fails loudly.)
    pub export_at: Option<u32>,
    /// The static form's fresh `const` (`module.exports = <expression>`).
    pub default_name: Option<String>,
    /// The modules the requires load (import graph edges the rewritten text does not resolve:
    /// a require's specifier is resolved by CommonJS's rules, not an import's).
    pub targets: Vec<String>,
    /// Each rewritten require's specifier -> the module it loads.
    pub resolved: std::collections::BTreeMap<String, String>,
    /// C01 refusals found by the rewrite: `(start, end, construct)`.
    pub refusals: Vec<(u32, u32, String)>,
    /// J105-MOX (MOR m2): a require the resolver refuses with Node's reason (`resolve_require`'s
    /// `Err(Some(why))`), by the start of its `require` callee: the lowering words its refusal so.
    pub unresolved: std::collections::BTreeMap<u32, String>,
    /// J105-MOX (owner ruling Q-MOR-1 (A), 2026-12-22): the module has no `'use strict'`
    /// directive, so Node runs it in sloppy mode: outside a class body (always strict), a property
    /// write that fails is ignored, not a TypeError (`Lowerer::sloppy_at`, `_js_put_sloppy`).
    pub sloppy: bool,
    /// J105-G1A (row 3): the export names Node's CommonJS lexer finds (`lower::cjs_names`).
    pub names: crate::lower::cjs_names::CjsNames,
    /// J105-MOX (Q-MOR-1 (A)): each construct of a sloppy module that strict mode rejects (a
    /// `with` statement, a legacy octal literal or escape, a repeated parameter name, `delete` of
    /// a name, `eval` / `arguments` or a strict reserved word as a binding, ...), as
    /// `(start, end, the parser's strict-mode message)`: refused where it stands (`lib.rs`).
    pub sloppy_syntax: Vec<(u32, u32, String)>,
}

/// J105-MOX (owner ruling Q-MOR-1 (A)): the constructs of a sloppy-mode script that strict mode
/// rejects (oxc's parser does not check them), found in its tokens, each `(start, end, reason)`:
/// - a legacy octal or leading-zero number (`010`, `08`) and an octal escape in a string (`'\101'`,
///   `'\8'`);
/// - a `with` statement; `delete` of a name;
/// - a repeated parameter name of a `function`;
/// - `eval` or `arguments` bound or assigned (a declaration, a parameter, `=`, `++`);
/// - a name strict mode reserves (`let`, `static`, `implements`, `interface`, `package`, `private`,
///   `protected`, `public`, and `yield` in a module with no generator) used as a name outside a
///   class body (a property name after `.` or before `:`, and a `let` declaration, are not);
/// - a `'use strict'` string, which as a function's first statement makes it strict.
fn sloppy_syntax(source: &str, tokens: &[Token]) -> Vec<(u32, u32, String)> {
    let text = |t: &Token| &source[t.start() as usize..t.end() as usize];
    let kind = |at: usize| tokens.get(at).map(Token::kind);
    let mut out: Vec<(u32, u32, String)> = Vec::new();
    let mut put = |t: &Token, why: &str| out.push((t.start(), t.end(), why.to_string()));
    // The class bodies (strict in every module): from the first `{` after `class` outside
    // parentheses and brackets to its matching `}`.
    let mut class_bodies: Vec<(u32, u32)> = Vec::new();
    for (at, t) in tokens.iter().enumerate() {
        if t.kind() != Kind::Class {
            continue;
        }
        let mut depth = 0i32;
        let mut open = None;
        for (j, u) in tokens.iter().enumerate().skip(at + 1) {
            match u.kind() {
                Kind::LParen | Kind::LBrack => depth += 1,
                Kind::RParen | Kind::RBrack => depth -= 1,
                Kind::LCurly if depth == 0 => {
                    open = Some(j);
                    break;
                }
                _ => {}
            }
        }
        let Some(open) = open else { continue };
        let mut braces = 0i32;
        for u in &tokens[open..] {
            match u.kind() {
                Kind::LCurly => braces += 1,
                Kind::RCurly => {
                    braces -= 1;
                    if braces == 0 {
                        class_bodies.push((tokens[open].start(), u.end()));
                        break;
                    }
                }
                _ => {}
            }
        }
    }
    let in_class = |t: &Token| {
        class_bodies
            .iter()
            .any(|&(s, e)| s <= t.start() && t.start() < e)
    };
    let generators = tokens
        .windows(2)
        .any(|w| w[0].kind() == Kind::Function && w[1].kind() == Kind::Star);
    // The parameters of each `function` (a simple list: names and commas only).
    let mut params: Vec<usize> = Vec::new();
    for (at, t) in tokens.iter().enumerate() {
        if t.kind() != Kind::Function {
            continue;
        }
        let mut j = at + 1;
        if kind(j) == Some(Kind::Star) {
            j += 1;
        }
        if kind(j) != Some(Kind::LParen) {
            j += 1;
        }
        if kind(j) != Some(Kind::LParen) {
            continue;
        }
        let mut names: Vec<usize> = Vec::new();
        let mut simple = true;
        let mut k = j + 1;
        while let Some(u) = kind(k) {
            match u {
                Kind::RParen => break,
                Kind::Comma => {}
                u if u.is_identifier_name() => names.push(k),
                _ => simple = false,
            }
            k += 1;
        }
        params.extend(names.iter().copied());
        if simple {
            for (n, &i) in names.iter().enumerate() {
                if names[..n]
                    .iter()
                    .any(|&m| text(&tokens[m]) == text(&tokens[i]))
                {
                    put(&tokens[i], "a repeated parameter name");
                }
            }
        }
    }
    for (at, t) in tokens.iter().enumerate() {
        let after_member = at > 0 && matches!(tokens[at - 1].kind(), Kind::Dot | Kind::QuestionDot);
        match t.kind() {
            k if k.is_number() => {
                let raw = text(t).as_bytes();
                if raw.len() > 1 && raw[0] == b'0' && raw[1].is_ascii_digit() {
                    put(t, "a legacy octal or leading-zero number");
                }
            }
            Kind::Str => {
                let raw = text(t).as_bytes();
                let mut i = 1;
                while i + 1 < raw.len() {
                    if raw[i] == b'\\' {
                        let next = raw[i + 1];
                        let octal = matches!(next, b'1'..=b'9')
                            || (next == b'0' && raw.get(i + 2).is_some_and(u8::is_ascii_digit));
                        if octal {
                            put(t, "an octal escape in a string");
                            break;
                        }
                        i += 2;
                    } else {
                        i += 1;
                    }
                }
                if raw.len() == 12 && &raw[1..11] == b"use strict" {
                    put(
                        t,
                        "a function-level 'use strict' directive (its function would be strict)",
                    );
                }
            }
            Kind::With if !after_member && kind(at + 1) == Some(Kind::LParen) => {
                put(t, "a with statement");
            }
            Kind::Delete => {
                let mut j = at + 1;
                let mut parens = 0;
                while kind(j) == Some(Kind::LParen) {
                    j += 1;
                    parens += 1;
                }
                let named = kind(j).is_some_and(|k| k.is_identifier_name());
                let mut close = j + 1;
                for _ in 0..parens {
                    if kind(close) == Some(Kind::RParen) {
                        close += 1;
                    }
                }
                let member = matches!(
                    kind(if parens > 0 { close } else { j + 1 }),
                    Some(Kind::Dot | Kind::QuestionDot | Kind::LBrack | Kind::LParen)
                ) || (parens > 0 && kind(j + 1) != Some(Kind::RParen));
                if named && !member {
                    put(t, "delete of a name");
                }
            }
            _ if after_member || in_class(t) => {}
            _ if matches!(text(t), "eval" | "arguments") => {
                let before = at.checked_sub(1).and_then(kind);
                let next = kind(at + 1);
                let bound = matches!(
                    before,
                    Some(Kind::Var | Kind::Let | Kind::Const | Kind::Function | Kind::Class)
                ) || params.contains(&at)
                    || (before == Some(Kind::LParen)
                        && at >= 2
                        && kind(at - 2) == Some(Kind::Catch))
                    || next.is_some_and(|k| k.is_assignment_operator() || k.is_update_operator())
                    || before.is_some_and(|k| k.is_update_operator());
                if bound {
                    put(t, "eval or arguments bound or assigned");
                }
            }
            k if k.is_strict_mode_contextual_keyword()
                || (k == Kind::Yield && !generators)
                || k == Kind::Interface =>
            {
                let next = kind(at + 1);
                let key = next == Some(Kind::Colon);
                let declaration = k == Kind::Let
                    && next.is_some_and(|n| {
                        matches!(n, Kind::LBrack | Kind::LCurly) || n.is_identifier_name()
                    });
                if !key && !declaration {
                    put(t, "a name strict mode reserves");
                }
            }
            _ => {}
        }
    }
    out.sort();
    out.dedup();
    out
}

/// `type` of a `package.json`: `Ok(Some(t))` for a string `"type"`, `Ok(None)` for none (or a
/// value that is not a string, which Node reads as none), `Err` when the text is not JSON.
pub fn package_type(text: &str) -> Result<Option<String>, String> {
    package_fields(text).map(|(t, _)| t)
}

/// `package_type`, and whether the object has a `"main"` member.
pub fn package_fields(text: &str) -> Result<(Option<String>, bool), String> {
    // J105-MSX (MSR m2): Node skips a leading byte order mark (U+FEFF) before parsing.
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut p = Json {
        s: text.as_bytes(),
        at: 0,
        main: false,
    };
    p.ws();
    let found = p.top()?;
    p.ws();
    if p.at != p.s.len() {
        return Err(format!("unexpected text at byte {}", p.at));
    }
    Ok((found, p.main))
}

struct Json<'s> {
    s: &'s [u8],
    at: usize,
    main: bool,
}

impl Json<'_> {
    fn ws(&mut self) {
        while self.at < self.s.len() && matches!(self.s[self.at], b' ' | b'\t' | b'\n' | b'\r') {
            self.at += 1;
        }
    }

    fn eat(&mut self, b: u8) -> Result<(), String> {
        if self.s.get(self.at) == Some(&b) {
            self.at += 1;
            Ok(())
        } else {
            Err(format!("expected '{}' at byte {}", b as char, self.at))
        }
    }

    /// The top-level value; the `"type"` member's string when it is an object.
    fn top(&mut self) -> Result<Option<String>, String> {
        if self.s.get(self.at) != Some(&b'{') {
            self.value()?;
            return Ok(None);
        }
        self.at += 1;
        self.ws();
        let mut found = None;
        if self.s.get(self.at) == Some(&b'}') {
            self.at += 1;
            return Ok(None);
        }
        loop {
            self.ws();
            let key = self.string()?;
            self.ws();
            self.eat(b':')?;
            self.ws();
            if key == "main" {
                self.main = true;
            }
            if key == "type" && self.s.get(self.at) == Some(&b'"') {
                found = Some(self.string()?);
            } else {
                if key == "type" {
                    found = None;
                }
                self.value()?;
            }
            self.ws();
            match self.s.get(self.at) {
                Some(b',') => self.at += 1,
                Some(b'}') => {
                    self.at += 1;
                    return Ok(found);
                }
                _ => return Err(format!("expected ',' or '}}' at byte {}", self.at)),
            }
        }
    }

    fn value(&mut self) -> Result<(), String> {
        match self.s.get(self.at) {
            Some(b'"') => self.string().map(|_| ()),
            Some(b'{') => {
                self.at += 1;
                self.ws();
                if self.s.get(self.at) == Some(&b'}') {
                    self.at += 1;
                    return Ok(());
                }
                loop {
                    self.ws();
                    self.string()?;
                    self.ws();
                    self.eat(b':')?;
                    self.ws();
                    self.value()?;
                    self.ws();
                    match self.s.get(self.at) {
                        Some(b',') => self.at += 1,
                        Some(b'}') => {
                            self.at += 1;
                            return Ok(());
                        }
                        _ => return Err(format!("expected ',' or '}}' at byte {}", self.at)),
                    }
                }
            }
            Some(b'[') => {
                self.at += 1;
                self.ws();
                if self.s.get(self.at) == Some(&b']') {
                    self.at += 1;
                    return Ok(());
                }
                loop {
                    self.ws();
                    self.value()?;
                    self.ws();
                    match self.s.get(self.at) {
                        Some(b',') => self.at += 1,
                        Some(b']') => {
                            self.at += 1;
                            return Ok(());
                        }
                        _ => return Err(format!("expected ',' or ']' at byte {}", self.at)),
                    }
                }
            }
            Some(b't') => self.word("true"),
            Some(b'f') => self.word("false"),
            Some(b'n') => self.word("null"),
            Some(b'-' | b'0'..=b'9') => self.number(),
            _ => Err(format!("unexpected value at byte {}", self.at)),
        }
    }

    fn word(&mut self, w: &str) -> Result<(), String> {
        if self.s[self.at..].starts_with(w.as_bytes()) {
            self.at += w.len();
            Ok(())
        } else {
            Err(format!("unexpected value at byte {}", self.at))
        }
    }

    fn number(&mut self) -> Result<(), String> {
        let start = self.at;
        if self.s.get(self.at) == Some(&b'-') {
            self.at += 1;
        }
        let digits = |p: &mut Self| {
            let from = p.at;
            while p.s.get(p.at).is_some_and(u8::is_ascii_digit) {
                p.at += 1;
            }
            p.at > from
        };
        match self.s.get(self.at) {
            Some(b'0') => self.at += 1,
            Some(b'1'..=b'9') => {
                digits(self);
            }
            _ => return Err(format!("bad number at byte {start}")),
        }
        if self.s.get(self.at) == Some(&b'.') {
            self.at += 1;
            if !digits(self) {
                return Err(format!("bad number at byte {start}"));
            }
        }
        if matches!(self.s.get(self.at), Some(b'e' | b'E')) {
            self.at += 1;
            if matches!(self.s.get(self.at), Some(b'+' | b'-')) {
                self.at += 1;
            }
            if !digits(self) {
                return Err(format!("bad number at byte {start}"));
            }
        }
        Ok(())
    }

    fn string(&mut self) -> Result<String, String> {
        self.eat(b'"')?;
        let mut out = Vec::new();
        loop {
            match self.s.get(self.at) {
                None => return Err("unterminated string".to_string()),
                Some(b'"') => {
                    self.at += 1;
                    return String::from_utf8(out).map_err(|_| "invalid UTF-8".to_string());
                }
                Some(b'\\') => {
                    let Some(&e) = self.s.get(self.at + 1) else {
                        return Err("unterminated string".to_string());
                    };
                    self.at += 2;
                    match e {
                        b'"' | b'\\' | b'/' => out.push(e),
                        b'b' => out.push(8),
                        b'f' => out.push(12),
                        b'n' => out.push(b'\n'),
                        b'r' => out.push(b'\r'),
                        b't' => out.push(b'\t'),
                        b'u' => {
                            let hex = self
                                .s
                                .get(self.at..self.at + 4)
                                .and_then(|h| std::str::from_utf8(h).ok())
                                .and_then(|h| u32::from_str_radix(h, 16).ok())
                                .ok_or_else(|| format!("bad \\u escape at byte {}", self.at))?;
                            self.at += 4;
                            // A lone surrogate is kept as U+FFFD: only `"type"` is read.
                            let c = char::from_u32(hex).unwrap_or('\u{fffd}');
                            let mut buf = [0u8; 4];
                            out.extend_from_slice(c.encode_utf8(&mut buf).as_bytes());
                        }
                        _ => return Err(format!("bad escape at byte {}", self.at - 1)),
                    }
                }
                Some(&c) if c < 0x20 => {
                    return Err(format!("control character in a string at byte {}", self.at));
                }
                Some(&c) => {
                    out.push(c);
                    self.at += 1;
                }
            }
        }
    }
}

/// The nearest `package.json` above `path` among `scopes` (the longest directory that holds it).
pub fn nearest_scope<'s>(path: &str, scopes: &'s [Scope]) -> Option<&'s Scope> {
    scopes
        .iter()
        .filter(|s| s.dir.is_empty() || path.starts_with(&format!("{}/", s.dir)))
        .max_by_key(|s| s.dir.len())
}

/// How Node 26 loads `path`: by its extension, else (`.js`) by the `"type"` of the nearest
/// `package.json`, else by syntax detection (`parses_as_script`: the text parses as a CommonJS
/// script). `Err` is the refusal line of a `package.json` that is not JSON.
pub fn module_kind(
    path: &str,
    scope: Option<&Scope>,
    parses_as_script: &dyn Fn() -> bool,
) -> Result<ModuleKind, String> {
    if path.ends_with(".cjs") {
        return Ok(ModuleKind::Cjs);
    }
    // J105-MSX2 (MSR i2, probe r19): Node v26.13.0 runs a `.ts` file under `"type": "commonjs"`
    // (type stripping) as CommonJS, so an ES import of its names throws; the compile reads every
    // `.ts` file as an ES module, as tsc does. The two disagree: refused, loudly.
    if path.ends_with(".ts")
        && let Some(scope) = scope
        && matches!(package_type(&scope.text), Ok(Some(t)) if t == "commonjs")
    {
        let at = if scope.dir.is_empty() {
            "package.json".to_string()
        } else {
            format!("{}/package.json", scope.dir)
        };
        return Err(format!(
            "{path}:1:1: unsupported global module (a .ts file under \"type\": \"commonjs\" (the nearest package.json, {at}): Node runs it as CommonJS, the subset compiles a .ts file as an ES module): {path}"
        ));
    }
    if !path.ends_with(".js") {
        return Ok(ModuleKind::Esm);
    }
    let declared = match scope {
        Some(scope) => match package_type(&scope.text) {
            Ok(t) => t,
            Err(why) => {
                let at = if scope.dir.is_empty() {
                    "package.json".to_string()
                } else {
                    format!("{}/package.json", scope.dir)
                };
                return Err(format!(
                    "{path}:1:1: unsupported global module (the nearest package.json, {at}, is not JSON: {why}; Node refuses to load the module): {path}"
                ));
            }
        },
        None => None,
    };
    Ok(match declared.as_deref() {
        Some("module") => ModuleKind::Esm,
        Some("commonjs") => ModuleKind::Cjs,
        _ if parses_as_script() => ModuleKind::Cjs,
        _ => ModuleKind::Esm,
    })
}

/// J105-OC2: whether Node 26 runs this `.ts` file as CommonJS although the compile reads it as an ES module: no
/// `"type": "module"` above it, and no `import` or `export` left once the types are stripped (`import { type X }` leaves
/// `import {}`). `import.meta` is refused, and a top-level `await` has its own trailer.
pub fn typescript_runs_as_script(path: &str, program: &Program<'_>, scope: Option<&Scope>) -> bool {
    let typed_module =
        scope.is_some_and(|s| matches!(package_type(&s.text), Ok(Some(t)) if t == "module"));
    !crate::esm::esm_for_certain(path, program, typed_module)
        && !program.body.iter().any(|statement| match statement {
            Statement::ImportDeclaration(i) => !i.import_kind.is_type(),
            Statement::ExportNamedDeclaration(e) => !e.export_kind.is_type(),
            Statement::ExportFromDeclaration(e) => !e.export_kind.is_type(),
            _ => false,
        })
}

/// The module a `require(spec)` from `importer` loads, when it is one of the call's (`known`).
/// J105-MSX (MSR B2): a relative specifier walks Node's CommonJS order against what `exists`
/// (a file on disk, or a module of the call): the file itself, `<spec>.js`, `<spec>.json`,
/// `<spec>.node`, then the directory: its own `package.json` `"main"` (`main_of`; J105-MO1: the
/// main as a file, then as a directory, as Node loads it, when the call has the package.json's
/// text; refused when only the file on disk is known; J105-MOX, MOR B2: resolved against the
/// directory as Node's `path.resolve` does, so it may leave it), `index.js`, `index.json`,
/// `index.node`. The first that exists is the one Node loads: when it is not a compiled module
/// (a `.json`, an addon, a file the call does not compile), `Err(None)`, so that the require is
/// refused rather than bound to a later candidate. A bare one resolves as Node's resolver does in
/// a package the call maps with its package.json (`package_entry`; `Err(Some(why))` where Node
/// throws), else as an import does.
pub fn resolve_require(
    importer: &str,
    spec: &str,
    packages: &[Package],
    known: &dyn Fn(&str) -> bool,
    exists: &dyn Fn(&str) -> bool,
    main_of: &dyn Fn(&str) -> Option<Option<String>>,
) -> Result<String, Option<ResolveError>> {
    let hit = |candidate: String| {
        if known(&candidate) {
            Ok(candidate)
        } else {
            Err(None)
        }
    };
    if spec.starts_with("./") || spec.starts_with("../") {
        let mut parts: Vec<&str> = importer.split('/').collect();
        parts.pop();
        for piece in spec.split('/') {
            match piece {
                "." | "" => {}
                ".." => {
                    parts.pop().ok_or(None)?;
                }
                other => parts.push(other),
            }
        }
        let joined = parts.join("/");
        let trailing = spec.ends_with('/');
        let mut candidates = Vec::new();
        if !trailing {
            candidates.extend(as_file(&joined));
        }
        if let Some(found) = candidates.into_iter().find(|c| known(c) || exists(c)) {
            return hit(found);
        }
        // A directory whose own package.json names a "main" loads that file (as a file, then as a
        // directory; a main that names nothing falls back to `index.js`, Node's DEP0128). Its
        // text unknown: refused.
        match main_of(&joined) {
            Some(None) => return Err(None),
            Some(Some(main)) => {
                let Some(base) = join_path(&joined, &main) else {
                    return Err(Some(format!(
                        "{spec}: its \"main\" {main} leaves the directories the call compiles"
                    )));
                };
                let mut c = as_file(&base);
                c.extend(as_index(&base));
                if let Some(found) = c.into_iter().find(|p| known(p) || exists(p)) {
                    return hit(found);
                }
            }
            None => {}
        }
        return match as_index(&joined)
            .into_iter()
            .find(|c| known(c) || exists(c))
        {
            Some(found) => hit(found),
            None => Err(None),
        };
    }
    if spec.starts_with("node:") || spec.starts_with('/') {
        return Err(None);
    }
    // J105-MO1 (C02): a mapped package with its package.json resolves as Node's CommonJS
    // resolver does (`exports` with the require conditions, else `main`, else `index.js`).
    let found = |p: &str| known(p) || exists(p);
    if let Some(entry) = package_entry(spec, packages, REQUIRE_CONDITIONS, true, &found) {
        return match entry {
            Ok(Some(m)) => hit(m),
            Ok(None) => Err(None),
            Err(why) => Err(Some(why)),
        };
    }
    match resolve_module(importer, spec, packages, known) {
        Some(m) => hit(m),
        None => Err(None),
    }
}

/// J105-MO1: the conditions Node 26 matches in a package's `exports` for a `require` and for
/// an `import` (`module-sync` is on by default since Node 22.10). J105-MOX (MOR B2): Node's
/// default conditions also hold `node-addons` (on unless `--no-addons`).
pub const REQUIRE_CONDITIONS: &[&str] =
    &["require", "node", "node-addons", "module-sync", "default"];
pub const IMPORT_CONDITIONS: &[&str] = &["import", "node", "node-addons", "module-sync", "default"];

/// J105-MOX (MOR B2): why Node's resolver throws for a specifier (the refusal's reason, naming
/// Node's error code), or why the call cannot follow it.
pub type ResolveError = String;

/// J105-MO1 (C02): the module a bare `spec` (`name` or `name/sub`) names in a package the call
/// maps (`--package name=DIR`) whose own `package.json` the call has (`Package::json`) and for
/// which the call gives no export map of its own, resolved as Node's resolver does:
/// - its `exports` (a string, an array, a conditions object or a subpath map, `*` patterns too),
///   matched with `conditions` in the object's key order (`exports_resolve`): the target, as
///   written (Node probes no extension). J105-MOX (MOR B2): where Node throws, `Err` with its
///   error code: a subpath it does not export (or a `null` target) is
///   ERR_PACKAGE_PATH_NOT_EXPORTED, a target that does not start with `./` or names a `.`, `..`
///   or `node_modules` segment is ERR_INVALID_PACKAGE_TARGET, an `exports` object mixing
///   `.`-subpath and condition keys (or a numeric condition key) is ERR_INVALID_PACKAGE_CONFIG;
/// - without `exports`, for a `require` (`cjs`): `name/sub` as a file (`sub`, `.js`, `.json`,
///   `.node`) then as a directory (`index.js`, ...); `name` through its `main` (as a file, then as
///   a directory), then `index.js`, `index.json`, `index.node`; for an `import`, `name` through a
///   string `main` the same way (Node's legacy main resolution). `found` answers whether a path
///   exists (a module of the call or a file on disk): the first that does is the module
///   (`Ok(None)`: none does). A `main` that leaves the package's directory (Node follows it) is
///   `Err`: the call maps the package's directory only.
///
/// `None`: the package is not one of these (the caller resolves it as before).
pub fn package_entry(
    spec: &str,
    packages: &[Package],
    conditions: &[&str],
    cjs: bool,
    found: &dyn Fn(&str) -> bool,
) -> Option<Result<Option<String>, ResolveError>> {
    use crate::dictverify::Json;
    let (name, sub) = match spec.split_once('/') {
        Some((name, sub)) => (name, Some(sub)),
        None => (spec, None),
    };
    let package = packages.iter().find(|p| p.name == name)?;
    if !package.exports.is_empty() {
        return None;
    }
    let json = Json::parse(package.json.as_deref()?.trim_start_matches('\u{feff}')).ok()?;
    if let Some(exports) = json.get("exports").filter(|e| **e != Json::Null) {
        let subpath = sub.map_or(".".to_string(), |s| format!("./{s}"));
        return Some(
            exports_resolve(exports, &subpath, conditions, name)
                .map(|t| below(name, &t))
                .and_then(|t| {
                    t.map(Some).ok_or_else(|| {
                        format!("{spec}: a target that leaves {name}'s directory (Node: ERR_INVALID_PACKAGE_TARGET)")
                    })
                }),
        );
    }
    // An `import` without `exports`: a subpath and a package without a string `main` resolve as
    // before (`resolve_module`); its `main` as Node's legacy main resolution reads it.
    if !cjs && (sub.is_some() || !matches!(json.get("main"), Some(Json::Str(m)) if !m.is_empty())) {
        return None;
    }
    let first = |candidates: Vec<String>| candidates.into_iter().find(|c| found(c));
    if let Some(sub) = sub {
        let Some(base) = below(name, &format!("./{sub}")) else {
            return Some(Err(format!(
                "{spec}: a path that leaves {name}'s directory, which the call does not map"
            )));
        };
        let mut c = as_file(&base);
        c.extend(as_index(&base));
        return Some(Ok(first(c)));
    }
    let mut c = Vec::new();
    if let Some(Json::Str(main)) = json.get("main")
        && !main.is_empty()
    {
        let Some(base) = below(name, main) else {
            return Some(Err(format!(
                "{spec}: {name}'s \"main\" {main} leaves its directory, which the call does not map"
            )));
        };
        c.extend(as_file(&base));
        c.extend(as_index(&base));
    }
    c.extend(as_index(name));
    Some(Ok(first(c)))
}

/// `base` as Node's CommonJS loader tries a file: itself, then `.js`, `.json`, `.node`.
fn as_file(base: &str) -> Vec<String> {
    let mut c = vec![base.to_string()];
    c.extend(
        [".js", ".json", ".node"]
            .iter()
            .map(|e| format!("{base}{e}")),
    );
    c
}

/// `base` as a directory's index: `index.js`, `index.json`, `index.node`.
fn as_index(base: &str) -> Vec<String> {
    ["index.js", "index.json", "index.node"]
        .iter()
        .map(|i| format!("{base}/{i}"))
        .collect()
}

/// `target` (relative to the package's directory) below the package `name`, normalized; `None`
/// when it leaves the package.
fn below(name: &str, target: &str) -> Option<String> {
    let mut parts: Vec<&str> = vec![name];
    for piece in target.split('/') {
        match piece {
            "." | "" => {}
            ".." => {
                if parts.len() == 1 {
                    return None;
                }
                parts.pop();
            }
            other => parts.push(other),
        }
    }
    Some(parts.join("/"))
}

/// J105-MOX (MOR B2): `target` resolved against the directory `dir` (a path of the call, `""`
/// for its root), as Node's `path.resolve` does: it may leave `dir`; `None` above the call's root.
fn join_path(dir: &str, target: &str) -> Option<String> {
    let mut parts: Vec<&str> = dir.split('/').filter(|p| !p.is_empty()).collect();
    for piece in target.split('/') {
        match piece {
            "." | "" => {}
            ".." => {
                parts.pop()?;
            }
            other => parts.push(other),
        }
    }
    Some(parts.join("/"))
}

/// The outcome of Node's PACKAGE_TARGET_RESOLVE: a target, `null` (the subpath is not exported:
/// stop), or `undefined` (no condition matched: the caller goes on).
enum Target {
    Path(String),
    Null,
    Undefined,
}

/// Node's PACKAGE_EXPORTS_RESOLVE: the target `exports` gives `subpath` (`.` or `./sub`).
/// J105-MOX (MOR B2): `Err` where Node throws, with its error code.
fn exports_resolve(
    exports: &crate::dictverify::Json,
    subpath: &str,
    conditions: &[&str],
    name: &str,
) -> Result<String, ResolveError> {
    use crate::dictverify::Json;
    let spec = if subpath == "." {
        name.to_string()
    } else {
        format!("{name}/{}", &subpath[2..])
    };
    let not_exported = || {
        if subpath == "." {
            format!(
                "{spec}: {name}'s \"exports\" defines no main export for these conditions (Node: ERR_PACKAGE_PATH_NOT_EXPORTED)"
            )
        } else {
            format!(
                "{spec}: a subpath {name}'s \"exports\" does not export (Node: ERR_PACKAGE_PATH_NOT_EXPORTED)"
            )
        }
    };
    // isConditionalExportsMainSugar: a string or an array, or an object whose keys all start
    // with no `.` (an empty key counts as a condition); mixed keys throw.
    let sugar = match exports {
        Json::Str(_) | Json::Arr(_) => true,
        Json::Obj(fields) => {
            let cond = |k: &str| k.is_empty() || !k.starts_with('.');
            let mut keys = fields.iter().map(|(k, _)| cond(k));
            let first = keys.next().unwrap_or(false);
            if keys.any(|c| c != first) {
                return Err(format!(
                    "{spec}: {name}'s \"exports\" mixes keys that start with '.' and keys that do not (Node: ERR_INVALID_PACKAGE_CONFIG)"
                ));
            }
            first
        }
        _ => false,
    };
    let finish = |t: Target| match t {
        Target::Path(p) => Ok(p),
        Target::Null | Target::Undefined => Err(not_exported()),
    };
    if sugar {
        if subpath != "." {
            return Err(not_exported());
        }
        return finish(target_resolve(exports, None, conditions, &spec)?);
    }
    let Json::Obj(fields) = exports else {
        return Err(not_exported());
    };
    if !subpath.contains('*')
        && !subpath.ends_with('/')
        && let Some((_, t)) = fields.iter().find(|(k, _)| k == subpath)
    {
        return finish(target_resolve(t, None, conditions, &spec)?);
    }
    // A `*` pattern: the longest prefix wins (PATTERN_KEY_COMPARE), then the longer key.
    let mut best: Option<(&str, &Json, String)> = None;
    for (key, t) in fields {
        let Some((pre, post)) = key.split_once('*') else {
            continue;
        };
        if post.contains('*')
            || !subpath.starts_with(pre)
            || subpath.len() < key.len()
            || !subpath.ends_with(post)
        {
            continue;
        }
        let better = match &best {
            None => true,
            Some((k, _, _)) => {
                let kpre = k.split_once('*').map_or(*k, |(p, _)| p);
                pre.len() > kpre.len() || (pre.len() == kpre.len() && key.len() > k.len())
            }
        };
        if better {
            let star = subpath[pre.len()..subpath.len() - post.len()].to_string();
            best = Some((key, t, star));
        }
    }
    let Some((_, t, star)) = best else {
        return Err(not_exported());
    };
    finish(target_resolve(t, Some(&star), conditions, &spec)?)
}

/// A path segment Node's `invalidSegmentRegEx` rejects in a target: `.`, `..` or
/// `node_modules`, case-insensitive, percent-encoded letters too.
fn invalid_segment(piece: &str) -> bool {
    let mut decoded = String::new();
    let bytes = piece.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && i + 2 < bytes.len()
            && let Ok(b) = u8::from_str_radix(&piece[i + 1..i + 3], 16)
        {
            decoded.push(b as char);
            i += 3;
            continue;
        }
        decoded.push(bytes[i] as char);
        i += 1;
    }
    let d = decoded.to_ascii_lowercase();
    d == "." || d == ".." || d == "node_modules"
}

/// Node's PACKAGE_TARGET_RESOLVE (its `resolvePackageTarget`, Node 26): a string target
/// (`./...`, `*` replaced); a conditions object: the first key that is `default` or one of
/// `conditions` whose target is not `undefined` (a `null` stops); an array: the first entry that
/// resolves, an invalid target or a `null` entry going on to the next (the last of those is the
/// answer when none resolves); `null`: not exported. `Err` (J105-MOX, MOR B2) where Node throws.
fn target_resolve(
    target: &crate::dictverify::Json,
    star: Option<&str>,
    conditions: &[&str],
    spec: &str,
) -> Result<Target, ResolveError> {
    use crate::dictverify::Json;
    let invalid = |t: &str| {
        format!("{spec}: an invalid \"exports\" target {t:?} (Node: ERR_INVALID_PACKAGE_TARGET)")
    };
    match target {
        Json::Str(t) => {
            if !t.starts_with("./") || t[2..].split(['/', '\\']).any(invalid_segment) {
                return Err(invalid(t));
            }
            let Some(s) = star else {
                return Ok(Target::Path(t.clone()));
            };
            if s.split(['/', '\\']).any(invalid_segment) {
                return Err(format!(
                    "{spec}: a pattern match with a '.', '..' or 'node_modules' segment (Node: ERR_INVALID_MODULE_SPECIFIER)"
                ));
            }
            Ok(Target::Path(t.replace('*', s)))
        }
        Json::Obj(fields) => {
            if fields.iter().any(|(k, _)| is_array_index(k)) {
                return Err(format!(
                    "{spec}: an \"exports\" conditions object with a numeric key (Node: ERR_INVALID_PACKAGE_CONFIG)"
                ));
            }
            for (key, value) in fields {
                if key == "default" || conditions.contains(&key.as_str()) {
                    match target_resolve(value, star, conditions, spec)? {
                        Target::Undefined => continue,
                        other => return Ok(other),
                    }
                }
            }
            Ok(Target::Undefined)
        }
        Json::Arr(items) => {
            if items.is_empty() {
                return Ok(Target::Null);
            }
            let mut last: Option<Result<Target, ResolveError>> = None;
            for item in items {
                match target_resolve(item, star, conditions, spec) {
                    Err(e) => last = Some(Err(e)),
                    Ok(Target::Undefined) => {}
                    Ok(Target::Null) => last = Some(Ok(Target::Null)),
                    Ok(path) => return Ok(path),
                }
            }
            last.unwrap_or(Ok(Target::Undefined))
        }
        Json::Null => Ok(Target::Null),
        other => Err(invalid(&format!("{other:?}"))),
    }
}

/// A canonical array index (`0` .. `4294967294`), which an `exports` conditions object may not hold.
fn is_array_index(key: &str) -> bool {
    !key.is_empty()
        && key.bytes().all(|b| b.is_ascii_digit())
        && (key == "0" || !key.starts_with('0'))
        && key.parse::<u64>().is_ok_and(|n| n < 4_294_967_295)
}

/// `require('<literal>')`: the literal's value and its text (quotes included).
fn require_call<'e>(e: &'e Expression<'_>, source: &'e str) -> Option<(String, &'e str)> {
    let Expression::CallExpression(c) = e.without_parentheses() else {
        return None;
    };
    let Expression::Identifier(callee) = &c.callee else {
        return None;
    };
    if callee.name != "require" || c.optional || c.arguments.len() != 1 {
        return None;
    }
    let Argument::StringLiteral(lit) = &c.arguments[0] else {
        return None;
    };
    let value = lit.value.as_str()?.to_string();
    Some((
        value,
        &source[lit.span.start as usize..lit.span.end as usize],
    ))
}

/// `module.exports = <right>` as a top-level statement: its right side.
fn module_exports_assignment<'p, 'a>(stmt: &'p Statement<'a>) -> Option<&'p Expression<'a>> {
    let Statement::ExpressionStatement(e) = stmt else {
        return None;
    };
    let Expression::AssignmentExpression(a) = &e.expression else {
        return None;
    };
    if a.operator != AssignmentOperator::Assign {
        return None;
    }
    let AssignmentTarget::StaticMemberExpression(m) = &a.left else {
        return None;
    };
    let Expression::Identifier(object) = &m.object else {
        return None;
    };
    (object.name == "module" && m.property.name == "exports").then_some(&a.right)
}

/// The CommonJS rewrite of `source` (a CommonJS module, `program` its parse and `tokens` its
/// tokens). `cjs_target` answers whether a module of the call is CommonJS. Returns the rewritten
/// text (when anything was rewritten) and what the lowering needs.
#[allow(clippy::too_many_arguments)]
pub fn rewrite(
    path: &str,
    source: &str,
    program: &Program<'_>,
    tokens: &[Token],
    packages: &[Package],
    known: &dyn Fn(&str) -> bool,
    exists: &dyn Fn(&str) -> bool,
    main_of: &dyn Fn(&str) -> Option<Option<String>>,
    cjs_target: &dyn Fn(&str) -> bool,
) -> (Option<String>, CjsInfo) {
    let mut info = CjsInfo::default();
    // J105-MOX (owner ruling Q-MOR-1 (A)): sloppy mode (no `'use strict'`) compiles with sloppy
    // write semantics (`CjsInfo::sloppy`); `this` outside a class and `arguments` are refused in
    // every module, so no compiled site sees sloppy `this` or `arguments` aliasing. Every other
    // construct only sloppy mode allows is refused where it stands (`CjsInfo::sloppy_syntax`).
    if !program
        .directives
        .iter()
        .any(|d| d.directive.as_str() == "use strict")
    {
        info.sloppy = true;
        info.sloppy_syntax = sloppy_syntax(source, tokens);
    }
    let bound = bound_names(program);
    if ["require", "module", "exports"]
        .iter()
        .any(|n| bound.contains(*n))
        || source.contains("module$exports")
    {
        info.refusals.push((
            0,
            0,
            "global module (a CommonJS module that binds require, module or exports itself, or spells module$exports)".to_string(),
        ));
        return (None, info);
    }
    info.names = crate::lower::cjs_names::detect(source, tokens);
    let text = |t: &Token| &source[t.start() as usize..t.end() as usize];
    let after_member =
        |at: usize| at > 0 && matches!(tokens[at - 1].kind(), Kind::Dot | Kind::QuestionDot);
    let mut module_tokens = Vec::new();
    let mut exports_tokens = 0usize;
    for (at, t) in tokens.iter().enumerate() {
        if !t.kind().is_identifier_name() || after_member(at) {
            continue;
        }
        match text(t) {
            "module" => module_tokens.push(at),
            "exports" => {
                let key = tokens.get(at + 1).is_some_and(|n| n.kind() == Kind::Colon);
                if !key {
                    exports_tokens += 1;
                }
            }
            _ => {}
        }
    }
    let mut bytes = source.as_bytes().to_vec();
    let mut changed = false;
    let declared = top_level_names(program);
    let mut fresh_n = 0usize;
    let mut fresh = |bytes_src: &str| loop {
        let name = format!("_rq{fresh_n}");
        fresh_n += 1;
        if !bytes_src.contains(&name) {
            return name;
        }
    };
    // The static form: one `module` (in one top-level `module.exports = E`) and no `exports`.
    let assignments: Vec<(&Statement<'_>, &Expression<'_>)> = program
        .body
        .iter()
        .filter_map(|s| module_exports_assignment(s).map(|e| (s, e)))
        .collect();
    let is_static = module_tokens.len() == 1 && exports_tokens == 0 && assignments.len() == 1;
    if is_static {
        let (stmt, right) = assignments[0];
        let start = stmt.span().start as usize;
        let mut direct = false;
        let with = match right.without_parentheses() {
            Expression::Identifier(id) if declared.contains(id.name.as_str()) => {
                direct = true;
                "export default ".to_string()
            }
            _ => match FRESH.iter().find(|n| !source.contains(*n)) {
                Some(name) => {
                    info.default_name = Some((*name).to_string());
                    format!("const {name} = ")
                }
                None => String::new(),
            },
        };
        if !with.is_empty() && overwrite(&mut bytes, start, right.span().start as usize, &with) {
            if direct {
                info.export_at = Some(stmt.span().start);
            }
            changed = true;
        } else {
            info.default_name = None;
        }
    } else {
        // Every other CommonJS module (one that never names `module` or `exports` too: its
        // `module.exports` is still the fresh `{}` a require or an import hands over).
        info.dynamic = true;
        for &at in &module_tokens {
            let t = &tokens[at];
            if let (Some(dot), Some(member)) = (tokens.get(at + 1), tokens.get(at + 2))
                && dot.kind() == Kind::Dot
                && dot.start() == t.end()
                && member.start() == dot.end()
                && text(member) == "exports"
            {
                let start = t.start() as usize;
                bytes[start..start + 14].copy_from_slice(b"module$exports");
                changed = true;
            }
        }
    }
    // The requires the lowering writes where they stand.
    for stmt in &program.body {
        let stmt_start = stmt.span().start;
        if let Statement::VariableDeclaration(v) = stmt
            && v.declarations.len() == 1
            && !v.declare
            && let Some(init) = &v.declarations[0].init
            && let Some((spec, raw)) = require_call(init, source)
        {
            let target = match resolve_require(path, &spec, packages, known, exists, main_of) {
                Ok(target) => target,
                Err(why) => {
                    if let Some(why) = why {
                        info.unresolved
                            .insert(init.without_parentheses().span().start, why);
                    }
                    continue;
                }
            };
            if !cjs_target(&target) {
                continue;
            }
            // J105-MOX (MOR, gopd): a `var` / `let` the module writes again (`$g = null` in a
            // `catch`) stays a module binding the require's value initializes: the require is a
            // fresh import name, as a destructuring one is, so the write is the module's own.
            let written = |name: &str| {
                tokens.iter().enumerate().any(|(at, t)| {
                    t.kind().is_identifier_name()
                        && !after_member(at)
                        && text(t) == name
                        && t.start() != v.declarations[0].id.span().start
                        && (tokens.get(at + 1).is_some_and(|n| {
                            n.kind().is_assignment_operator() || n.kind().is_update_operator()
                        }) || (at > 0 && tokens[at - 1].kind().is_update_operator()))
                })
            };
            let id = match &v.declarations[0].id {
                BindingPattern::BindingIdentifier(id)
                    if v.kind != VariableDeclarationKind::Const && written(&id.name) =>
                {
                    None
                }
                BindingPattern::BindingIdentifier(id) => Some(id),
                _ => None,
            };
            match &v.declarations[0].id {
                BindingPattern::BindingIdentifier(_) if let Some(id) = id => {
                    let with = format!("import {} from {raw};", id.name);
                    let end = stmt.span().end as usize;
                    if overwrite(&mut bytes, stmt_start as usize, end, &with) {
                        info.inplace.insert(stmt_start);
                        info.resolved.insert(spec, target.clone());
                        info.targets.push(target);
                        changed = true;
                    }
                }
                BindingPattern::ObjectPattern(_) | BindingPattern::BindingIdentifier(_) => {
                    let name = fresh(source);
                    let span = init.span();
                    if overwrite(&mut bytes, span.start as usize, span.end as usize, &name) {
                        info.resolved.insert(spec.clone(), target.clone());
                        info.synthetic.push((stmt_start, name, spec));
                        info.targets.push(target);
                        changed = true;
                    }
                }
                _ => {}
            }
            continue;
        }
        // J105-G1A (row 3): `module.exports = require('./m')` (Node's lexer reads it as a
        // re-export of `m`'s names): the require is a fresh name, as in the literal below.
        let whole = module_exports_assignment(stmt)
            .and_then(|right| require_call(right, source).map(|(spec, _)| (right.span(), spec)));
        // `module.exports = { k: require('./m'), k2: name, k3: 1 }`: the requires load, in
        // order, before the object is made; nothing else in it runs code. J105-G1A (row 3): a
        // spread `...require('./m')` too (Node's lexer reads it as a re-export).
        let literal = match module_exports_assignment(stmt).map(Expression::without_parentheses) {
            Some(Expression::ObjectExpression(o)) if whole.is_none() => Some(o),
            _ => None,
        };
        if let Some((span, spec)) = whole {
            match resolve_require(path, &spec, packages, known, exists, main_of) {
                Ok(target) if cjs_target(&target) => {
                    let name = fresh(source);
                    if overwrite(&mut bytes, span.start as usize, span.end as usize, &name) {
                        info.resolved.insert(spec.clone(), target.clone());
                        info.synthetic.push((stmt_start, name, spec));
                        info.targets.push(target);
                        changed = true;
                    }
                }
                Ok(_) => {}
                Err(why) => {
                    if let Some(why) = why {
                        info.unresolved.insert(span.start, why);
                    }
                }
            }
        }
        if let Some(o) = literal {
            let mut found = Vec::new();
            let mut plain = true;
            for p in &o.properties {
                if let ObjectPropertyKind::SpreadProperty(spread) = p
                    && let Some((spec, _)) = require_call(&spread.argument, source)
                {
                    found.push((spread.argument.span(), spec));
                    continue;
                }
                let ObjectPropertyKind::ObjectProperty(p) = p else {
                    plain = false;
                    break;
                };
                if p.computed || p.method {
                    plain = false;
                    break;
                }
                match p.value.without_parentheses() {
                    Expression::Identifier(_)
                    | Expression::StringLiteral(_)
                    | Expression::NumericLiteral(_)
                    | Expression::BooleanLiteral(_)
                    | Expression::NullLiteral(_) => {}
                    value => match require_call(value, source) {
                        Some((spec, _)) => found.push((value.span(), spec)),
                        None => {
                            plain = false;
                            break;
                        }
                    },
                }
            }
            if !plain {
                continue;
            }
            for (span, spec) in found {
                let target = match resolve_require(path, &spec, packages, known, exists, main_of) {
                    Ok(target) => target,
                    Err(why) => {
                        if let Some(why) = why {
                            info.unresolved.insert(span.start, why);
                        }
                        continue;
                    }
                };
                if !cjs_target(&target) {
                    continue;
                }
                let name = fresh(source);
                if overwrite(&mut bytes, span.start as usize, span.end as usize, &name) {
                    info.resolved.insert(spec.clone(), target.clone());
                    info.synthetic.push((stmt_start, name, spec));
                    info.targets.push(target);
                    changed = true;
                }
            }
        }
    }
    let text = changed.then(|| String::from_utf8(bytes).expect("only ASCII bytes were written"));
    (text, info)
}

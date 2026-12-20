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
//!   then (a copy of the binding, as `require` returns a value).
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
    Program, Statement,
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
}

/// The refusal of a CommonJS module in sloppy mode.
pub const SLOPPY: &str = "global module (a CommonJS module without a 'use strict' directive runs in sloppy mode, which the subset does not compile)";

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

/// The module a `require(spec)` from `importer` loads, when it is one of the call's (`known`).
/// J105-MSX (MSR B2): a relative specifier walks Node's CommonJS order against what `exists`
/// (a file on disk, or a module of the call): the file itself, `<spec>.js`, `<spec>.json`,
/// `<spec>.node`, then the directory: its own `package.json` `"main"` (refused: `has_main`),
/// `index.js`, `index.json`, `index.node`. The first that exists is the one Node loads: when it
/// is not a compiled module (a `.json`, an addon, a file the call does not compile), `None`, so
/// that the require is refused rather than bound to a later candidate. A bare one resolves as
/// an import does.
pub fn resolve_require(
    importer: &str,
    spec: &str,
    packages: &[Package],
    known: &dyn Fn(&str) -> bool,
    exists: &dyn Fn(&str) -> bool,
    has_main: &dyn Fn(&str) -> bool,
) -> Option<String> {
    if spec.starts_with("./") || spec.starts_with("../") {
        let mut parts: Vec<&str> = importer.split('/').collect();
        parts.pop();
        for piece in spec.split('/') {
            match piece {
                "." | "" => {}
                ".." => {
                    parts.pop()?;
                }
                other => parts.push(other),
            }
        }
        let joined = parts.join("/");
        let trailing = spec.ends_with('/');
        let mut candidates = Vec::new();
        if !trailing {
            candidates.push(joined.clone());
            for ext in [".js", ".json", ".node"] {
                candidates.push(format!("{joined}{ext}"));
            }
        }
        for (at, candidate) in candidates.iter().enumerate() {
            if known(candidate) || exists(candidate) {
                return known(candidate).then(|| candidates.swap_remove(at));
            }
        }
        // A directory whose own package.json names a "main" loads that file: refused.
        if has_main(&joined) {
            return None;
        }
        for index in ["index.js", "index.json", "index.node"] {
            let candidate = format!("{joined}/{index}");
            if known(&candidate) || exists(&candidate) {
                return known(&candidate).then_some(candidate);
            }
        }
        return None;
    }
    if spec.starts_with("node:") || spec.starts_with('/') {
        return None;
    }
    resolve_module(importer, spec, packages, known).filter(|m| known(m))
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
    has_main: &dyn Fn(&str) -> bool,
    cjs_target: &dyn Fn(&str) -> bool,
) -> (Option<String>, CjsInfo) {
    let mut info = CjsInfo::default();
    // Sloppy mode (no `'use strict'`) differs from the module's strict lowering in what a write
    // to a read-only property, `this` in a plain call and `arguments` do: refused.
    if !program
        .directives
        .iter()
        .any(|d| d.directive.as_str() == "use strict")
    {
        info.refusals.push((0, 0, SLOPPY.to_string()));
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
            let Some(target) = resolve_require(path, &spec, packages, known, exists, has_main)
            else {
                continue;
            };
            if !cjs_target(&target) {
                continue;
            }
            match &v.declarations[0].id {
                BindingPattern::BindingIdentifier(id) => {
                    let with = format!("import {} from {raw};", id.name);
                    let end = stmt.span().end as usize;
                    if overwrite(&mut bytes, stmt_start as usize, end, &with) {
                        info.inplace.insert(stmt_start);
                        info.resolved.insert(spec, target.clone());
                        info.targets.push(target);
                        changed = true;
                    }
                }
                BindingPattern::ObjectPattern(_) => {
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
        // `module.exports = { k: require('./m'), k2: name, k3: 1 }`: the requires load, in
        // order, before the object is made; nothing else in it runs code.
        if let Some(Expression::ObjectExpression(o)) =
            module_exports_assignment(stmt).map(Expression::without_parentheses)
        {
            let mut found = Vec::new();
            let mut plain = true;
            for p in &o.properties {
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
                let Some(target) = resolve_require(path, &spec, packages, known, exists, has_main)
                else {
                    continue;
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

//! J105-G1A (row 3): the names Node v26.13.0 offers to a named ES import of a CommonJS module.
//!
//! Node does not run a CommonJS module to learn its export names: it reads them from the source
//! with its CommonJS export lexer (cjs-module-lexer's rules), then, when the module has run, reads
//! each name's value off `module.exports` once (a snapshot; `_js_ob_cjs_ns`). A name the lexer does
//! not find is a link-time `SyntaxError` ("Named export 'x' not found"). This file ports the
//! lexer's detection rules over oxc's tokens (comments, strings, templates and regular expressions
//! are already told apart there), each rule proven against Node (`tests/fixtures/g1a/cjs_*`):
//!
//! - `exports.x` / `module.exports.x` / `exports['x']` / `module.exports['x']` followed by `=`
//!   (the lexer looks at one character, so `==` and `===` count too, `+=` does not), anywhere in
//!   the file (nested functions and dead branches included), `exports` not after a `.`;
//! - `module.exports = { a, b: c, 'd': e, ...f, ...require('g') }`: shorthand and `key: identifier`
//!   properties up to the first property of any other shape (the value's identifier must be
//!   followed at once by `,` or `}`; a shorthand `get` followed by a name is an accessor);
//! - `Object.defineProperty(exports | module.exports, 'x', { [enumerable: true,] value: ... })` and
//!   the getter forms `get: function [name]() { return a[.b | ['b']][;] }` / `get() { ... }`;
//! - re-exports: `module.exports = require('m')` and `...require('m')` in the literal, whose names
//!   join this module's; a later `module.exports =` (or `==`) forgets the earlier re-exports.
//!
//! The port finds a SUBSET of what the lexer finds (a form it does not port, such as TypeScript's
//! `__exportStar`, only leaves a name out, and its import stays a loud refusal), never more. Where
//! the lexer itself could read the file otherwise than the parser (a regular expression or a
//! division in a spot a character lexer may misjudge, a `module.exports` after a Unicode space),
//! the module is marked `doubt` and every named import of it is refused.

use oxc_parser::{Kind, Token};
use std::collections::BTreeSet;

/// What the lexer port found in one CommonJS module.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CjsNames {
    /// The export names found in this module's own text (not `default`).
    pub names: BTreeSet<String>,
    /// The specifiers of its re-exports (`module.exports = require(spec)`, `...require(spec)`),
    /// as written; `None` for one the port cannot read (an escaped string).
    pub reexports: Vec<Option<String>>,
    /// Why the lexer could read the file otherwise than the parser: named imports are refused.
    pub doubt: Option<String>,
    /// J105-G1X (G1R m2): a re-export form Node's lexer reads and this port does not (TypeScript's
    /// `__exportStar(require(m), exports)`, Babel's `Object.keys(_m).forEach(...)` loop): a name
    /// the port does not find may still be one Node finds, so its refusal says so.
    pub unported: Option<&'static str>,
}

/// The lexer's rules over `tokens` (`source`'s tokens, comments excluded).
pub fn detect(source: &str, tokens: &[Token]) -> CjsNames {
    let mut scan = Scan {
        source,
        tokens,
        out: CjsNames::default(),
    };
    scan.out.doubt = regex_doubt(source, tokens);
    for at in 0..tokens.len() {
        if !scan.ident(at) {
            continue;
        }
        let start = scan.keyword_start(at);
        match scan.text(at) {
            "exports" if start == Some(true) => scan.exports_dot_assign(at, false),
            "module" if start == Some(true) => scan.module_exports(at),
            "module" if start.is_none() => {
                if scan.is(at + 1, Kind::Dot) && scan.word(at + 2, "exports") {
                    scan.out.doubt.get_or_insert_with(|| {
                        "a module.exports after a character the export lexer may read otherwise"
                            .to_string()
                    });
                }
            }
            // J105-G1X (G1R m2): the re-export forms the port leaves out.
            "__exportStar" | "__export" if start == Some(true) && scan.is(at + 1, Kind::LParen) => {
                scan.out.unported = Some("TypeScript's __exportStar(require(...), exports)");
            }
            "Object"
                if start == Some(true)
                    && scan.is(at + 1, Kind::Dot)
                    && scan.word(at + 2, "keys")
                    && scan.is(at + 3, Kind::LParen)
                    && scan.ident(at + 4)
                    && scan.is(at + 5, Kind::RParen)
                    && scan.is(at + 6, Kind::Dot)
                    && scan.word(at + 7, "forEach") =>
            {
                scan.out.unported = Some("Babel's Object.keys(_m).forEach(...) re-export loop");
            }
            "Object" if start == Some(true) => scan.object_define(at),
            _ => {}
        }
    }
    scan.out
}

struct Scan<'a> {
    source: &'a str,
    tokens: &'a [Token],
    out: CjsNames,
}

impl Scan<'_> {
    fn kind(&self, at: usize) -> Kind {
        self.tokens.get(at).map_or(Kind::Eof, Token::kind)
    }

    fn is(&self, at: usize, kind: Kind) -> bool {
        self.kind(at) == kind
    }

    fn text(&self, at: usize) -> &str {
        let t = &self.tokens[at];
        &self.source[t.start() as usize..t.end() as usize]
    }

    /// An identifier name the lexer reads as one (it reads no escape).
    fn ident(&self, at: usize) -> bool {
        at < self.tokens.len()
            && self.kind(at).is_identifier_name()
            && !self.text(at).contains('\\')
    }

    fn word(&self, at: usize, word: &str) -> bool {
        self.ident(at) && self.text(at) == word
    }

    /// The token at `at` starts where the one before ends (no space or comment between).
    fn adjacent(&self, at: usize) -> bool {
        at > 0 && at < self.tokens.len() && self.tokens[at].start() == self.tokens[at - 1].end()
    }

    /// A string literal's value, when it holds no escape (one with an escape is left out).
    fn string(&self, at: usize) -> Option<String> {
        if !self.is(at, Kind::Str) {
            return None;
        }
        let raw = self.text(at);
        let inner = &raw[1..raw.len() - 1];
        (!inner.contains('\\')).then(|| inner.to_string())
    }

    /// The lexer reads a keyword only at a start: the character before is a line break, a space or
    /// a punctuator other than `.`. `None`: a character it may read otherwise (a Unicode space).
    fn keyword_start(&self, at: usize) -> Option<bool> {
        let start = self.tokens[at].start() as usize;
        let Some(c) = self.source[..start].chars().next_back() else {
            return Some(true);
        };
        if !c.is_ascii() {
            return None;
        }
        Some(matches!(c, '\t' | '\n' | '\u{b}' | '\u{c}' | '\r' | ' ') || is_punctuator_not_dot(c))
    }

    fn is_assign_char(&self, at: usize) -> bool {
        matches!(self.kind(at), Kind::Eq | Kind::Eq2 | Kind::Eq3)
    }

    /// `exports` at `at`: `.x =`, `['x'] =`, and (`module.exports`, `assign`) `= {...}` /
    /// `= require(...)`.
    fn exports_dot_assign(&mut self, at: usize, assign: bool) {
        let next = at + 1;
        if self.is(next, Kind::Dot) {
            if self.ident(next + 1) && self.is_assign_char(next + 2) {
                let name = self.text(next + 1).to_string();
                self.out.names.insert(name);
            }
        } else if self.is(next, Kind::LBrack) {
            if self.is(next + 1, Kind::Str)
                && self.is(next + 2, Kind::RBrack)
                && self.is_assign_char(next + 3)
                && let Some(name) = self.string(next + 1)
            {
                self.out.names.insert(name);
            }
        } else if assign && self.is_assign_char(next) {
            // Any `=` after `module.exports` forgets the re-exports found before it.
            self.out.reexports.clear();
            if self.is(next, Kind::Eq) {
                if self.is(next + 1, Kind::LCurly) {
                    self.literal(next + 1);
                } else if let Some((spec, _)) = self.require(next + 1) {
                    self.out.reexports.push(spec);
                }
            }
        }
    }

    /// `module` at `at`: `module.exports`.
    fn module_exports(&mut self, at: usize) {
        if self.is(at + 1, Kind::Dot) && self.word(at + 2, "exports") {
            self.exports_dot_assign(at + 2, true);
        }
    }

    /// `require('spec')` at `at`: the specifier (`None` when escaped) and the index of `)`.
    fn require(&self, at: usize) -> Option<(Option<String>, usize)> {
        (self.word(at, "require")
            && self.is(at + 1, Kind::LParen)
            && self.is(at + 2, Kind::Str)
            && self.is(at + 3, Kind::RParen))
        .then(|| (self.string(at + 2), at + 3))
    }

    /// `module.exports = {` with `{` at `open`: cjs-module-lexer's `tryParseLiteralExports`.
    fn literal(&mut self, open: usize) {
        let mut at = open + 1;
        loop {
            // The token that must be `,` or `}`, and whether a gap before it ends the literal.
            let (after, strict) = if self.ident(at) {
                let key = self.text(at).to_string();
                if self.is(at + 1, Kind::Colon) {
                    if !self.ident(at + 2) {
                        return;
                    }
                    self.out.names.insert(key);
                    (at + 3, true)
                } else if key == "get" && self.kind(at + 1).is_identifier_name() {
                    return;
                } else {
                    self.out.names.insert(key);
                    (at + 1, false)
                }
            } else if self.is(at, Kind::Dot3) {
                if !self.adjacent(at + 1) {
                    return;
                }
                if let Some((spec, close)) = self.require(at + 1) {
                    self.out.reexports.push(spec);
                    (close + 1, false)
                } else if self.ident(at + 1) {
                    (at + 2, false)
                } else {
                    return;
                }
            } else if self.is(at, Kind::Str) {
                if self.is(at + 1, Kind::Colon) {
                    if !self.ident(at + 2) {
                        return;
                    }
                    if let Some(key) = self.string(at) {
                        self.out.names.insert(key);
                    }
                    (at + 3, true)
                } else {
                    (at + 1, false)
                }
            } else {
                return;
            };
            if strict && !self.adjacent(after) {
                return;
            }
            match self.kind(after) {
                Kind::RCurly => return,
                Kind::Comma => at = after + 1,
                _ => return,
            }
        }
    }

    /// `Object` at `at`: `Object.defineProperty(exports, 'x', { ... })`.
    fn object_define(&mut self, at: usize) {
        if !(self.is(at + 1, Kind::Dot)
            && self.word(at + 2, "defineProperty")
            && self.is(at + 3, Kind::LParen))
        {
            return;
        }
        let mut i = at + 4;
        if self.word(i, "exports") {
            i += 1;
        } else if self.word(i, "module") && self.is(i + 1, Kind::Dot) && self.word(i + 2, "exports")
        {
            i += 3;
        } else {
            return;
        }
        if !(self.is(i, Kind::Comma) && self.is(i + 1, Kind::Str) && self.is(i + 2, Kind::Comma)) {
            return;
        }
        let name = self.string(i + 1);
        i += 3;
        if !self.is(i, Kind::LCurly) {
            return;
        }
        i += 1;
        if self.word(i, "enumerable") {
            if !(self.is(i + 1, Kind::Colon)
                && self.is(i + 2, Kind::True)
                && self.is(i + 3, Kind::Comma))
            {
                return;
            }
            i += 4;
        }
        if self.word(i, "value") {
            if self.is(i + 1, Kind::Colon)
                && let Some(name) = name
            {
                self.out.names.insert(name);
            }
            return;
        }
        if !self.word(i, "get") {
            return;
        }
        i += 1;
        if self.is(i, Kind::Colon) {
            if !self.is(i + 1, Kind::Function) {
                return;
            }
            i += 2;
            if self.ident(i) && !self.is(i, Kind::LParen) {
                i += 1;
            }
        }
        if !(self.is(i, Kind::LParen)
            && self.is(i + 1, Kind::RParen)
            && self.is(i + 2, Kind::LCurly)
            && self.is(i + 3, Kind::Return)
            && self.ident(i + 4))
        {
            return;
        }
        i += 5;
        if self.is(i, Kind::Dot) {
            if !self.ident(i + 1) {
                return;
            }
            i += 2;
        } else if self.is(i, Kind::LBrack) {
            if !(self.is(i + 1, Kind::Str) && self.is(i + 2, Kind::RBrack)) {
                return;
            }
            i += 3;
        }
        if self.is(i, Kind::Semicolon) {
            i += 1;
        }
        if !self.is(i, Kind::RCurly) {
            return;
        }
        i += 1;
        if self.is(i, Kind::Comma) {
            i += 1;
        }
        if self.is(i, Kind::RCurly)
            && self.is(i + 1, Kind::RParen)
            && let Some(name) = name
        {
            self.out.names.insert(name);
        }
    }
}

/// cjs-module-lexer's punctuators (`!%&()*+,-./:;<=>?[]^{|}~`) but `.`.
fn is_punctuator_not_dot(c: char) -> bool {
    matches!(
        c,
        '!' | '%'
            | '&'
            | '('
            | ')'
            | '*'
            | '+'
            | ','
            | '-'
            | '/'
            | ':'
            | ';'
            | '<'
            | '='
            | '>'
            | '?'
            | '['
            | ']'
            | '^'
            | '{'
            | '|'
            | '}'
            | '~'
    )
}

/// A character lexer tells a regular expression from a division by the token before it. Where
/// the parser's reading is one such a lexer may get wrong (a regular expression after `)`, `]`, `}`,
/// a name or a literal; a division after `}` or a template, or after a word the lexer reads as an
/// expression keyword), Node's lexer may read the rest of the file otherwise.
fn regex_doubt(source: &str, tokens: &[Token]) -> Option<String> {
    const EXPRESSION_KEYWORDS: [&str; 15] = [
        "return",
        "typeof",
        "void",
        "delete",
        "instanceof",
        "in",
        "of",
        "new",
        "throw",
        "case",
        "do",
        "else",
        "yield",
        "await",
        "debugger",
    ];
    let text = |t: &Token| &source[t.start() as usize..t.end() as usize];
    for (at, t) in tokens.iter().enumerate() {
        let regex = t.kind() == Kind::RegExp;
        let division = matches!(t.kind(), Kind::Slash | Kind::SlashEq);
        if !regex && !division {
            continue;
        }
        let Some(before) = at.checked_sub(1).map(|b| &tokens[b]) else {
            continue;
        };
        let kind = before.kind();
        let doubtful = if regex {
            if kind.is_identifier_name() {
                !EXPRESSION_KEYWORDS.contains(&text(before))
            } else {
                matches!(
                    kind,
                    Kind::RParen
                        | Kind::RBrack
                        | Kind::RCurly
                        | Kind::Str
                        | Kind::RegExp
                        | Kind::NoSubstitutionTemplate
                        | Kind::TemplateTail
                        | Kind::PrivateIdentifier
                        | Kind::Plus2
                        | Kind::Minus2
                ) || kind.is_number()
            }
        } else {
            matches!(
                kind,
                Kind::RCurly | Kind::NoSubstitutionTemplate | Kind::TemplateTail
            ) || (kind.is_identifier_name() && EXPRESSION_KEYWORDS.contains(&text(before)))
        };
        if doubtful {
            return Some(format!(
                "a {} after `{}` at byte {}, which a character lexer may read otherwise",
                if regex {
                    "regular expression"
                } else {
                    "division"
                },
                text(before),
                t.start()
            ));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use oxc_allocator::Allocator;
    use oxc_parser::Parser;
    use oxc_span::SourceType;

    fn names(source: &str) -> CjsNames {
        let allocator = Allocator::default();
        let parsed = Parser::new(&allocator, source, SourceType::cjs())
            .with_config(oxc_parser::config::TokensParserConfig)
            .parse();
        assert!(!parsed.fatal_error, "{source}");
        detect(source, &parsed.tokens)
    }

    fn found(source: &str) -> Vec<String> {
        names(source).names.into_iter().collect()
    }

    // Each expectation is what Node v26.13.0 lists (`Object.keys` of the namespace, without
    // `default` and `module.exports`), recorded in `J105-G1A-scripts/lexer/`.
    #[test]
    fn dot_and_bracket_assignments() {
        assert_eq!(found("exports.a = 1;"), ["a"]);
        assert_eq!(
            found("exports['a'] = 1; exports[\"b\"] = 2; exports[`c`] = 3;"),
            ["a", "b"]
        );
        assert_eq!(
            found("module.exports.a = 1; module.exports[\"b\"] = 2;"),
            ["a", "b"]
        );
        assert_eq!(
            found("exports.a += 1; exports.b == 1; exports.c === 1;"),
            ["b", "c"]
        );
        assert_eq!(
            found(
                "exports.a = 1; exports.b == 1; exports.c !== 1; exports.d >= 1; exports.e != 1; exports.f === 1;"
            ),
            ["a", "b", "f"]
        );
        assert_eq!(
            found("function f(){ exports.a = 1; } if (0) { exports.b = 2; }"),
            ["a", "b"]
        );
        assert_eq!(
            found(
                "var o = {exports: {}}; o .exports.a = 1; o. exports.b = 1; !exports.c; (0,exports).d = 1; [exports.e] = [1];"
            ),
            ["b"]
        );
        assert_eq!(
            found("exports\n.a = 1; exports.\nb = 2; exports /* c */ . c /* d */ = 3;"),
            ["a", "b", "c"]
        );
        assert_eq!(
            found("exports.if = 1; exports.null = 2; exports.true = 3;"),
            ["if", "null", "true"]
        );
        assert_eq!(found("exports[0] = 1; exports[\"1\"] = 2;"), ["1"]);
        assert_eq!(
            found("var s = `${ exports.a = 1 }`; exports.b = 1;"),
            ["a", "b"]
        );
        assert_eq!(
            found(
                "var s = \"exports.a = 1\"; exports.b = 1; // exports.c = 1\n/* exports.d = 1 */"
            ),
            ["b"]
        );
        assert_eq!(found("exports = { a }; exports.b = 1;"), ["b"]);
    }

    #[test]
    fn object_literal() {
        let p = "var a=1,b=2,c=3,d=4,e=5,f={},g=7,x={y:1},get=8;";
        let f = |s: &str| found(&format!("{p} {s}"));
        assert_eq!(
            f("module.exports = { a, b: c, \"d\": e, ...f, g: 1 };"),
            ["a", "b", "d"]
        );
        assert_eq!(f("module.exports = { a: x.y, b };"), ["a"]);
        assert_eq!(f("module.exports = { a() {}, b };"), ["a"]);
        assert_eq!(f("module.exports = { a, b, };"), ["a", "b"]);
        assert_eq!(
            f("module.exports = { a, b: a, c: { x: 1 }, d };"),
            ["a", "b"]
        );
        assert_eq!(f("module.exports = { a: \"s\", b };"), Vec::<String>::new());
        assert_eq!(f("module.exports = { [a]: a, b };"), Vec::<String>::new());
        assert_eq!(
            f("module.exports = { get a() { return 1 }, b };"),
            Vec::<String>::new()
        );
        assert_eq!(f("module.exports = { get, b };"), ["b", "get"]);
        assert_eq!(f("module.exports = { async a() {}, b };"), ["async"]);
        assert_eq!(f("module.exports = { a: b , c };"), ["a"]);
        assert_eq!(f("module.exports = { ... f, c };"), Vec::<String>::new());
        assert_eq!(
            f("module.exports = { default: a, class: b, c };"),
            ["c", "class", "default"]
        );
        assert_eq!(
            f("module.exports = { a, /* x */ b, // y\n c };"),
            ["a", "b", "c"]
        );
        assert_eq!(
            f("module.exports = { a }; module.exports = { b };"),
            ["a", "b"]
        );
        assert_eq!(f("exports.a = 1; module.exports = { b };"), ["a", "b"]);
        assert_eq!(f("module.exports = foo;"), Vec::<String>::new());
        assert_eq!(f("module.exports = { a: true, b };"), ["a", "b"]);
    }

    #[test]
    fn define_property() {
        let q = "var q = {a: 1};";
        let f = |s: &str| found(&format!("{q} {s}"));
        assert_eq!(
            f(
                "Object.defineProperty(exports, \"a\", { value: 1 }); Object.defineProperty(exports, \"__esModule\", { value: true });"
            ),
            ["__esModule", "a"]
        );
        assert_eq!(
            f(
                "Object.defineProperty(exports, \"a\", { enumerable: true, get: function () { return q.a; } }); Object.defineProperty(exports, \"b\", { enumerable: true, get() { return q.b; } }); Object.defineProperty(exports, \"c\", { enumerable: true, get: () => 1 }); Object.defineProperty(exports, \"d\", { get: function () { return q.d; } });"
            ),
            ["a", "b", "d"]
        );
        assert_eq!(
            f(
                "Object.defineProperty(exports, \"a\", { enumerable: true, get: function () { return q; } }); Object.defineProperty(exports, \"b\", { enumerable: true, get: function () { return q[\"b\"]; } }); Object.defineProperty(exports, \"c\", { enumerable: true, get: function () { return q.a.b; } }); Object.defineProperty(exports, \"d\", { enumerable: true, get: function named() { return q.a } });"
            ),
            ["a", "b", "d"]
        );
        assert_eq!(
            f(
                "Object.defineProperty(exports, \"a\", { value: 1, enumerable: true }); Object.defineProperty(exports, \"b\", { enumerable: true, value: 2 }); Object.defineProperty(exports, \"c\", { writable: true, value: 3 }); Object.defineProperty(exports, `d`, { value: 4 }); Object.defineProperty(exports, \"e\", { enumerable: false, value: 5 });"
            ),
            ["a", "b"]
        );
        assert_eq!(
            f(
                "Object.defineProperty(module.exports, \"a\", { value: 1 }); Object.defineProperty(module .exports, \"b\", { value: 2 }); Object.defineProperty( exports , \"c\" , { value: 3 } );"
            ),
            ["a", "b", "c"]
        );
    }

    #[test]
    fn reexports() {
        let r = |s: &str| names(s).reexports;
        assert_eq!(
            r("module.exports = require(\"./z.js\");"),
            [Some("./z.js".to_string())]
        );
        assert_eq!(
            r("module.exports = require(\"./z.js\") || {};"),
            [Some("./z.js".to_string())]
        );
        assert_eq!(
            r("module.exports = require(\"./z.js\"); module.exports = c;"),
            Vec::<Option<String>>::new()
        );
        assert_eq!(
            r("var c; module.exports = { ...require(\"./z.js\"), c };"),
            [Some("./z.js".to_string())]
        );
        assert_eq!(
            found("var c; module.exports = { ...require(\"./z.js\"), c };"),
            ["c"]
        );
    }

    #[test]
    fn unported_reexport_forms() {
        let u = |s: &str| names(s).unported;
        assert!(u("__exportStar(require('./n.cjs'), exports);").is_some());
        assert!(u("var _n = require('./n'); Object.keys(_n).forEach(function (k) { exports[k] = _n[k]; });").is_some());
        assert!(u("exports.a = 1; Object.keys(o).length;").is_none());
        assert!(u("exports.a = 1;").is_none());
    }

    #[test]
    fn doubt() {
        assert!(
            names("if (a) /x/.test('y'); exports.a = 1;")
                .doubt
                .is_some()
        );
        assert!(names("var t = {} / 2; exports.a = 1;").doubt.is_some());
        assert!(
            names("var r = /x/; exports.a = 1; var q = a / b;")
                .doubt
                .is_none()
        );
    }
}

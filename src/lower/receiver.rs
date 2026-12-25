//! J105-LMF5: `v.m(<args>)` on `null` / `undefined`. JS reads `v.m` before it runs an argument, so the
//! TypeError comes first; a helper called as `_js_m_x(v, <args>)` tests its receiver only once Python has
//! run them. Where the receiver may be nullish and an argument can act or throw, the receiver is tested in
//! its own argument position: `v if v is not None and v is not _JS_UNDEFINED else _js_get(v, "m")`, the read that
//! throws Node's error. A receiver that is no name is bound by the test's first read (`(_js_o1 := <v>) is not None`);
//! `_js_recv(<v>, "m")` is the same test where no `:=` may stand. Every other site keeps its words.

use super::receiver_flow::Proof;
use super::*;

/// The helpers that answer any operand: they run no code of the program and never throw.
const TOTAL: &[&str] = &[
    "_js_is_nullish",
    "_js_regexp_fresh",
    "_js_strict_eq",
    "_js_truthy",
    "_js_typeof",
    "len",
    "ord",
    "type",
];

/// Evaluating the code runs nothing of the program and cannot throw: names, literals, displays, `TOTAL`
/// calls, comparisons, `+ - *` (written bare for proven operands only) and Python's own tests of them.
/// Wider than `quiet_text`: this code stays where it is, it only runs before the receiver's test.
fn still_text(code: &str) -> bool {
    if quiet_text(code) || code.starts_with("lambda ") {
        return true;
    }
    let bytes = code.as_bytes();
    let word = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
    let mut at = 0;
    let mut value = false;
    while at < bytes.len() {
        match bytes[at] {
            b' ' => at += 1,
            b'"' if !value => {
                at += 1;
                loop {
                    match bytes.get(at) {
                        None => return false,
                        Some(b'\\') => at += 2,
                        Some(b'"') => break,
                        Some(_) => at += 1,
                    }
                }
                at += 1;
                value = true;
            }
            b'[' | b'{' | b'(' if !value => at += 1,
            b']' | b'}' | b')' => {
                at += 1;
                value = true;
            }
            b',' | b':' if value => {
                at += 1;
                value = false;
            }
            b'=' | b'!' if value && bytes.get(at + 1) == Some(&b'=') => {
                at += 2;
                value = false;
            }
            b'<' | b'>' if value => {
                at += 1 + usize::from(bytes.get(at + 1) == Some(&b'='));
                value = false;
            }
            b'+' | b'-' | b'*' if value && bytes.get(at + 1) != Some(&b'*') => {
                at += 1;
                value = false;
            }
            b'-' if !value => at += 1,
            c if word(c) => {
                let start = at;
                while at < bytes.len()
                    && (word(bytes[at]) || c.is_ascii_digit() && bytes[at] == b'.')
                {
                    at += 1;
                }
                let name = &code[start..at];
                match name {
                    "and" | "or" | "is" | "if" | "else" if value => value = false,
                    "not" => value = false,
                    _ if value => return false,
                    "True" | "False" | "None" => value = true,
                    _ if TOTAL.contains(&name) && bytes.get(at) == Some(&b'(') => at += 1,
                    _ if c.is_ascii_digit() || is_name(name) => value = true,
                    _ => return false,
                }
            }
            _ => return false,
        }
    }
    value
}

/// The value of `e` is never `null` or `undefined`, whatever the program does.
pub(super) fn solid_shape(e: &Expression<'_>) -> bool {
    match strip(e) {
        Expression::NewExpression(_)
        | Expression::ArrayExpression(_)
        | Expression::ObjectExpression(_)
        | Expression::RegExpLiteral(_)
        | Expression::FunctionExpression(_)
        | Expression::ArrowFunctionExpression(_)
        | Expression::ClassExpression(_)
        | Expression::TemplateLiteral(_)
        | Expression::StringLiteral(_)
        | Expression::NumericLiteral(_)
        | Expression::BooleanLiteral(_)
        | Expression::BigIntLiteral(_)
        | Expression::BinaryExpression(_)
        | Expression::UpdateExpression(_) => true,
        Expression::UnaryExpression(u) => u.operator != UnaryOperator::Void,
        Expression::ConditionalExpression(c) => {
            solid_shape(&c.consequent) && solid_shape(&c.alternate)
        }
        Expression::LogicalExpression(l) => {
            solid_shape(&l.right) && (l.operator != LogicalOperator::And || solid_shape(&l.left))
        }
        Expression::AssignmentExpression(a) if a.operator == AssignmentOperator::Assign => {
            solid_shape(&a.right)
        }
        Expression::SequenceExpression(s) => s.expressions.last().is_some_and(solid_shape),
        _ => false,
    }
}

impl Lowerer<'_> {
    /// `e`, lowered to `py`, is proven neither `null` nor `undefined` here.
    fn solid(&self, e: &Expression<'_>, py: &Py) -> bool {
        let fact = py.fact();
        if !fact.top && fact.never_null() && fact.never_undef() {
            return true;
        }
        if solid_shape(e) || self.class_this(e) || self.substituted(e).is_some() {
            return true;
        }
        let Expression::Identifier(id) = strip(e) else {
            return false;
        };
        let name = id.name.as_str();
        let seen = match self.solid_receivers.get(&id.span.start) {
            Some(Proof::Bound) => true,
            Some(Proof::Seen { .. }) => self.fixed_name(name),
            None => false,
        };
        if seen {
            return true;
        }
        !self.is_scoped(name)
            && (self.sigs.contains_key(name)
                || self.classes.contains_key(name)
                || self.names_global(name) && name != "undefined"
                || self.is_namespace(name))
    }

    /// `<object>?.[<key>]`, the object lowered to `receiver`: a nullish object ends the chain before JS runs
    /// the key, so a key that can act or throw is evaluated behind the test, not as an argument.
    pub(super) fn opt_get(&mut self, object: &Expression<'_>, receiver: &Py, key: &str) -> Py {
        let v = &receiver.code;
        if still_text(key) || self.solid(object, receiver) {
            return Py::atom(format!("_js_opt_get({v}, {key})"));
        }
        let (first, v) = if is_name(v) {
            (v.clone(), v.clone())
        } else if self.no_walrus == 0 {
            let t = self.fresh_receiver();
            (format!("({t} := {v})"), t)
        } else {
            // Behind a lambda: what must stay in its own function is refused.
            if [":=", "await ", "yield"]
                .iter()
                .any(|own| key.contains(own))
            {
                return self.refuse(
                    object.span(),
                    "optional chaining other than one member read",
                );
            }
            let t = self.fresh_receiver();
            return Py::atom(format!(
                "_js_opt_then({v}, lambda {t}: _js_get({t}, {key}))"
            ));
        };
        Py::new(
            format!(
                "_JS_UNDEFINED if {first} is None or {v} is _JS_UNDEFINED else _js_get({v}, {key})"
            ),
            TERNARY,
        )
    }

    fn fresh_receiver(&mut self) -> String {
        self.receiver_tmp += 1;
        format!("_js_o{}", self.receiver_tmp)
    }

    /// The receiver of `<object>.<name>(...)`, lowered to `receiver`, as the call's helper is given it
    /// after JS's own test of it. `args` are the codes of the arguments.
    pub(super) fn receiver_first<'c>(
        &mut self,
        (object, name): (&Expression<'_>, &str),
        receiver: Py,
        args: impl IntoIterator<Item = &'c str>,
    ) -> Py {
        if args.into_iter().all(still_text) || self.solid(object, &receiver) {
            return receiver;
        }
        let (v, key) = (&receiver.code, py_str(name));
        let (code, prec) = if is_name(v) {
            (tested(v, &key), TERNARY)
        } else if self.no_walrus == 0 {
            // Bound and read again with no code of the program in between, so any scope may hold it: a
            // lambda's own, a comprehension's function, the module's.
            let t = self.fresh_receiver();
            let test =
                tested(&t, &key).replacen(&format!("if {t} "), &format!("if ({t} := {v}) "), 1);
            (test, TERNARY)
        } else {
            (format!("_js_recv({v}, {key})"), ATOM)
        };
        Py {
            code,
            prec,
            pure: false,
            ..receiver
        }
    }
}

/// A receiver that a site reads more than once before any argument runs: `first` is written where it is read
/// first (a `:=`, or the name itself), `name` after it, and `given` where a helper is handed it, with JS's own
/// test of it where the site needs one.
pub(super) struct Reread {
    pub first: String,
    pub name: String,
    pub given: String,
}

impl Lowerer<'_> {
    /// `code`, the receiver of a call of `key` as `receiver_first` left it, read more than once; `None` where no
    /// `:=` may stand and `code` is no name.
    pub(super) fn reread(&mut self, code: &str, key: &str) -> Option<Reread> {
        let name = |v: &str, first: String, given: String| Reread {
            first,
            name: v.to_string(),
            given,
        };
        if is_name(code) {
            return Some(name(code, code.to_string(), code.to_string()));
        }
        let head = code.split(' ').next().unwrap_or_default();
        if is_name(head) {
            let test = tested(head, key);
            if code == test {
                return Some(name(head, head.to_string(), test));
            }
            // `_js_o1 if (_js_o1 := <v>) is not None ...`
            let (before, after) = test.split_once(&format!("if {head} "))?;
            let bound = code
                .strip_prefix(&format!("{before}if ({head} := "))
                .and_then(|rest| rest.strip_suffix(&format!(") {after}")));
            if let Some(v) = bound {
                return Some(name(head, format!("{head} := {v}"), test));
            }
        }
        if self.no_walrus > 0 {
            return None;
        }
        self.receiver_tmp += 1;
        let t = format!("_js_o{}", self.receiver_tmp);
        Some(name(&t, format!("{t} := {code}"), t.clone()))
    }
}

/// The name `v`, tested as JS tests the receiver of `v.<key>(...)`.
fn tested(v: &str, key: &str) -> String {
    format!("{v} if {v} is not None and {v} is not _JS_UNDEFINED else _js_get({v}, {key})")
}

/// The call `code` whose first argument is a name `tested`: the test as a statement of its own at the
/// indent `p`, and the call of the bare name (a hot statement writes its own words for that).
pub(super) fn test_apart(code: &str, p: &str) -> Option<(Vec<String>, String)> {
    let (_, args) = split_call(code)?;
    let first = args.first()?;
    let v = &first[..first.find(' ')?];
    let key = first
        .rsplit_once(", ")
        .and_then(|(_, k)| k.strip_suffix(')'))?;
    (is_name(v) && *first == tested(v, key)).then(|| {
        let test = vec![
            format!("{p}if {v} is None or {v} is _JS_UNDEFINED:"),
            format!("{p}    _js_get({v}, {key})"),
        ];
        (test, code.replacen(first.as_str(), v, 1))
    })
}

#[cfg(test)]
mod tests {
    use super::{still_text, test_apart, tested};

    #[test]
    fn still_text_runs_nothing() {
        for code in [
            "a",
            "lambda x: f(x)",
            "len(xs) - 1",
            "a if _js_truthy(b) else None",
            "not _js_strict_eq(a, \"q) f(\")",
            "_js_typeof(a) == \"string\"",
            "a is None or b",
            "_js_regexp_fresh(_JS_REP_0)",
        ] {
            assert!(still_text(code), "{code}");
        }
        for code in [
            "f()",
            "a.b",
            "a[0]",
            "_js_len(a)",
            "_js_truthy(f())",
            "a if f() else b",
            "*a",
            "(a := 1)",
            "f\"{a}\"",
            "a / b",
            "a ** b",
            "_js_get(a, \"b\")",
            "_js_tdz_read(a, \"a\")",
        ] {
            assert!(!still_text(code), "{code}");
        }
    }

    #[test]
    fn a_tested_name_is_taken_apart() {
        let code = format!("_js_m_push({}, f(a, b))", tested("xs", "\"push\""));
        let (lines, bare) = test_apart(&code, "  ").unwrap();
        assert_eq!(bare, "_js_m_push(xs, f(a, b))");
        assert_eq!(lines.len(), 2);
        assert!(test_apart(&bare, "").is_none());
    }
}

//! J105-LMF2: what a fast form may move. A fast form writes an operand later, earlier or twice as
//! often as JS evaluates it (`docs/compiler/dictionary.md` 2.7, T). It may where that operand is
//! quiet (evaluating it runs no code and cannot throw), or where the binding it reads is fixed
//! (nothing the other operands run can change it). Neither: the site is written the general way.

use super::*;

/// Evaluating `py` runs no code and cannot throw: a pure expression, or names and literals and the
/// arrays and plain objects written of them (`quiet_text`).
pub(super) fn quiet(py: &Py) -> bool {
    py.pure || quiet_text(&py.code)
}

/// `code` holds only names, literals, displays of them (`[a, 1]`, `{"k": [b]}`), comparisons and
/// `+ - *` of two (written bare for proven operands only), and `len(<name>)` / `ord(<name>)` (a proven
/// array or string, a proven code point): no other call, no member read, index, operator or formatted
/// string. A name in its temporal dead zone is a call
/// (`_js_tdz_read`), so reading one of these names cannot throw.
pub(super) fn quiet_text(code: &str) -> bool {
    let bytes = code.as_bytes();
    let word = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
    let mut at = 0;
    // The last token was a value: `(` or `[` after one is a call or an index.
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
            // Written bare for proven operands only (`_js_add`, `_js_lt` are the others). `/`, `%` and
            // `**` can throw.
            b'<' | b'>' if value => {
                at += 1 + usize::from(bytes.get(at + 1) == Some(&b'='));
                value = false;
            }
            b'+' | b'-' | b'*' if value => {
                at += 1;
                value = false;
            }
            b'-' if !value && bytes.get(at + 1).is_some_and(u8::is_ascii_digit) => at += 1,
            c if word(c) && !value => {
                let start = at;
                while at < bytes.len()
                    && (word(bytes[at]) || c.is_ascii_digit() && bytes[at] == b'.')
                {
                    at += 1;
                }
                let name = &code[start..at];
                if !(c.is_ascii_digit()
                    || is_name(name)
                    || matches!(name, "True" | "False" | "None"))
                {
                    return false;
                }
                value = true;
                // `len(xs)`, `ord(ch)`: the call's parentheses are the name's.
                if matches!(name, "len" | "ord")
                    && let Some(rest) = code[at..].strip_prefix('(')
                {
                    let Some(end) = rest.find(')').filter(|end| is_name(&rest[..*end])) else {
                        return false;
                    };
                    at += end + 2;
                }
            }
            _ => return false,
        }
    }
    !code.is_empty()
}

impl Lowerer<'_> {
    /// `e`, lowered to `py`, reads the same whatever else the site runs: a literal, or a binding
    /// nothing assigns after its declaration (`narrowable_key`), read past its dead zone. The array
    /// a fixed name holds may still change: only the binding is fixed.
    pub(super) fn fixed(&self, e: &Expression<'_>, py: &Py) -> bool {
        py.pure
            && match strip(e) {
                Expression::StringLiteral(_)
                | Expression::NumericLiteral(_)
                | Expression::BooleanLiteral(_)
                | Expression::NullLiteral(_) => true,
                Expression::Identifier(id) => self.fixed_name(id.name.as_str()),
                _ => false,
            }
    }

    /// J105-LMF2b: `e` is a name read before its `let` / `const` / class declaration, directly (no
    /// function made in between, which may run later): its dead zone, Node's ReferenceError.
    fn dead(&self, e: &Expression<'_>) -> Option<String> {
        let Expression::Identifier(id) = strip(e) else {
            return None;
        };
        let (name, pos) = (id.name.as_str(), id.span.start);
        let at = self.scope_of(name, pos)?;
        let vars = self.scope_vars.get(at)?;
        if vars.iter().any(|v| v == name) {
            return None;
        }
        let site = DeclSite::resolve(self.scope_all_sites.get(at)?.get(name)?, pos)?;
        let made_between = self.def_frames.iter().any(|f| at < f.scope)
            || self
                .lambda_caps
                .iter()
                .zip(&self.lambda_start)
                .any(|((opened, _), start)| start.is_some() && at < *opened);
        (pos < site.at && !made_between).then(|| name.to_string())
    }

    /// The items `args` of a `push`, lowered to `items`: one read in its dead zone throws before the
    /// array is tested, so it is written as the throw (which is not quiet).
    pub(super) fn throw_dead(&self, args: &[Argument<'_>], items: &mut [Py]) {
        for (arg, item) in args.iter().zip(items) {
            if let Some(name) = arg.as_expression().and_then(|e| self.dead(e)) {
                *item = Py::atom(format!("_js_tdz({})", py_str(&name)));
            }
        }
    }

    /// Nothing assigns the binding `name` after its declaration.
    pub(super) fn fixed_name(&self, name: &str) -> bool {
        self.var_key(name)
            .is_some_and(|key| self.narrowable_key(&key))
    }

    /// The receiver `x` of the statement `x.push(...)`, a name nothing assigns: the item may be
    /// evaluated, and bound, before the statement reads `x` again.
    pub(super) fn push_to_fixed(&self, e: &Expression<'_>) -> bool {
        let Expression::CallExpression(c) = strip(e) else {
            return false;
        };
        let Expression::StaticMemberExpression(m) = strip(&c.callee) else {
            return false;
        };
        matches!(strip(&m.object), Expression::Identifier(id) if self.fixed_name(id.name.as_str()))
    }

    /// A new name for a value a statement binds before it writes its fast form.
    pub(super) fn bound_item(&mut self) -> String {
        self.item_tmp += 1;
        format!("_js_v{}", self.item_tmp)
    }
}

#[cfg(test)]
mod tests {
    use super::quiet_text;

    #[test]
    fn quiet_text_is_names_literals_and_displays() {
        for code in [
            "a",
            "None",
            "-1",
            "1.5",
            "\"q); z\\\"\"",
            "[a, 1]",
            "{\"k\": [b], \"j\": None}",
            "[]",
            "(a)",
            "(a, b == 1,)",
            "(a <= b, a + 1, a * b - 2,)",
            "[len(xs), ord(ch)]",
        ] {
            assert!(quiet_text(code), "{code}");
        }
        for code in [
            "",
            "f()",
            "a.b",
            "a[0]",
            "[f()]",
            "{\"a\": x.y}",
            "f\"{a}\"",
            "not a",
            "lambda x: x",
            "a if b else c",
            "[*a]",
            "{**a}",
            "(a)(b)",
            "\"a\" \"b\"",
            "x := 1",
            "len(f(a))",
            "len(a).b",
            "a = 1",
            "a ** b",
            "a / b",
            "a % b",
            "a < f(b)",
        ] {
            assert!(!quiet_text(code), "{code}");
        }
    }
}

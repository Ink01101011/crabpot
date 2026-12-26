//! J105-PT98: `P.test(s)`, `P.exec(s)` and `s.match(P)`, `P` a module `const` bound to a regex literal and `s` a name
//! proven a `str`: the compiled `re` pattern asked where it stands (docs/compiler/subset.md, *Dynamic RegExp*).
//!
//! The call is lowered as any other first, and only the core rows' own words are rewritten: a program that gives some
//! object a `test` or an `exec` of its own, or a dictionary that says another word, never gets here. `P` itself is
//! read, so a read before its declaration throws as it did. Nothing a program does to `P` changes the answer: the
//! runtime refuses a write of `exec` or `flags`, and a pattern without `g` and `y` neither obeys nor moves
//! `lastIndex`. `program.quick` is `None` where the runtime's own engine runs the pattern.

use super::*;

impl<'s> Lowerer<'s> {
    /// `const name = init` at module level.
    pub(super) fn note_regex_const(&mut self, name: &str, init: Option<&Expression<'_>>) {
        if let Some(Expression::RegExpLiteral(r)) = init.map(strip) {
            self.regex_consts
                .insert(name.to_string(), super::decimals::RegexConst::of(r));
        }
    }

    /// `e`, lowered as `py`, names a module `const` bound to a regex literal (`still`: one without `g` and `y`).
    fn regex_const(&self, e: &Expression<'_>, py: &str, still: bool) -> bool {
        let Expression::Identifier(id) = strip(e) else {
            return false;
        };
        let moves = RegExpFlags::G | RegExpFlags::Y;
        self.regex_const_of(e)
            .is_some_and(|known| !still || !known.flags.intersects(moves))
            && self
                .globals
                .get(id.name.as_str())
                .is_some_and(|global| global == py)
    }

    /// The operands of `value`, the call `<helper>(a, b)` with `s` (its `at`th operand) a name read since `since` and
    /// proven a `str`.
    fn regex_operands(
        &self,
        value: &Py,
        helper: &str,
        at: usize,
        since: u64,
    ) -> Option<[String; 2]> {
        let inner = value
            .code
            .strip_prefix(helper)?
            .strip_prefix('(')?
            .strip_suffix(')')?;
        let (a, b) = inner.split_once(", ")?;
        let both = [a.to_string(), b.to_string()];
        (both.iter().all(|o| is_name(o)) && self.proven(&both[at], since).str_).then_some(both)
    }

    /// `c`, lowered as `value`: `P.test(s)` as `P`'s own search, over the code units of `s`; `s.match(P)` without the
    /// dispatch on `s` (under `g` it writes `P.lastIndex`, so the runtime's function makes it).
    pub(super) fn regex_direct(&mut self, c: &CallExpression<'_>, value: Py, since: u64) -> Py {
        let Expression::StaticMemberExpression(m) = strip(&c.callee) else {
            return value;
        };
        if value.top || c.optional || m.optional || c.arguments.len() != 1 {
            return value;
        }
        match m.property.name.as_str() {
            "test" => {
                let Some([p, s]) = self
                    .regex_operands(&value, "_js_m_test", 1, since)
                    .filter(|[p, _]| self.regex_const(&m.object, p, true))
                else {
                    return value;
                };
                self.direct_tests.insert(c.span);
                Py {
                    code: format!(
                        "({p}.program.quick.search({s} if {s}.isascii() else _js_code_units({s})) is not None if {p}.program.quick else {})",
                        value.code
                    ),
                    prec: ATOM,
                    ..value
                }
            }
            "match" => match self.regex_operands(&value, "_js_m_match", 0, since) {
                Some([s, p])
                    if c.arguments[0]
                        .as_expression()
                        .is_some_and(|e| self.regex_const(e, &p, false)) =>
                {
                    let answer = Py {
                        code: format!("_js_regexp_matches({p}, {s})"),
                        ..value
                    };
                    // J105-PT103: under `g`, `null` or a new array of the matched texts.
                    let texts = Fact {
                        nn: Some(Box::new(Fact {
                            own: true,
                            elem: Some(Box::new(Fact::str_())),
                            ..Fact::list()
                        })),
                        no_undef: true,
                        ..Fact::default()
                    };
                    let known = c.arguments[0]
                        .as_expression()
                        .and_then(|e| self.regex_const_of(e));
                    if known.is_some_and(|known| known.flags.contains(RegExpFlags::G)) {
                        answer.with_fact(Some(&texts))
                    } else {
                        answer
                    }
                }
                _ => value,
            },
            _ => value,
        }
    }

    /// `const name = P.exec(s)`, lowered as `value`, every read of `name` a literal index, a test of null, `!name` or the test of an `if` or a loop
    /// (`Assume::escaped_locals`): nothing sees more of the match array than its elements, so a plain list of
    /// them does. A subject that is not ASCII keeps the general call (a capture may hold half a character).
    pub(super) fn exec_groups(
        &mut self,
        name: &str,
        init: &Expression<'_>,
        value: Py,
        since: u64,
    ) -> Py {
        let Expression::CallExpression(c) = strip(init) else {
            return value;
        };
        let Expression::StaticMemberExpression(m) = strip(&c.callee) else {
            return value;
        };
        if value.top || !value.is_match || self.scopes.is_empty() || !self.walrus_ok() {
            return value;
        }
        let held = self
            .var_key(name)
            .is_some_and(|key| !self.assume.escaped_locals.contains(&key));
        let Some([p, s]) = self
            .regex_operands(&value, "_js_m_exec", 1, since)
            .filter(|[p, _]| held && self.regex_const(&m.object, p, true))
        else {
            return value;
        };
        if let (Expression::Identifier(id), Some(b)) =
            (strip(&m.object), self.binding_at(name, init.span().start))
        {
            self.exec_consts.insert(b, id.name.to_string());
        }
        self.hot_tmp += 1;
        let t = format!("_js_h{}", self.hot_tmp);
        Py {
            code: format!(
                "([{t}[0], *{t}.groups(_JS_UNDEFINED)] if ({t} := {p}.program.quick.search({s})) else None) if {p}.program.quick and {s}.isascii() else {}",
                value.code
            ),
            prec: TERNARY,
            ..value
        }
    }
}

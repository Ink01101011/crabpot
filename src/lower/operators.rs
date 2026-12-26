//! operators and the number model's arithmetic (split out of `src/lower.rs` by J105-LS; no logic changed).

use super::held::target_in_register;
use super::*;
use crate::dictionary::{self, ArgSite, Dictionary, Meaning, Status};

impl<'s> Lowerer<'s> {
    /// J87-3: `a ** b` of two non-negative integer literals whose power is an integer a double
    /// holds exactly (at most 2^53), folded to that integer: the one exponentiation whose JS
    /// value is beyond doubt. Every other `**` is refused (V8's `**` and CPython's `pow` part in
    /// the last bit for some operands, and a negative base or a fraction has JS-only rules).
    fn exponent(&mut self, b: &BinaryExpression<'_>) -> Py {
        let literal = |e: &Expression<'_>| match strip(e) {
            Expression::NumericLiteral(n)
                if n.value >= 0.0 && n.value.fract() == 0.0 && n.value <= 1e15 =>
            {
                Some(n.value as u128)
            }
            _ => None,
        };
        let folded = if let (Some(base), Some(power)) = (literal(&b.left), literal(&b.right))
            && let Ok(power) = u32::try_from(power)
            && let Some(value) = base.checked_pow(power)
            && value <= 1u128 << 53
        {
            Some(Py {
                is_num: true,
                is_double: true,
                pure: true,
                ..Py::atom(value.to_string())
            })
        } else {
            None
        };
        // J105-BI1: an operand proven a BigInt: `_js_pow`'s BigInt branch, exact for two BigInts
        // (`Exponent must be positive`, `Maximum BigInt size exceeded`), JS's mixing TypeError
        // for a BigInt and anything else, so the answer, if any, is a fresh `_JsBigInt`.
        let left = self.expr(&b.left);
        let right = self.expr(&b.right);
        // J105-BIX (owner ruling 2026-12-22, lifts J87-3): every `**` is the row `op:**`; the core
        // row (`op.pow`) is `_js_pow`, what `**=` writes (`compound`): V8's `math::pow` bit for bit
        // (`x ** 2` is `x * x`, `x ** 0.5` is `sqrt(x + 0)`, else the host's `pow`, as Node's
        // `std::pow`), proven on 1.8M pairs by bits (docs/compiler/bigint.md); two BigInts exactly,
        // JS's mixing TypeError. Two integer literals with an exact answer still fold (J87-3).
        let operands = [(&left, Some(&b.left)), (&right, Some(&b.right))];
        match self.pick_op("**", &operands, b.span) {
            rows::OpPick::None => self.refuse_operator(b),
            pick => self.write_power(pick, folded, left, right, b.span),
        }
    }

    /// The site of `**`, or (J105-LMX2) of `**=`, as the row picked says it (`folded`: the answer for two literals).
    fn write_power(
        &mut self,
        pick: rows::OpPick,
        folded: Option<Py>,
        left: Py,
        right: Py,
        span: Span,
    ) -> Py {
        let row = match pick {
            rows::OpPick::None => return self.refuse(span, "operator **"),
            rows::OpPick::Base(row) if row.helper() == "_js_pow" => row,
            rows::OpPick::Base(row) | rows::OpPick::Row(row) => {
                return self.write_op(row, vec![left, right], span);
            }
        };
        if let Some(value) = folded {
            return value;
        }
        // One BigInt proven, or two operands still optimistic (two proven are the row `op.pow.bigint`).
        if let Some(big) = big_bitwise("_js_pow", &left, &right) {
            return big;
        }
        power_by(row, &left, &right).expect("the core's helper")
    }

    /// J105-LM5e: the value `target op= right` writes, `current` the target's value, read before `right` is evaluated:
    /// the row the site of `target op right` chooses, in that site's spelling, with the facts it gives there.
    pub(super) fn compound(
        &mut self,
        op: BinaryOperator,
        current: Py,
        right: Py,
        a: &AssignmentExpression<'_>,
    ) -> Py {
        use BinaryOperator as Op;
        let current = target_in_register(current, a);
        let mut sites = [
            rows::value_site(&current, None),
            rows::value_site(&right, Some(&a.right)),
        ];
        let arithmetic = matches!(
            op,
            Op::Addition | Op::Subtraction | Op::Multiplication | Op::Division | Op::Remainder
        );
        if arithmetic {
            sites = arith_sites(op, &current, &right, sites);
        }
        let row = match self.pick_op_site(op.as_str(), sites.into(), None, a.span) {
            rows::OpPick::None => {
                return self.refuse(a.span, format!("operator {}", op.as_str()));
            }
            pick if op == Op::Exponential => {
                return self.write_power(pick, None, current, right, a.span);
            }
            pick if !arithmetic => {
                return self.write_bits(op, pick, None, current, right, a.span);
            }
            rows::OpPick::Base(row) | rows::OpPick::Row(row) => row,
        };
        match arith_by(dictionary::active(), row, &current, &right) {
            Some(value) => {
                self.warn_of(row, a.span);
                value
            }
            None => self.write_op(row, vec![current, right], a.span),
        }
    }

    pub(super) fn binary(&mut self, b: &BinaryExpression<'_>) -> Py {
        use BinaryOperator as Op;
        self.note_compared_builtins(b); // J105-G1C (row 1, `reflect_values.rs`)
        // J103-CX: a Promise-callable name or member compared with `null` / `undefined`.
        if b.operator.is_equality() {
            if self.is_nullish_literal(&b.right) {
                self.allow_async_read(&b.left);
            } else if self.is_nullish_literal(&b.left) {
                self.allow_async_read(&b.right);
            }
        }
        match b.operator {
            Op::StrictEquality | Op::StrictInequality => {
                let negate = b.operator == Op::StrictInequality;
                self.strict_eq(&b.left, &b.right, negate, b.span)
            }
            Op::Equality | Op::Inequality => {
                let negate = b.operator == Op::Inequality;
                let op = if negate { "!=" } else { "==" };
                // J105-OP1: `x == null` (`undefined`): the operand is only peeked (J87). J105-LM5b (M22):
                // where no more specific row holds of the operands as written, `op:==`'s row of `null`.
                let nullish = if self.is_nullish_literal(&b.right) {
                    Some((&b.left, &b.right, true))
                } else if self.is_nullish_literal(&b.left) {
                    Some((&b.right, &b.left, false))
                } else {
                    None
                };
                if let Some((other, literal, left_first)) = nullish {
                    let value = self.peek(other);
                    let lit = Py::atom("None");
                    let operands = if left_first {
                        [(&value, Some(other)), (&lit, Some(literal))]
                    } else {
                        [(&lit, Some(literal)), (&value, Some(other))]
                    };
                    match self.pick_op(op, &operands, b.span) {
                        rows::OpPick::None | rows::OpPick::Base(_) => {}
                        rows::OpPick::Row(row)
                            if matches!(&*row.id, "op.loose-eq.null" | "op.loose-ne.null") => {}
                        rows::OpPick::Row(row) => {
                            let lit = self.expr(literal);
                            let both = if left_first {
                                vec![value, lit]
                            } else {
                                vec![lit, value]
                            };
                            return self.write_op(row, both, b.span);
                        }
                    }
                    // `x != null` is `not` of the `op:==` row, unless a row of `op:!=` says something else.
                    let own = match negate.then(|| self.pick_nullish("!=", &value, other, b.span)) {
                        Some(rows::OpPick::Row(row))
                            if !rows::negation_of(row, "_js_is_nullish") =>
                        {
                            Some(row)
                        }
                        _ => None,
                    };
                    let negate = negate && own.is_none();
                    let pick = match own {
                        Some(row) => rows::OpPick::Row(row),
                        None => self.pick_nullish("==", &value, other, b.span),
                    };
                    return match pick {
                        rows::OpPick::None => {
                            self.refuse(b.span, "loose equality other than == null")
                        }
                        rows::OpPick::Base(row) | rows::OpPick::Row(row) => {
                            // `_js_is_nullish` is the test itself; any other helper compares two values.
                            let mut both = vec![settled(value)];
                            if row.helper() != "_js_is_nullish" {
                                both.push(lit);
                            }
                            let test = self.write_op(row, both, b.span);
                            if negate {
                                Py::boolean(format!("not {}", test.at(NOT)), NOT)
                            } else {
                                test
                            }
                        }
                    };
                }
                // J105-OP1: any other `==` / `!=` is the dictionary's `op:==` / `op:!=` row: two
                // proven operands of one primitive type compare natively (`emit = "binop"`), the
                // rest through IsLooselyEqual (`_js_loose_eq`, `_js_loose_ne`).
                let left = self.expr(&b.left);
                let right = self.expr(&b.right);
                let operands = [(&left, Some(&b.left)), (&right, Some(&b.right))];
                match self.pick_op(op, &operands, b.span) {
                    rows::OpPick::None => self.refuse(b.span, "loose equality other than == null"),
                    rows::OpPick::Base(row) | rows::OpPick::Row(row) => {
                        self.write_op(row, vec![left, right], b.span)
                    }
                }
            }
            // J105-LM10 (M24): two proven numbers compare as Python does (`js_num` of each, the row's
            // operator); anything else is JS's Abstract Relational Comparison, in the runtime: two strings by
            // UTF-16 code unit (Python's `<` is by code point), the rest through ToPrimitive and ToNumber.
            Op::LessThan | Op::LessEqualThan | Op::GreaterThan | Op::GreaterEqualThan => {
                let (left, right) = (self.expr(&b.left), self.expr(&b.right));
                let mut sites = rows::operand_sites(&left, &right, b);
                if left.is_num && right.is_num {
                    sites = sites.map(|site| rows::read_as(site, rows::NUMBER));
                }
                match self.pick_op_site(b.operator.as_str(), sites.into(), None, b.span) {
                    rows::OpPick::None => self.refuse_operator(b),
                    rows::OpPick::Base(row) | rows::OpPick::Row(row) => {
                        let (l, r) = (settled(left.clone()), settled(right.clone()));
                        let value = self.write_op(row, vec![l, r], b.span);
                        if row.is_cores_own() {
                            self.usual_order(b.operator.as_str(), &left, &right, value)
                        } else {
                            value
                        }
                    }
                }
            }
            Op::Subtraction | Op::Addition | Op::Multiplication | Op::Division | Op::Remainder => {
                let left = self.expr(&b.left);
                let right = self.expr(&b.right);
                let sites = rows::operand_sites(&left, &right, b);
                let sites = arith_sites(b.operator, &left, &right, sites);
                match self.pick_op_site(b.operator.as_str(), sites.into(), None, b.span) {
                    rows::OpPick::None => self.refuse_operator(b),
                    rows::OpPick::Base(row) | rows::OpPick::Row(row) => {
                        // The number model writes the words it knows; any other row is written as it says.
                        match arith_by(dictionary::active(), row, &left, &right) {
                            Some(value) => {
                                self.warn_of(row, b.span);
                                self.usual_sum(&left, &right, value)
                            }
                            None => self.write_op(row, vec![left, right], b.span),
                        }
                    }
                }
            }

            Op::Exponential => self.exponent(b),
            Op::ShiftLeft
            | Op::ShiftRight
            | Op::BitwiseAnd
            | Op::BitwiseOR
            | Op::BitwiseXOR
            | Op::ShiftRightZeroFill => self.bitwise(b),
            // J86: `key in obj`, own keys plus what Object.prototype supplies.
            Op::In => {
                let key = self.expr(&b.left);
                let object = self.expr(&b.right);
                Py::boolean(format!("_js_in({}, {})", key.code, object.code), ATOM)
            }
            Op::Instanceof => self.instance_of(b),
        }
    }

    /// A bitwise operator with a proven (or optimistic) BigInt operand as `row` says it: the answer of a `_js_big_*`
    /// helper is a BigInt, `>>>`'s (which only throws) too.
    fn write_big(&mut self, row: &'static Meaning, left: Py, right: Py, span: Span) -> Py {
        if row.status == Status::Verified
            && row.helper().starts_with("_js_big_")
            && let Some(big) = big_bitwise(row.helper(), &left, &right)
        {
            self.warn_of(row, span);
            return big;
        }
        self.write_op(row, vec![left, right], span)
    }

    /// `& | ^ << >> >>>`. J105-LM10 (M24): the operator's row; the lowering folds two small literals and gives the
    /// general row's answer its facts: a number (J88-2, J89-4a), an int in Int32 range of `&`, `|` and `^`, an
    /// index of `>>>` (J103-U6, B4).
    fn bitwise(&mut self, b: &BinaryExpression<'_>) -> Py {
        let left = self.expr(&b.left);
        let right = self.expr(&b.right);
        let sites = rows::operand_sites(&left, &right, b);
        match self.pick_op_site(b.operator.as_str(), sites.into(), None, b.span) {
            rows::OpPick::None => self.refuse_operator(b),
            pick => self.write_bits(b.operator, pick, fold_bits(b), left, right, b.span),
        }
    }

    /// The site of the bitwise operator `op` as the row picked says it (`folded`: the answer for two literals).
    fn write_bits(
        &mut self,
        op: BinaryOperator,
        pick: rows::OpPick,
        folded: Option<Py>,
        left: Py,
        right: Py,
        span: Span,
    ) -> Py {
        use BinaryOperator as Op;
        let row = match pick {
            rows::OpPick::None => {
                return self.refuse(span, format!("operator {}", op.as_str()));
            }
            rows::OpPick::Row(row) => return self.write_big(row, left, right, span),
            rows::OpPick::Base(row) => row,
        };
        let whole = matches!(row.helper(), "_js_band" | "_js_bor" | "_js_bxor");
        if !whole && !matches!(row.helper(), "_js_shl" | "_js_sar" | "_js_ushr") {
            return self.write_op(row, vec![left, right], span);
        }
        // J103-U6 (B4): one operand proven a BigInt: the BigInt operator, or its TypeError, so the row of two BigInts
        // writes it. An optimistic operand is taken for one, but not by a shift (it keeps its J88-2 lowering).
        let optimistic = left.top || right.top;
        let big = if optimistic {
            !matches!(op, Op::ShiftLeft | Op::ShiftRight)
        } else {
            left.is_bigint || right.is_bigint
        };
        if big && let Some(row) = rows::bigint_row(op.as_str()) {
            return self.write_big(row, left, right, span);
        }
        if let Some(folded) = folded {
            return folded;
        }
        let code = format!("{}({}, {})", row.helper(), left.code, right.code);
        // J105-LM8 (J105-LMR4 B1): the row says `any`: two BigInts answer one. Not `>>>`, which has none.
        if !(optimistic || no_bigint(&left) || no_bigint(&right) || row.helper() == "_js_ushr") {
            return big_or_num(code);
        }
        let value = Py {
            is_int: whole,
            ..returned(Ret::Num, code)
        };
        // J105-LMX2: as `power_by`'s: what a shift of an optimistic operand answers is not told yet.
        if optimistic && !whole && !row.index {
            return value.with_fact(None);
        }
        if row.index { len_idx(value) } else { value }
    }

    /// No row of the operator holds: the site is refused.
    fn refuse_operator(&mut self, b: &BinaryExpression<'_>) -> Py {
        self.refuse(b.span, format!("operator {}", b.operator.as_str()))
    }

    /// `x instanceof C`. J105-LM5 (M21): a builtin constructor's meaning is its `op:instanceof` row
    /// (`when.right`), a value of the program's the unguarded one; a compiled class and package
    /// mode's Promise are the class and async models' own tests.
    fn instance_of(&mut self, b: &BinaryExpression<'_>) -> Py {
        let value = self.expr(&b.left);
        // J86: a compiled class. J90-P7: through `_js_instanceof`, which mypyc compiles as the builtin.
        if let Some(class) = self.compiled_class(&b.right) {
            if let Expression::Identifier(id) = strip(&b.right) {
                self.note_early_read(id.name.as_str(), id.span.start);
            }
            return Py::boolean(format!("_js_instanceof({}, {class})", value.code), ATOM);
        }
        let Expression::Identifier(id) = strip(&b.right) else {
            return self.instance_of_value(b, value);
        };
        let name = id.name.as_str();
        let Some(builtin) = self.instanceof_builtin(id) else {
            return self.instance_of_value(b, value);
        };
        // J105-AS1: `x instanceof Promise` in package mode: exactly a `_JsPromise`.
        if self.ctx.promise_model && name == "Promise" {
            self.pm_used = true;
            return Py::boolean(format!("_js_p_is({})", value.code), ATOM);
        }
        // The right operand is not lowered: nothing is proven of it but its name.
        let unread = Py::atom(String::new());
        let operands = [(&value, Some(&b.left)), (&unread, None)];
        match self.pick_op_named("instanceof", &operands, Some(&builtin), b.span) {
            // J105-LM5c: the row says how its helper takes the right operand (`bind`).
            rows::OpPick::Row(row) => {
                let right = row.bind.iter().map(|word| Py::atom(word.clone()));
                let value = self.alias_after(id, value);
                let operands = std::iter::once(settled(value)).chain(right).collect();
                self.write_op(row, operands, b.span)
            }
            // A host global no row names (`Uint16Array`, ...) keeps its owner's refusal.
            rows::OpPick::None | rows::OpPick::Base(_) => {
                self.refuse(b.span, "instanceof anything but a compiled or Error class")
            }
        }
    }

    /// J105-PM1 (object model 6.3): the right operand is a value of the program (a function
    /// constructor, a parameter, a member): InstanceofOperator at run time, the unguarded row.
    fn instance_of_value(&mut self, b: &BinaryExpression<'_>, value: Py) -> Py {
        let ctor = self.expr(&b.right);
        let operands = [(&value, Some(&b.left)), (&ctor, Some(&b.right))];
        match self.pick_op("instanceof", &operands, b.span) {
            rows::OpPick::None => {
                self.refuse(b.span, "instanceof anything but a compiled or Error class")
            }
            rows::OpPick::Base(row) | rows::OpPick::Row(row) => {
                self.write_op(row, vec![settled(value), settled(ctor)], b.span)
            }
        }
    }

    /// `-x`. J105-LM5 (M23): the row of `op:unary-` names the helper; a proven BigInt's row answers one
    /// (J103-UX2 e6: so a bitwise operator with it takes the BigInt helper, `big_bitwise`).
    fn negation(&mut self, u: &UnaryExpression<'_>) -> Py {
        let value = self.expr(&u.argument);
        match self.pick_op("unary-", &[(&value, Some(&u.argument))], u.span) {
            rows::OpPick::None => self.refuse(u.span, "operator -"),
            // Negating a proven BigInt has no effect of its own.
            rows::OpPick::Row(row) => Py {
                pure: value.pure && value.is_bigint && !value.top,
                ..self.write_op(row, vec![value], u.span)
            },
            // Any other operand: a double's negation, a number where the operand is proven one.
            rows::OpPick::Base(row) => {
                let negated = Py {
                    is_num: value.is_num,
                    is_double: true,
                    pure: value.pure,
                    canon: true,
                    ..Py::atom(format!("{}({})", row.helper(), value.code))
                };
                if value.top {
                    negated.with_fact(None)
                } else {
                    negated
                }
            }
        }
    }

    /// `delete object[key]`, `key` as Python text. J105-LM5 (M23): the helper is the row `op:delete`'s,
    /// in sloppy code its sloppy twin (`write_helper`). The operand is a reference: nothing is proven of it.
    fn delete_member(&mut self, object: Py, key: String, span: Span) -> Py {
        let reference = Py::atom(String::new());
        match self.pick_op("delete", &[(&reference, None)], span) {
            rows::OpPick::None => self.refuse(span, "operator delete"),
            rows::OpPick::Row(row) => self.write_op(row, vec![object, Py::atom(key)], span),
            rows::OpPick::Base(row) => {
                let helper = self.write_helper(row.helper(), span.start);
                Py::boolean(format!("{helper}({}, {key})", object.code), ATOM)
            }
        }
    }

    fn strict_eq(
        &mut self,
        left: &Expression<'_>,
        right: &Expression<'_>,
        negate: bool,
        span: Span,
    ) -> Py {
        // J90-P: `typeof x === 'string'` (or 'number', 'boolean', 'undefined', either side, or
        // `!==`): the one type test `_js_typeof` answers that name for, without the name.
        for (side, other) in [(left, right), (right, left)] {
            if let (Expression::UnaryExpression(u), Expression::StringLiteral(name)) =
                (strip_parens(side), strip_parens(other))
                && u.operator == UnaryOperator::Typeof
                // J105-MO1: `typeof module` in an ES module is the string `"undefined"` (no read).
                && !matches!(strip(&u.argument), Expression::Identifier(id)
                    if self.free_cjs_global(id.name.as_str(), id.span.start)
                        || self.undeclared_global(id.name.as_str(), id.span.start))
            {
                let test = match name.value.as_str() {
                    Some("string") => Some("isinstance({}, str)"),
                    Some("boolean") => Some("isinstance({}, bool)"),
                    Some("number") => Some("_js_is_number({})"),
                    Some("undefined") => Some("{} is _JS_UNDEFINED"),
                    _ => None,
                };
                if let Some(test) = test {
                    let value = self.expr(&u.argument);
                    // J105-LM5: the test stands for the core row `op.typeof`; another row (a host's) is
                    // written as itself and compared. J105-LM5b: so it is where the comparison of the two
                    // strings is not the core's own row.
                    let typeof_row = self.pick_op("typeof", &[(&value, Some(&u.argument))], u.span);
                    let text = Py {
                        is_str: true,
                        ..Py::atom(String::new())
                    };
                    let pair = [(&text, None), (&text, Some(other))];
                    let (compared, _) = self.pick_strict(&pair, negate, span);
                    let native = matches!(&compared, rows::OpPick::Row(row)
                        if row.is_cores_own() && matches!(row.helper(), "==" | "!="));
                    match typeof_row {
                        rows::OpPick::Row(row) | rows::OpPick::Base(row)
                            if !native || row.guarded || !row.is_cores_own() =>
                        {
                            let l = self.write_op(row, vec![settled(value)], u.span);
                            let r = self.expr(other);
                            return self.strict_eq_parts(l, Some(side), r, other, negate, span);
                        }
                        _ => {}
                    }
                    let operand = if test.starts_with('{') {
                        value.at(CMP + 1)
                    } else {
                        value.code.clone()
                    };
                    if test == "{} is _JS_UNDEFINED" {
                        let sentinel = Py::atom("_JS_UNDEFINED");
                        let py = if negate { "is not" } else { "is" };
                        let py = rows::identity(py, &value, &sentinel);
                        return Py::boolean(format!("{operand} {py} _JS_UNDEFINED"), CMP);
                    }
                    let code = test.replace("{}", &operand);
                    return if negate {
                        Py::boolean(format!("not {code}"), NOT)
                    } else if test.starts_with('{') {
                        Py::boolean(code, CMP)
                    } else {
                        Py::boolean(code, ATOM)
                    };
                }
            }
        }
        // J87: comparing a local with null or undefined does not let its value escape.
        let l = if self.is_nullish_literal(right) {
            self.peek(left)
        } else {
            self.eq_operand(left)
        };
        let r = if self.is_nullish_literal(left) {
            self.peek(right)
        } else {
            self.eq_operand(right)
        };
        self.strict_eq_parts(l, Some(left), r, right, negate, span)
    }

    /// J105-FM4: an operand of `===` / `!==`; a `<Builtin>.prototype` there is its stand-in.
    fn eq_operand(&mut self, e: &Expression<'_>) -> Py {
        let proto = matches!(strip(e), Expression::StaticMemberExpression(m)
            if m.property.name == "prototype" && !m.optional);
        let saved = std::mem::replace(&mut self.proto_operand, proto);
        let py = self.expr(e);
        self.proto_operand = saved;
        py
    }

    /// `subject === <test>` with the subject already lowered (a `switch` discriminant, J86).
    pub(super) fn strict_eq_py(
        &mut self,
        l: Py,
        r: Py,
        right: &Expression<'_>,
        negate: bool,
    ) -> Py {
        self.strict_eq_parts(l, None, r, right, negate, right.span())
    }

    /// The row of `===` / `!==` for two lowered operands (J105-LM5b, M22), and whether its answer is to be
    /// negated: `a !== b` is `!(a === b)`, so where only `op:!==`'s own `not` row holds the `op:===` one answers.
    fn pick_strict(
        &mut self,
        operands: &[(&Py, Option<&Expression<'_>>)],
        negate: bool,
        span: Span,
    ) -> (rows::OpPick, bool) {
        if negate {
            match self.pick_strict_op("!==", operands, span) {
                rows::OpPick::None => {}
                rows::OpPick::Base(row) if rows::negation_of(row, "_js_strict_eq") => {}
                row => return (row, false),
            }
        }
        (self.pick_strict_op("===", operands, span), negate)
    }

    fn strict_eq_parts(
        &mut self,
        mut l: Py,
        left: Option<&Expression<'_>>,
        mut r: Py,
        right: &Expression<'_>,
        negate: bool,
        span: Span,
    ) -> Py {
        // `x === null` / `x === undefined`: identity against the one sentinel. The row reads the literal
        // on the right, whichever side it is written on (reading it has no effect).
        let literal = |e: &Expression<'_>| match strip(e) {
            Expression::NullLiteral(_) => Some(Py {
                is_null: true,
                ..Py::atom("None")
            }),
            Expression::Identifier(id) if self.is_undefined(id) => Some(Py {
                is_undef: true,
                ..Py::atom("_JS_UNDEFINED")
            }),
            _ => None,
        };
        if let Some(sentinel) = literal(right) {
            return self.write_strict([(l, left), (sentinel, Some(right))], negate, span);
        }
        // `null === "a"`, two literals: the string's row holds as written, and answers.
        if let Some(e) = left
            && !matches!(strip(right), Expression::StringLiteral(_))
            && let Some(sentinel) = literal(e)
        {
            return self.write_strict([(r, Some(right)), (sentinel, Some(e))], negate, span);
        }
        // An operand only proven `undefined` is no literal: it keeps the general row (its text is as it
        // was before the rows).
        l.is_undef = false;
        r.is_undef = false;
        self.write_strict([(l, left), (r, Some(right))], negate, span)
    }

    fn write_strict(
        &mut self,
        operands: [(Py, Option<&Expression<'_>>); 2],
        negate: bool,
        span: Span,
    ) -> Py {
        let [(l, left), (r, right)] = operands;
        let (row, negate) = self.pick_strict(&[(&l, left), (&r, right)], negate, span);
        let test = match row {
            rows::OpPick::None => {
                return self.refuse(
                    span,
                    if negate {
                        "operator !=="
                    } else {
                        "operator ==="
                    },
                );
            }
            // The lowering's own text for the core's general row. Two numbers one of which is not proven a
            // double compare by value in both languages, through `_js_num`.
            rows::OpPick::Base(row)
                if row.helper() == "_js_strict_eq"
                    && (l.is_str || r.is_str || (l.is_num && r.is_num)) =>
            {
                // A string still optimistic (`never() === x`) proves nothing to a row (dictionary.md 3).
                let (l, r) = if l.is_str || r.is_str {
                    (l, r)
                } else {
                    (js_num(l), js_num(r))
                };
                let op = if negate { "!=" } else { "==" };
                return Py::boolean(format!("{} {op} {}", l.at(CMP + 1), r.at(CMP + 1)), CMP);
            }
            rows::OpPick::Base(row) | rows::OpPick::Row(row) => {
                self.write_op(row, vec![settled(l), settled(r)], span)
            }
        };
        if negate {
            Py::boolean(format!("not {}", test.at(NOT)), NOT)
        } else {
            test
        }
    }

    /// J105-FX4: a branch of a conditional, or an operand of a logical operator, whose value is
    /// the whole expression's: an exit value's (`exit_expr`) is one itself.
    pub(super) fn branch_out(&mut self, e: &Expression<'_>, exit: bool, typed_ret: bool) -> Py {
        if exit {
            self.exit_expr_at(e, typed_ret)
        } else {
            self.expr(e)
        }
    }

    /// Whether the right side of a logical operator is no thunk.
    /// ADLC B3 (#27): a right side that assigns (`f && (x ??= g())`) is not a thunk: `:=` in a
    /// lambda binds the lambda's own scope. It stays inline, in a conditional expression
    /// (Python evaluates the test first, then only the branch taken).
    /// J105-EX1: only where a walrus binds this function's scope; elsewhere the right side is
    /// the thunk it always was (a member write there needs no walrus, a name's refuses).
    /// J105-AS1: a right side that awaits in a package-mode async body stays inline too (a
    /// `yield` in a lambda would make the lambda a generator).
    pub(super) fn stays_inline(&self, right: &Expression<'_>) -> bool {
        (has_assign(right) && self.walrus_ok())
            || (self.pm_async.is_some_and(|(d, _)| d == self.rets.len())
                && word_count(&self.code_text(right.span()), "await") > 0)
    }

    pub(super) fn logical(&mut self, l: &LogicalExpression<'_>) -> Py {
        let exit = std::mem::take(&mut self.exit_now);
        let typed = std::mem::take(&mut self.exit_typed_now);
        let left = self.branch_out(&l.left, exit, typed);
        // J90-P: the right side runs only where the left is truthy (`&&`) or falsy (`||`), so it
        // is lowered under what that proves of `const` bindings, as an `if` narrows its branches.
        let depth = self.narrow.len();
        let length_ok = self.length_ok;
        match l.operator {
            LogicalOperator::And => {
                self.length_ok = self.pure_test(&l.right);
                self.narrow_on(&l.left, true);
            }
            LogicalOperator::Or => {
                self.length_ok = false;
                self.narrow_on(&l.left, false);
            }
            LogicalOperator::Coalesce => self.length_ok = false,
        }
        let core = match l.operator {
            LogicalOperator::And => "_js_and",
            LogicalOperator::Or => "_js_or",
            LogicalOperator::Coalesce => "_js_coalesce",
        };
        let js = l.operator.as_str();
        // J105-LM5d: `&&` and `||` test their left operand: the core's helpers do so with `_js_truthy`, so any other
        // `op:truthy` row is written inline (and refused below where no walrus can hold the value).
        let truth = (l.operator != LogicalOperator::Coalesce)
            .then(|| self.truth_row(&left, Some(&l.left), l.left.span()))
            .flatten();
        // A host's row of the operator itself needs the right operand as a function (below).
        let own_test = truth.is_some() && rows::all_core(js) && self.walrus_ok();
        let inline = own_test || self.stays_inline(&l.right);
        if !inline {
            self.open_thunk();
        }
        let right = self.branch_out(&l.right, exit, typed);
        let binds = if inline {
            Vec::new()
        } else {
            self.lambda_binds()
        };
        self.length_ok = length_ok;
        self.narrow.truncate(depth);
        let thunk = |code: &str| {
            if binds.is_empty() {
                format!("lambda: {code}")
            } else {
                format!("lambda {}: {code}", binds.join(", "))
            }
        };
        // J105-LM5b (M22): the operator's row. The forms below (Python's `and` / `or`, a test kept inline, the
        // helper's `_value` twin for a right side with no effect) are the lowering's own text for the core's
        // row; any other row is written as itself, its right operand a function of no arguments.
        let operands = [(&left, Some(&l.left)), (&right, Some(&l.right))];
        let helper = match self.pick_op(js, &operands, l.span) {
            rows::OpPick::None => return self.refuse(l.span, format!("operator {js}")),
            rows::OpPick::Base(row) if row.helper() == core => core,
            rows::OpPick::Base(row) | rows::OpPick::Row(row) => {
                if inline && row.status == dictionary::Status::Verified {
                    let construct = format!(
                        "operator {js} by row {} (its right operand assigns or awaits, so it is no function)",
                        row.id
                    );
                    return self.refuse(l.span, construct);
                }
                let right = Py::atom(thunk(&right.code));
                return self.write_op(row, vec![left, right], l.span);
            }
        };
        // J105-EX1: two proven booleans keep Python's own `and` / `or` (it evaluates the right side
        // only where JS does, so a write there stays inline too).
        let both_bool = left.is_bool && right.is_bool && l.operator != LogicalOperator::Coalesce;
        if let Some(row) = truth
            && !own_test
        {
            let construct = format!(
                "operator {js} (its test is the row {}, which cannot be written inline here)",
                row.id
            );
            return self.refuse(l.span, construct);
        }
        if !both_bool
            && truth.is_none()
            && let Some(test) = self.tested_logical(l, &left, &right)
        // J105-PT103
        {
            return test;
        }
        if inline && self.walrus_ok() && (!both_bool || truth.is_some()) {
            self.hot_tmp += 1;
            let holder = format!("_js_u{}", self.hot_tmp);
            let held = Py {
                code: format!("{holder} := {}", left.code),
                ..left.clone()
            };
            let test = match truth {
                Some(row) => self.write_op(row, vec![held], l.left.span()).at(OR),
                None => format!("_js_truthy({})", held.code),
            };
            let code = match l.operator {
                LogicalOperator::And => {
                    // J105-PT111: a conditional there would take the test into its own `else`.
                    format!("({} if {test} else {holder})", right.at(OR))
                }
                LogicalOperator::Or => {
                    format!("({holder} if {test} else {})", right.code)
                }
                LogicalOperator::Coalesce => format!(
                    "({holder} if not _js_is_nullish({holder} := {}) else {})",
                    left.code, right.code
                ),
            };
            let both = if l.operator == LogicalOperator::Coalesce && !left.top {
                let defined = left.fact().defined().unwrap_or_default();
                Py::atom("")
                    .with_fact(Some(&defined))
                    .meet_into(&right, Py::atom(code))
            } else {
                left.meet_into(&right, Py::atom(code))
            };
            return Py {
                is_bool: false,
                pure: false,
                ..both
            };
        }
        match l.operator {
            LogicalOperator::And | LogicalOperator::Or if left.is_bool && right.is_bool => {
                let (op, prec) = if l.operator == LogicalOperator::And {
                    ("and", AND)
                } else {
                    ("or", OR)
                };
                Py::boolean(
                    format!("{} {op} {}", left.at(prec), right.at(prec + 1)),
                    prec,
                )
            }
            op => {
                let code = if right.pure {
                    format!("{helper}_value({}, {})", left.code, right.code)
                } else {
                    format!("{helper}({}, {})", left.code, thunk(&right.code))
                };
                // The value is one of the two operands (J87: so is what it proves). J91-3
                // (#341): `a ?? b` is `a` only where `a` is neither `null` nor `undefined`, so
                // what `a` is when defined, met with `b`.
                let both = if op == LogicalOperator::Coalesce && !left.top {
                    let defined = left.fact().defined().unwrap_or_default();
                    Py::atom("")
                        .with_fact(Some(&defined))
                        .meet_into(&right, Py::atom(code))
                } else {
                    left.meet_into(&right, Py::atom(code))
                };
                Py {
                    is_bool: false,
                    ..both
                }
            }
        }
    }

    /// J105-LM5d: the one reader of the `op:truthy` row (ToBoolean), for every site that tests `value`. `None`:
    /// the core's own row holds, and the site keeps its text for it (`_js_truthy`, or a native test). Any other row
    /// (another helper, a host's guarded one, a `refuse`) is for the site to write with `write_op`.
    pub(super) fn truth_row(
        &mut self,
        value: &Py,
        e: Option<&Expression<'_>>,
        span: Span,
    ) -> Option<&'static Meaning> {
        match self.pick_op("truthy", &[(value, e)], span) {
            rows::OpPick::None => None,
            rows::OpPick::Base(row) => (row.helper() != "_js_truthy").then_some(row),
            rows::OpPick::Row(row) => Some(row),
        }
    }

    /// J105-LMX1: the refusal of a call of the array method `name` whose helper tests what the callback answers by
    /// the core's row, where the host has another for such a value.
    pub(super) fn untested_callback(&mut self, name: &str, span: Span) -> Option<Py> {
        if !TESTS_CALLBACK.contains(&name) {
            return None;
        }
        let row = self.other_truth(&Py::atom(""), span)?;
        let construct = format!(
            ".{name} (its helper tests what the callback answers, not by the row {})",
            row.id
        );
        Some(self.refuse(span, construct))
    }

    /// J105-LMX1: `truth_row` for a value no expression of the source writes (what a callback answers).
    pub(super) fn other_truth(&mut self, value: &Py, span: Span) -> Option<&'static Meaning> {
        let is_core =
            |row: &Meaning| row.status == Status::Verified && row.helper() == "_js_truthy";
        if dictionary::active().rows_of("op:truthy").all(is_core) {
            return None;
        }
        self.truth_row(value, None, span)
    }

    /// J105-OP1: ToBoolean of a tested value as a Python bool: `truth_row`'s row, or the core's (`truthy`: a
    /// proven boolean, string or number named once natively, else `_js_truthy`).
    pub(super) fn truthy(&mut self, value: Py, e: &Expression<'_>) -> Py {
        match self.truth_row(&value, Some(e), e.span()) {
            None => match self.usual_truthy(&value) {
                Some(test) => test,
                None => truthy(value),
            },
            Some(row) => self.write_op(row, vec![value], e.span()),
        }
    }

    pub(super) fn unary(&mut self, u: &UnaryExpression<'_>) -> Py {
        self.note_typeof_builtin(u); // J105-G1C (row 1, `reflect_values.rs`)
        match u.operator {
            UnaryOperator::LogicalNot => {
                self.allow_async_read(&u.argument);
                self.only_tested(&u.argument);
                let value = self.peek(&u.argument);
                // J105-LM5d: `!x` is `not` of the tested value (the `op:truthy` row's say), unless a row of `op:!`
                // says something else.
                match self.pick_op("!", &[(&value, Some(&u.argument))], u.span) {
                    rows::OpPick::None => self.refuse(u.span, "operator !"),
                    rows::OpPick::Base(row) | rows::OpPick::Row(row)
                        if !rows::negation_of(row, "_js_truthy") =>
                    {
                        self.write_op(row, vec![value], u.span)
                    }
                    _ => {
                        let value = self.truthy(value, &u.argument);
                        Py::boolean(format!("not {}", value.at(NOT)), NOT)
                    }
                }
            }
            UnaryOperator::UnaryNegation => {
                // J86: only a non-zero literal is negated in place; anything else may be 0 (whose
                // negation is -0, which only a float holds) or a BigInt: the row's helper.
                // J105-LM5 (M23): `-5` is how a number is written (`rows::literal`), so no row is asked.
                let literal =
                    matches!(strip(&u.argument), Expression::NumericLiteral(n) if n.value != 0.0);
                if !literal {
                    return self.negation(u);
                }
                // `-(5)` is the operator on a value: a row other than the core's own writes it.
                if !matches!(&u.argument, Expression::NumericLiteral(_)) {
                    let value = self.expr(&u.argument);
                    if let rows::OpPick::Row(row) =
                        self.pick_op("unary-", &[(&value, Some(&u.argument))], u.span)
                    {
                        return self.write_op(row, vec![value], u.span);
                    }
                }
                // Negating a double is exact, so normalising the operand is enough.
                let value = js_num(self.expr(&u.argument));
                // J91-1: the negation of a non-zero int literal below 2**53 is a safe int.
                let is_int = value.is_int;
                let is_count = value.is_count;
                // J105-FX1 row 3: and of a literal Python spells as a float (`0.5`, `1e+21`) a
                // float (`-0.5`), as J89-3 proves the literal itself: `n * -0.5` is native as
                // `n * 0.5` is.
                Py {
                    is_num: true,
                    is_double: true,
                    is_int,
                    is_count,
                    is_f64: value.is_f64,
                    pure: value.pure,
                    ..Py::new(format!("-{}", value.at(UNARY)), UNARY)
                }
            }
            UnaryOperator::Typeof => {
                // J105-NG1: `typeof self`, a global Node does not define: `'undefined'`, nothing read.
                if let Expression::Identifier(id) = strip(&u.argument)
                    && id.name == "self"
                    && self.is_host_global("self")
                {
                    return Py {
                        is_str: true,
                        pure: true,
                        ..Py::atom(py_str("undefined"))
                    };
                }
                // ADLC B3 (#27), R2.22: `typeof structuredClone` / `typeof globalThis.structuredClone`.
                if self.is_structured_clone(&u.argument) {
                    return Py {
                        is_str: true,
                        pure: true,
                        ..Py::atom(py_str("function"))
                    };
                }
                // J105-SY1 (row 1): `typeof` of a name only an ambient namespace binds (an
                // unbound name), which JS answers without reading it.
                // J105-MO1 (C01): `typeof module` in an ES module, which has no `module`.
                // J105-SCX (MOR f13): `typeof x` where every binding of `x` is a block's out of
                // reach and Node has no global `x`: an unresolvable reference, `"undefined"`.
                if let Expression::Identifier(id) = strip(&u.argument)
                    && ((self.ambient.contains(id.name.as_str())
                        && self.names_global(id.name.as_str()))
                        || self.free_cjs_global(id.name.as_str(), id.span.start)
                        || self.undeclared_global(id.name.as_str(), id.span.start))
                {
                    return Py {
                        is_str: true,
                        pure: true,
                        ..Py::atom(py_str("undefined"))
                    };
                }
                let value = self.expr(&u.argument);
                // J105-LM5 (M23): the row of `op:typeof`; the member forms below fuse the read into it.
                let row = match self.pick_op("typeof", &[(&value, Some(&u.argument))], u.span) {
                    rows::OpPick::None => return self.refuse(u.span, "operator typeof"),
                    rows::OpPick::Row(row) => {
                        return self.write_op(row, vec![settled(value)], u.span);
                    }
                    rows::OpPick::Base(row) => row,
                };
                // J105-FM2b row 1: `typeof o.m` / `typeof o?.m`, `m` named like a method, read
                // through `_js_get`: a method answers `function` without being read as a value
                // (yaml's `typeof value?.toJSON === 'function'`).
                if let Some(name) = member_name(&u.argument)
                    && let Some(rest) = value
                        .code
                        .strip_prefix("_js_get(")
                        .map(|r| ("_js_typeof_get(", r))
                        .or_else(|| {
                            value
                                .code
                                .strip_prefix("_js_opt_get(")
                                .map(|r| ("_js_typeof_opt_get(", r))
                        })
                    && rest.1.ends_with(&format!(", {})", py_str(name)))
                    && one_expression(&rest.1[..rest.1.len() - 1])
                    && is_js_method_name(name)
                        | is_method_row(name)
                        | self.is_class_method_name(name)
                {
                    return Py {
                        is_str: true,
                        ..Py::atom(format!("{}{}", rest.0, rest.1))
                    };
                }
                self.write_op(row, vec![settled(value)], u.span)
            }
            // J103-U6 (B4): `~x`. J105-LM5 (M23): the row of `op:~`; a proven BigInt's row answers one,
            // any other operand's an int in Int32 range.
            UnaryOperator::BitwiseNot => {
                let value = self.expr(&u.argument);
                match self.pick_op("~", &[(&value, Some(&u.argument))], u.span) {
                    rows::OpPick::None => self.refuse(u.span, "operator ~"),
                    rows::OpPick::Row(row) => self.write_op(row, vec![value], u.span),
                    rows::OpPick::Base(row) => {
                        let code = format!("{}({})", row.helper(), value.code);
                        if value.top {
                            return Py::atom(code).with_fact(None);
                        }
                        if !no_bigint(&value) {
                            return big_or_num(code);
                        }
                        Py {
                            is_int: true,
                            ..returned(Ret::Num, code)
                        }
                    }
                }
            }
            // J94-8: `delete o[k]` / `delete o.k` (no optional chain): `_js_delete`, the own key of
            // a plain object removed (true, there or not); anything else is outside the subset.
            UnaryOperator::Delete => match strip(&u.argument) {
                Expression::ComputedMemberExpression(m) if !m.optional => {
                    let object = self.expr(&m.object);
                    let key = self.expr(&m.expression);
                    self.delete_member(object, key.code, u.span)
                }
                Expression::StaticMemberExpression(m) if !m.optional => {
                    let object = self.expr(&m.object);
                    let key = py_str(m.property.name.as_str());
                    self.delete_member(object, key, u.span)
                }
                _ => self.refuse(u.span, "delete of anything but a member"),
            },
            // J105-OP1: `+x` (ToNumber, `op:unary+`) and `void x` (`x` evaluated, then
            // `undefined`, `op:void`) are the dictionary's operator rows; with none holding, the
            // site is refused as before (`operator +`, `operator void`).
            UnaryOperator::UnaryPlus | UnaryOperator::Void => {
                let op = if u.operator == UnaryOperator::Void {
                    "void"
                } else {
                    "unary+"
                };
                let mut value = self.expr(&u.argument);
                // J105-LMX1: a row may drop a pure operand; a name that may be in its dead zone throws.
                value.pure &= self.settled(&u.argument);
                match self.pick_op(op, &[(&value, Some(&u.argument))], u.span) {
                    rows::OpPick::None => {
                        let construct = format!("operator {}", u.operator.as_str());
                        self.refuse(u.span, construct)
                    }
                    rows::OpPick::Base(row) | rows::OpPick::Row(row) => {
                        self.write_op(row, vec![value], u.span)
                    }
                }
            }
        }
    }
}

/// J105-LMX1: the array methods whose runtime helper tests what the callback answers (`_js_truthy(callback(..))`).
const TESTS_CALLBACK: [&str; 7] = [
    "every",
    "some",
    "find",
    "findIndex",
    "findLast",
    "findLastIndex",
    "filter",
];

/// J105-LM5: an operand of an operator whose answer has one type whatever the operand is (`instanceof` a
/// boolean, `typeof` a string): an operand still optimistic does not make the answer so (`write_op`).
fn settled(operand: Py) -> Py {
    Py {
        top: false,
        ..operand
    }
}

/// `value` as a JS double holds it (SUBSET.md, Numbers): wrapped in `_js_num` unless it already is.
pub(super) fn js_num(value: Py) -> Py {
    if value.is_double || value.is_str {
        value
    } else {
        Py {
            is_num: value.is_num,
            is_double: true,
            pure: value.pure,
            ..Py::atom(format!("_js_num({})", value.code))
        }
    }
}

/// `left ** right` as the row `row` says it, with the facts of Number::exponentiate (NaN, the infinities, -0 and a
/// negative base as JS has them; two BigInts exactly); `None` where its helper is not the core's.
fn power_by(row: &Meaning, left: &Py, right: &Py) -> Option<Py> {
    if row.status != Status::Verified || row.helper() != "_js_pow" {
        return None;
    }
    let value = Py {
        is_num: left.is_num && right.is_num,
        is_double: true,
        ..Py::atom(format!("_js_pow({}, {})", left.code, right.code))
    };
    Some(if left.top || right.top {
        value.with_fact(None)
    } else {
        value
    })
}

/// Both operands are proven numbers a double holds, neither optimistic, and one is a proven float: Python's
/// float arithmetic is JS's (`f64_arith`).
fn f64_pair(left: &Py, right: &Py) -> bool {
    let num = |p: &Py| p.is_num && p.is_double && !p.top;
    num(left) && num(right) && (left.is_f64 || right.is_f64)
}

/// J105-LM10 (M24): the operands of `+ - * / %` as the number model takes them, for the choice of the row: a
/// number not proven a double is wrapped (`_js_num`) and is one, and `+` takes two operands still optimistic
/// (`types::Fact::top`) as numbers, or as strings where one is proven a string.
fn arith_sites(op: BinaryOperator, left: &Py, right: &Py, sites: [ArgSite; 2]) -> [ArgSite; 2] {
    use BinaryOperator as Op;
    let optimistic = left.top || right.top;
    let [l, r] = sites;
    if f64_pair(left, right) {
        return [l, r].map(|site| rows::read_as(site, rows::NUMBER));
    }
    let bigints = left.is_bigint && right.is_bigint && !optimistic;
    let values = match op {
        Op::Addition if bigints => return [l, r],
        Op::Addition if left.is_num && right.is_num => rows::NUMBER,
        Op::Addition if left.is_str && right.is_str => rows::STRING,
        Op::Subtraction if left.is_num && right.is_num && !optimistic => rows::NUMBER,
        _ => return [l, r],
    };
    [rows::read_as(l, values), rows::read_as(r, values)]
}

/// `left <op> right` as the arithmetic row `row` says it, in the number model's spelling and with its facts;
/// `None` where the row's word is none of the model's (a host's helper) or it refuses the site.
/// J87: the result of an optimistic operand is optimistic (`types::Fact::top`).
fn arith_by(d: &Dictionary, row: &Meaning, left: &Py, right: &Py) -> Option<Py> {
    if row.status != Status::Verified {
        return None;
    }
    // Two numbers neither of which is a proven float: the product and the quotient are int-when-exact, which is
    // how the operator's general row answers.
    let word = match (row.js_text.as_str(), row.helper()) {
        ("op:*", "*") | ("op:/", "_js_fdiv") if !f64_pair(left, right) => {
            rows::general_word(d, &row.js_text)?
        }
        (_, word) => word,
    };
    let result = arith_word(word, left, right)?;
    Some(if left.top || right.top {
        result.with_fact(None)
    } else {
        result
    })
}

/// J105-LM8: `p` is proven a value whose ToNumeric is a number. (An object's `valueOf` may answer a BigInt.)
fn no_bigint(p: &Py) -> bool {
    !p.top && (p.is_num || p.is_str || p.is_bool || p.is_list || p.is_null || p.is_undef)
}

/// J105-LM8: a BigInt and a number do not mix (a TypeError), so one operand proven no BigInt makes the answer a number.
/// An optimistic operand's answer is optimistic (`arith_by`).
fn one_no_bigint(left: &Py, right: &Py) -> bool {
    left.top || right.top || no_bigint(left) || no_bigint(right)
}

/// J105-LM8: the answer of an operator on operands that may be BigInts: one, or a number a double holds.
fn big_or_num(code: String) -> Py {
    Py {
        is_double: true,
        canon: true,
        usual: Ret::Num,
        ..Py::atom(code)
    }
}

fn arith_word(word: &str, left: &Py, right: &Py) -> Option<Py> {
    let call = || Py::atom(format!("{word}({}, {})", left.code, right.code));
    Some(match word {
        // A `binop` row: Python's own operator on two numbers.
        "+" | "-" | "*" if f64_pair(left, right) => f64_arith(word, left, right),
        "+" | "-" if left.is_num && right.is_num => {
            // J91-1 (#341): two indices (each an int in `[0, 2**52]`) add to an int within 2**53 and
            // subtract to one within 2**52 of zero: the exact result is a double's exact int, so it is
            // JS's, and Python's int arithmetic is the whole lowering (no `_js_num`). Not for an
            // optimistic operand (`arith_by` re-marks the result optimistic, as for any other).
            // J105-PT98: a count is within 2**52 of zero too.
            let near = |p: &Py| (p.is_idx || p.is_count) && p.is_int && !p.top;
            if near(left) && near(right) {
                let is_count =
                    left.is_count && count_step(right) || count_step(left) && right.is_count;
                return Some(Py {
                    is_num: true,
                    is_double: true,
                    is_int: true,
                    is_count,
                    is_idx: is_count && word == "+" && left.is_idx && right.is_idx,
                    pure: left.pure && right.pure,
                    ..Py::new(
                        format!("{} {word} {}", left.at(ADD), right.at(ADD + 1)),
                        ADD,
                    )
                });
            }
            let (left, right) = (js_num(left.clone()), js_num(right.clone()));
            rounded(format!("{} {word} {}", left.at(ADD), right.at(ADD + 1)))
        }
        "_js_fdiv" if f64_pair(left, right) => f64_div(word, left, right),
        // J105-FX3 row 4: two operands each proven a number or a BigInt, or answered by an
        // arithmetic helper (`_js_mul(...)`: a number or a BigInt), keep Python's `-`, which
        // `_JsBigInt`'s `__sub__` makes exact or JS's TypeError for a BigInt.
        "_js_sub" if numeric(left) && numeric(right) => {
            let is_num = one_no_bigint(left, right);
            let (left, right) = (js_num(left.clone()), js_num(right.clone()));
            Py {
                is_num,
                ..rounded(format!("{} - {}", left.at(ADD), right.at(ADD + 1)))
            }
        }
        // J105-FX3 row 4 (OPR M1, the general part): an operand not proven a number (a string,
        // `null`, `undefined`, a Set member, an `any` local) goes through `_js_sub`: ToNumeric of
        // each side, left first, two BigInts exactly, a BigInt and a number JS's catchable
        // TypeError, else the difference of the two doubles int-when-exact. Python's own `-`
        // raised a TypeError no JS `catch` meant (`"12" - 1`), or answered what JS does not
        // (`True - 1`, a Set difference). J105-LM8 (J105-LMR4 B1): it is a number where one operand is
        // proven no BigInt; two that are not may be BigInts, and so may their difference.
        "_js_sub" => Py {
            is_num: one_no_bigint(left, right),
            is_double: true,
            canon: true,
            usual: Ret::Num,
            ..call()
        },
        // J103-U2: two BigInts (each `isinstance` of `_JsBigInt`): `_js_add` answers a fresh
        // `_JsBigInt` itself (its J103-D7 branch for two exact ones, `_js_bigint_operands` for a
        // subclass), so the sum is `big`. Two exact ones (`big`): that branch inline,
        // `_JsBigInt(a.value + b.value)`, the operand of `_JsBigInt(<name or integer>)` read as
        // itself (what `.value` of it is).
        "_js_add" if left.is_bigint && right.is_bigint && !left.top && !right.top => Py {
            is_big: true,
            is_bigint: true,
            ..if left.is_big && right.is_big {
                Py::atom(format!(
                    "_JsBigInt({} + {})",
                    big_value(left),
                    big_value(right)
                ))
            } else {
                call()
            }
        },
        // J86: a lead surrogate ending `left` and a trail surrogate starting `right` form
        // one character in JS; `_js_cat` joins them unless either end is known safe.
        "_js_cat" if left.is_str && right.is_str => Py {
            is_str: true,
            safe_start: left.safe_start,
            safe_end: right.safe_end,
            ..if left.safe_end || right.safe_start {
                Py::new(format!("{} + {}", left.at(ADD), right.at(ADD + 1)), ADD)
            } else {
                call()
            }
        },
        // J105-TF2: one operand never a float, `_js_add` never takes its float+float fast
        // path: every other branch answers through `_js_num`, a string or a BigInt.
        "_js_add" => {
            let raw = may_float(left) && may_float(right);
            Py {
                raw_add: raw,
                canon: !raw,
                ..call()
            }
        }
        // J86: `*`, `/`, `%` through the runtime: doubles (with -0, Infinity and NaN where JS
        // has them) or two BigInts exactly; a mix is the TypeError JS raises.
        // J105-TF2: each answers int-when-exact (a fuzz over ints, floats, +-0, NaN, the
        // infinities and 2^53 found no integral float, `J105-TF2-scripts/canon`).
        "_js_mul" | "_js_div" | "_js_mod" => Py {
            is_num: left.is_num && right.is_num,
            is_double: true,
            canon: true,
            ..call()
        },
        _ => return None,
    })
}

/// J105-PT98: a literal small enough to step a count by (`types::Fact::count`).
fn count_step(p: &Py) -> bool {
    is_int_literal(&p.code)
        && p.code
            .trim_start_matches('-')
            .parse::<u64>()
            .is_ok_and(|n| n <= crate::types::COUNT_STEP)
}

/// J105-PT98: what `n++` / `n--` makes of `n`, a proven number: Python's own sum where `n` is an int near zero, else
/// rounded to a double (its code, and its fact as the binding keeps it: an index only going up).
pub(super) fn updated(n: &str, target: &Py, plus: bool) -> (String, Fact) {
    let word = if plus { "+" } else { "-" };
    // Optimistic: what the first value of the binding may still turn out to be, at best.
    let count = target.is_count;
    let near = (target.is_idx || count) && target.is_int;
    let sum = format!("{n} {word} 1");
    if !near {
        return (format!("_js_num({sum})"), Fact::num());
    }
    let fact = Fact {
        count,
        idx: count && plus && target.is_idx,
        ..Fact::int()
    };
    (sum, fact)
}

/// J103-U2: the int a `big` value holds, as an operand of `+`: the `x` of `_JsBigInt(x)` when `x`
/// is a name or an integer literal (the value `.value` would read), else `<value>.value`.
fn big_value(p: &Py) -> String {
    if let Some(inner) = p
        .code
        .strip_prefix("_JsBigInt(")
        .and_then(|rest| rest.strip_suffix(')'))
    {
        let digits = inner.strip_prefix('-').unwrap_or(inner);
        let name = !inner.is_empty()
            && inner.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
            && !inner.starts_with(|c: char| c.is_ascii_digit())
            && !crate::pyfmt::is_py_keyword(inner);
        let int = !digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit());
        if name || int && !inner.starts_with('-') {
            return inner.to_string();
        }
        // J103-U3: `_JsBigInt(int(y))`, `y` a name: its `.value` is that `int(y)`.
        if let Some(arg) = inner.strip_prefix("int(").and_then(|r| r.strip_suffix(')'))
            && is_name(arg)
        {
            return inner.to_string();
        }
    }
    format!("{}.value", p.at(ATOM))
}

/// J89-3: `left <op> right` for `+ - * /` when both are proven numbers and at least one is a
/// proven float (`f64_pair`). Python's float arithmetic is IEEE-754's, and an int within 2**53 (all a
/// proven number can be) converts to the double it is exactly, so `+`, `-` and `*` are the native
/// operators and the result is a float; division is `f64_div`'s, and `%` keeps its helper.
/// Where the general helpers spell an integral product or quotient as an int, this spells it as a
/// float: the same JS value, which every runtime helper reads either way (`+` of two floats was
/// already one, J89-2).
fn f64_arith(word: &str, left: &Py, right: &Py) -> Py {
    let prec = if word == "*" { MUL } else { ADD };
    let code = format!("{} {word} {}", left.at(prec), right.at(prec + 1));
    f64_answer(code, prec, left, right)
}

/// Division is native too, except that a zero divisor (`0.0`, `-0.0`, or an int 0), where Python raises
/// ZeroDivisionError, takes `_js_div`'s answer (a signed Infinity or NaN, a float either way): inline when
/// the divisor is a name or a literal (read twice; both operands are side-effect free there), else
/// through the row's helper `word` (`_js_fdiv`).
fn f64_div(word: &str, left: &Py, right: &Py) -> Py {
    let simple = |p: &Py| {
        let c = p.code.as_str();
        p.pure
            && !c.is_empty()
            && (c.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '_')
                && !c.starts_with(|ch: char| ch.is_ascii_digit())
                || c.parse::<f64>().is_ok())
    };
    let (code, prec) = match right.code.parse::<f64>() {
        Ok(divisor) if divisor != 0.0 => (format!("{} / {}", left.at(MUL), right.at(MUL + 1)), MUL),
        _ if simple(right) && left.pure => (
            format!(
                "{l} / {r} if {r} else _js_div({lc}, {r})",
                l = left.at(MUL),
                r = right.code,
                lc = left.code
            ),
            TERNARY,
        ),
        _ => (format!("{word}({}, {})", left.code, right.code), ATOM),
    };
    f64_answer(code, prec, left, right)
}

fn f64_answer(code: String, prec: u8, left: &Py, right: &Py) -> Py {
    Py {
        is_num: true,
        is_double: true,
        is_f64: true,
        pure: left.pure && right.pure,
        ..Py::new(code, prec)
    }
}

/// J105-FX1 row 5: a value `f64_arith` proves a float, back in the number model's int-when-exact
/// spelling where it leaves a function (`return`, an arrow's expression body). Inside a function
/// the native float stands, so the fast arithmetic and its loops are unchanged; a caller (a Python
/// host above all: `86400000 * y` was `31557600000.0` where Node answers `31557600000`) reads the
/// value every general helper would have answered (`_js_double_out`: an integral finite value
/// within 2^53 an `int`, -0 a float). A literal is spelled as it stands: one Python spells as a
/// float is not integral (`0.75`), -0, or past 2^53 (`1e+21`), and `_js_double_out` keeps each.
/// The answer is a proven number, no longer a proven float. J105-FX2 row 3: an element of an array
/// literal and a value of an object literal too (`[z + 0.5]`, `{ v: a * 1.5 }`), which a Python
/// caller reads as they stand.
pub(super) fn f64_out(value: Py) -> Py {
    if !value.is_f64 || value.top || value.code.parse::<f64>().is_ok() {
        return value;
    }
    Py {
        is_num: true,
        is_double: true,
        is_finite: value.is_finite,
        no_null: value.no_null,
        no_undef: value.no_undef,
        pure: value.pure,
        canon: true,
        ..Py::atom(format!("_js_double_out({})", value.code))
    }
}

/// J105-TF2X (TF2R M1): `f64_out` of a proven float (`type(v) is float`) where a walrus may bind
/// (`exit_walrus`): `(_js_f if not (_js_f := v).is_integer() else _js_double_out(_js_f))`. A
/// non-integral float, NaN or an infinity (`is_integer()` false) leaves as it is with no call;
/// an integral one takes `_js_double_out`'s own test (the int, or -0 and a float past 2^53).
pub(super) fn f64_walrus(value: Py) -> Py {
    if value.code.parse::<f64>().is_ok() {
        return value;
    }
    Py {
        is_num: true,
        is_double: true,
        is_finite: value.is_finite,
        no_null: value.no_null,
        no_undef: value.no_undef,
        pure: value.pure,
        canon: true,
        ..Py::atom(format!(
            "(_js_f if not (_js_f := {}).is_integer() else _js_double_out(_js_f))",
            value.code
        ))
    }
}

/// J105-FX3: a read of a binding that may hold a float (`Assume::maybe_float`), int-when-exact at
/// the cost of one `type` test for an int: `s if type(s) is not float else _js_double_out(s)`.
pub(super) fn name_out(value: Py) -> Py {
    let c = value.code.clone();
    Py {
        is_finite: value.is_finite,
        no_null: value.no_null,
        no_undef: value.no_undef,
        pure: value.pure,
        is_num: value.is_num,
        is_double: value.is_double,
        canon: true,
        ..Py::new(
            format!("{c} if type({c}) is not float else _js_double_out({c})"),
            TERNARY,
        )
    }
}

/// J105-FX3: a value that may be an integral float the number model spells as an int, not a
/// proven float (`f64_out` handles those), int-when-exact where a Python caller reads it as it
/// stands, through `_js_double_out(...)`: a `_js_add(l, r)` both of whose operands may be floats
/// (`raw_add`: `(a: number, b: number) => a + b` in a nested arrow, whose float+float fast path
/// answers the native sum `1.0`), `Math.max` / `Math.min` (`_js_max(...)`, which answer the
/// argument itself) and a Float64Array element read (`_js_ta_get(...)`, J105-EXX). A string, or
/// anything else `_js_double_out` does not change, passes through it as it is.
pub(super) fn maybe_float_out(value: Py) -> Py {
    // J105-TF2: an answer proven `canon` (a `Math.max` of canonical arguments) needs no wrap.
    if value.top
        || value.canon
        || value.is_f64
        || value.is_int
        || value.is_str
        || value.is_bool
        || value.is_list
        || value.is_map
        || value.is_set
        || value.is_bigint
        || value.is_dict
    {
        return value;
    }
    let c = value.code.as_str();
    let extreme = (c.starts_with("_js_max(") || c.starts_with("_js_min(")) && balanced_call(c);
    // J105-EXX (EXR M1): an element of a Float64Array (`_js_ta_get`, a float or `undefined`,
    // which `_js_double_out` passes through): a Python caller reads `1` where Node answers 1.
    let typed_read = c.starts_with("_js_ta_get(") && balanced_call(c);
    if !(value.raw_add || extreme || typed_read) {
        return value;
    }
    // J105-FX4: the inline guarded add (J90-P6, `hot`: `(a + b if type(a) is int and ... else
    // _js_add(a, b))`) answers an exact int on its first arm (two ints within 2^52), so only its
    // fallback is wrapped, and the common int case calls nothing more.
    let code = match guarded_add_fallback(c) {
        Some(at) => format!(
            "{} else _js_double_out({}))",
            &c[..at],
            &c[at + " else ".len()..c.len() - 1]
        ),
        None => format!("_js_double_out({c})"),
    };
    Py {
        is_num: value.is_num,
        is_double: value.is_double,
        is_finite: value.is_finite,
        no_null: value.no_null,
        no_undef: value.no_undef,
        pure: value.pure,
        canon: true,
        ..Py::atom(code)
    }
}

/// J105-FX3 row 4: `p` is a number or a BigInt: proven one, or the answer of an arithmetic helper
/// (ToNumeric of its operands: `_js_mul(...)`, ...). Python's `-` on two such is JS's (`_js_num` of
/// a number, `_JsBigInt.__sub__` for a BigInt, a mix its TypeError).
pub(super) fn numeric(p: &Py) -> bool {
    if p.top {
        return false;
    }
    let c = p.code.as_str();
    p.is_num
        || p.is_bigint
        || [
            "_js_mul(", "_js_div(", "_js_mod(", "_js_sub(", "_js_pow(", "_js_neg(",
        ]
        .iter()
        .any(|h| c.starts_with(h) && balanced_call(c))
}

/// J105-FX3: `p` may be a float at run time: it is proven nothing else (an int, a string, ...),
/// and it is not an integer literal.
pub(super) fn may_float(p: &Py) -> bool {
    !(p.is_int
        || p.is_str
        || p.is_bool
        || p.is_list
        || p.is_map
        || p.is_set
        || p.is_bigint
        || p.is_dict
        || p.is_null
        || p.is_undef
        || is_int_literal(&p.code))
}

pub(super) fn is_lead(unit: u16) -> bool {
    (0xd800..=0xdbff).contains(&unit)
}

pub(super) fn is_trail(unit: u16) -> bool {
    (0xdc00..=0xdfff).contains(&unit)
}

/// The result of `+` or `-` on two doubles, rounded to a double as JS does.
/// J91-1 (#341): a length (of a proven list, `len`; of a proven `str`, its UTF-16 units) is an index
/// (`types::IDX_MAX`, 2**52). A list of n items holds n pointers (8n bytes) and a `str` of n code
/// points at least n bytes, so a list past 2**52 items would need 32 PiB and a `str` past 2**51
/// code points (2**52 units) 2 PiB, in one object: the largest single-image machines address under
/// 2**47 bytes of memory (and no CPython build runs where a process can hold 2**51 bytes).
pub(super) fn len_idx(value: Py) -> Py {
    Py {
        is_int: true,
        is_idx: true,
        ..value
    }
}

/// J105-PT98: a length, where it is proven an index, is a count too (`types::Fact::count`).
pub(super) fn counted(value: Py) -> Py {
    Py {
        is_count: value.is_idx && value.is_int,
        ..value
    }
}

/// J88-2, J103-U6 (B4): `a << b` of two small non-negative integer literals, and `&`, `|`, `^` of two whole literals
/// in Int32 range, folded.
fn fold_bits(b: &BinaryExpression<'_>) -> Option<Py> {
    use BinaryOperator as Op;
    let (Expression::NumericLiteral(l), Expression::NumericLiteral(r)) =
        (strip(&b.left), strip(&b.right))
    else {
        return None;
    };
    let folded = if b.operator == Op::ShiftLeft {
        let small = l.value >= 0.0
            && l.value.fract() == 0.0
            && r.value >= 0.0
            && r.value.fract() == 0.0
            && r.value < 31.0
            && l.value < 2f64.powi(31 - r.value as i32);
        small.then(|| (l.value as i64) << (r.value as i64))?
    } else {
        let (l, r) = (int32_literal(l.value)?, int32_literal(r.value)?);
        match b.operator {
            Op::BitwiseAnd => l & r,
            Op::BitwiseOR => l | r,
            Op::BitwiseXOR => l ^ r,
            _ => return None,
        }
    };
    Some(Py {
        is_num: true,
        is_double: true,
        is_int: b.operator != Op::ShiftLeft,
        pure: true,
        ..Py::atom(folded.to_string())
    })
}

/// J103-U6 (B4): a whole numeric literal in Int32 range, which ToInt32 leaves as it is.
fn int32_literal(value: f64) -> Option<i64> {
    (value.fract() == 0.0 && (-2_147_483_648.0..2_147_483_648.0).contains(&value))
        .then_some(value as i64)
}

/// J103-U6 (B4): a bitwise operator with an operand proven a BigInt (`types::Fact::bigint`): the
/// BigInt helper, which answers a fresh `_JsBigInt` (two BigInts) or throws JS's TypeError (a BigInt
/// and anything else; `>>>` always). An operand from a round that has not proven it yet
/// (`top`) leaves the answer optimistic. None when neither operand is a proven BigInt.
pub(super) fn big_bitwise(helper: &str, left: &Py, right: &Py) -> Option<Py> {
    let code = format!("{helper}({}, {})", left.code, right.code);
    if left.top || right.top {
        return Some(Py::atom(code).with_fact(None));
    }
    (left.is_bigint || right.is_bigint).then(|| Py {
        is_big: true,
        is_bigint: true,
        ..Py::atom(code)
    })
}

fn rounded(code: String) -> Py {
    Py {
        is_num: true,
        is_double: true,
        canon: true,
        ..Py::atom(format!("_js_num({code})"))
    }
}

/// ToBoolean as the lowering writes it: the `op:truthy` row's meaning, with a proven boolean, string
/// or number named once tested natively (both languages agree there) and `_js_truthy` otherwise.
pub(super) fn truthy(value: Py) -> Py {
    if value.is_bool {
        value
    } else if value.is_str {
        // J87: a proven `str` is falsy exactly when empty, in both languages.
        Py::boolean(format!("{} != \"\"", value.at(CMP + 1)), CMP)
    } else if value.is_num && value.pure && !value.top && value.prec == ATOM {
        // J90-P3: a proven number named once (a name, an element read): falsy exactly when it is
        // `0`, `-0` or NaN (`x == x` is false only for NaN).
        Py::boolean(format!("{c} != 0 and {c} == {c}", c = value.code), AND)
    } else {
        Py::boolean(format!("_js_truthy({})", value.code), ATOM)
    }
}

#[cfg(test)]
mod tests {
    use super::TESTS_CALLBACK;

    /// The premise of `TESTS_CALLBACK`, read from the runtime's text.
    #[test]
    fn the_helpers_that_test_a_callback_are_named() {
        let mut found = Vec::new();
        let mut def = "";
        for line in crate::runtime_single().lines() {
            if let Some(head) = line.strip_prefix("def ") {
                def = head.split('(').next().unwrap();
            } else if line.contains("_js_truthy(callback(") {
                match def {
                    // the two methods' common walk (J105-OC2)
                    "_js_md_last" => found.extend(["findLast", "findLastIndex"]),
                    _ => found.push(def.trim_start_matches("_js_m_")),
                }
            }
        }
        found.sort_unstable();
        let mut named = TESTS_CALLBACK.to_vec();
        named.sort_unstable();
        assert_eq!(found, named);
    }
}

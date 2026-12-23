//! J105-OP2: assignments whose target or value needs a temporary. `docs/compiler/subset.md`
//! (Expressions: assignment) has the table; the rules are JS's own evaluation order:
//!
//! - **The target is evaluated once, first.** `o[k] op= v` evaluates `o`, then `k`, then reads
//!   `o[k]`, then evaluates `v`, then writes. A receiver or a key that is not a plain name or a
//!   literal is held in a temporary (a line `_js_tN = ...` before a statement, a walrus
//!   `(_js_uN := ...)` inside an expression), so it runs once; a name or a literal is read where it
//!   stands, since nothing can run between its two reads (both are arguments evaluated before `v`).
//! - **A compound operator is the binary operator's own lowering** (`combine`): `+ - * / %` through
//!   `arith`, `**` through `_js_pow`, the shifts and bitwise operators through their int32/uint32
//!   helpers (or the BigInt helpers for a proven BigInt operand). No bare Python operator meets an
//!   operand that is not proven.
//! - **A logical assignment short-circuits**: `??=`, `||=` and `&&=` read the target once, and
//!   neither evaluate the right side nor write (no setter, no frozen-object TypeError) when the
//!   target is kept.
//! - **An assignment used as a value is the value assigned** (`_js_set` answers it; a walrus for a
//!   name), never a re-read of the target.
//!
//! TS's non-null `!` on a member target (`x[k]! += 1`, `o.k! = v`) is erased (`place`). A name
//! under `!` (`x! = v`) and every other target keep their refusals.

use oxc_ast::ast::*;
use oxc_span::GetSpan;

use super::{ATOM, Lowerer, Py, Ret, arith, big_bitwise, len_idx, pad, py_str, returned, strip};

/// An assignment target with TS's non-null `!` (and parentheses) erased from a member target.
pub(super) enum Place<'b, 'a> {
    Name(&'b IdentifierReference<'a>),
    Static(&'b StaticMemberExpression<'a>),
    Computed(&'b ComputedMemberExpression<'a>),
    Other,
}

/// The member under `!` and parentheses (`(x[k])!`, `x.k!!`), if the expression is one.
fn member_place<'b, 'a>(e: &'b Expression<'a>) -> Place<'b, 'a> {
    match e {
        Expression::ParenthesizedExpression(p) => member_place(&p.expression),
        Expression::TSNonNullExpression(n) => member_place(&n.expression),
        Expression::StaticMemberExpression(m) => Place::Static(m),
        Expression::ComputedMemberExpression(m) => Place::Computed(m),
        _ => Place::Other,
    }
}

pub(super) fn place<'b, 'a>(t: &'b AssignmentTarget<'a>) -> Place<'b, 'a> {
    match t {
        AssignmentTarget::AssignmentTargetIdentifier(id) => Place::Name(id),
        AssignmentTarget::StaticMemberExpression(m) => Place::Static(m),
        AssignmentTarget::ComputedMemberExpression(m) => Place::Computed(m),
        AssignmentTarget::TSNonNullExpression(n) => member_place(&n.expression),
        _ => Place::Other,
    }
}

pub(super) fn simple_place<'b, 'a>(t: &'b SimpleAssignmentTarget<'a>) -> Place<'b, 'a> {
    match t {
        SimpleAssignmentTarget::AssignmentTargetIdentifier(id) => Place::Name(id),
        SimpleAssignmentTarget::StaticMemberExpression(m) => Place::Static(m),
        SimpleAssignmentTarget::ComputedMemberExpression(m) => Place::Computed(m),
        SimpleAssignmentTarget::TSNonNullExpression(n) => member_place(&n.expression),
        _ => Place::Other,
    }
}

/// The binary operator of a compound assignment (`None` for `=` and the logical forms).
pub(super) fn compound_op(op: AssignmentOperator) -> Option<BinaryOperator> {
    use AssignmentOperator as A;
    use BinaryOperator as B;
    Some(match op {
        A::Addition => B::Addition,
        A::Subtraction => B::Subtraction,
        A::Multiplication => B::Multiplication,
        A::Division => B::Division,
        A::Remainder => B::Remainder,
        A::Exponential => B::Exponential,
        A::ShiftLeft => B::ShiftLeft,
        A::ShiftRight => B::ShiftRight,
        A::ShiftRightZeroFill => B::ShiftRightZeroFill,
        A::BitwiseOR => B::BitwiseOR,
        A::BitwiseXOR => B::BitwiseXOR,
        A::BitwiseAnd => B::BitwiseAnd,
        A::Assign | A::LogicalOr | A::LogicalAnd | A::LogicalNullish => return None,
    })
}

pub(super) fn is_logical(op: AssignmentOperator) -> bool {
    matches!(
        op,
        AssignmentOperator::LogicalNullish
            | AssignmentOperator::LogicalOr
            | AssignmentOperator::LogicalAnd
    )
}

/// The test under which a logical assignment writes, on the target's value `v`.
fn writes_when(op: AssignmentOperator, v: &str) -> String {
    match op {
        AssignmentOperator::LogicalNullish => format!("_js_is_nullish({v})"),
        AssignmentOperator::LogicalOr => format!("not _js_truthy({v})"),
        _ => format!("_js_truthy({v})"),
    }
}

/// `left <op> right` from lowered operands, for every binary operator a compound assignment has:
/// what `Lowerer::binary` writes for two operands that are not literals it folds.
pub(super) fn combine(op: BinaryOperator, left: Py, right: Py) -> Py {
    use BinaryOperator as Op;
    match op {
        Op::Exponential => {
            // `**`: Number::exponentiate (NaN, the infinities, -0 and a negative base as JS has
            // them) or two BigInts exactly (`_js_pow`).
            let optimistic = left.top || right.top;
            let value = Py {
                is_num: left.is_num && right.is_num,
                is_double: true,
                ..Py::atom(format!("_js_pow({}, {})", left.code, right.code))
            };
            if optimistic {
                value.with_fact(None)
            } else {
                value
            }
        }
        Op::ShiftLeft | Op::ShiftRight => {
            let (helper, big) = if op == Op::ShiftLeft {
                ("_js_shl", "_js_big_shl")
            } else {
                ("_js_sar", "_js_big_sar")
            };
            if !left.top
                && !right.top
                && let Some(big) = big_bitwise(big, &left, &right)
            {
                return big;
            }
            returned(Ret::Num, format!("{helper}({}, {})", left.code, right.code))
        }
        Op::BitwiseAnd | Op::BitwiseOR | Op::BitwiseXOR | Op::ShiftRightZeroFill => {
            let (helper, big) = match op {
                Op::BitwiseAnd => ("_js_band", "_js_big_and"),
                Op::BitwiseOR => ("_js_bor", "_js_big_or"),
                Op::BitwiseXOR => ("_js_bxor", "_js_big_xor"),
                _ => ("_js_ushr", "_js_big_ushr"),
            };
            if let Some(big) = big_bitwise(big, &left, &right) {
                return big;
            }
            let value = Py {
                is_int: true,
                ..returned(Ret::Num, format!("{helper}({}, {})", left.code, right.code))
            };
            if op == Op::ShiftRightZeroFill {
                len_idx(value)
            } else {
                value
            }
        }
        _ => arith(op, left, right),
    }
}

/// `target <op>= right` on a member (`o.k -= v`, `o[k] -= v`), whose current value `_js_get(..)` is
/// never a proven number. J105-OPX: a `-` takes `_js_sub` (ToNumeric of both sides, two BigInts
/// exactly, a mix JS's TypeError) where `combine` would write Python's own `-`, which raises
/// for a string, `null`, `undefined` or an array. Every other operator is `combine`'s.
fn combine_member(op: BinaryOperator, current: Py, right: Py) -> Py {
    if op != BinaryOperator::Subtraction || (current.is_num && right.is_num) {
        return combine(op, current, right);
    }
    let value = Py::atom(format!("_js_sub({}, {})", current.code, right.code));
    if current.top || right.top {
        value.with_fact(None)
    } else {
        value
    }
}

/// The receiver and the key of a member target, lowered, each with the code that reads it again
/// (itself for a name or a literal, else its temporary).
struct Held {
    object: String,
    object_again: String,
    key: String,
    key_again: String,
}

impl Lowerer<'_> {
    /// `o.k` / `o[k]` as an assignment target that is read before it is written: the receiver and
    /// the key evaluated once, in order. In a statement a temporary is a line before it (`lines`);
    /// in an expression (`lines` is `None`) a walrus, so `None` where a walrus cannot stand.
    fn hold_member(
        &mut self,
        object: &Expression<'_>,
        key: Option<&Expression<'_>>,
        static_key: &str,
        p: &str,
        mut lines: Option<&mut Vec<String>>,
    ) -> Option<Held> {
        let walrus = lines.is_none();
        if walrus && !self.walrus_ok() {
            return None;
        }
        let mut hold = |this: &mut Self, code: String, simple: bool| -> (String, String) {
            if simple {
                return (code.clone(), code);
            }
            match lines.as_deref_mut() {
                Some(lines) => {
                    this.tmp += 1;
                    let t = format!("_js_t{}", this.tmp);
                    lines.push(format!("{p}{t} = {code}"));
                    (t.clone(), t)
                }
                None => {
                    this.hot_tmp += 1;
                    let t = format!("_js_u{}", this.hot_tmp);
                    (format!("({t} := {code})"), t)
                }
            }
        };
        let simple_object = matches!(strip(object), Expression::Identifier(_));
        let lowered = self.expr(object);
        let (object, object_again) = hold(self, lowered.code, simple_object);
        let (key, key_again) = match key {
            None => {
                let k = py_str(static_key);
                (k.clone(), k)
            }
            Some(k) => {
                let simple = matches!(
                    strip(k),
                    Expression::Identifier(_)
                        | Expression::StringLiteral(_)
                        | Expression::NumericLiteral(_)
                );
                let lowered = self.expr(k);
                hold(self, lowered.code, simple)
            }
        };
        Some(Held {
            object,
            object_again,
            key,
            key_again,
        })
    }

    /// The member under a target: its receiver and its key (`None` for a static name), or `None`
    /// for a target these forms do not write (a name, `this.k`, an optional chain, a typed array's
    /// element, a private field). J105-EX1: `this[k]` is one.
    fn member_parts<'b, 'a>(
        &self,
        place: &Place<'b, 'a>,
    ) -> Option<(&'b Expression<'a>, Option<&'b Expression<'a>>, &'b str)> {
        match place {
            Place::Static(m) if !m.optional && !self.class_this(&m.object) => {
                Some((&m.object, None, m.property.name.as_str()))
            }
            // J105-EX1: `this[k]` is written as any receiver's element (`_js_put(self, k, ..)`).
            Place::Computed(m) if !m.optional && self.typed_array(&m.object).is_none() => {
                Some((&m.object, Some(&m.expression), ""))
            }
            _ => None,
        }
    }

    /// `o.k op= v` / `o[k] op= v` as a statement, any receiver and key: `_js_put(o, k, <o[k] op
    /// v>)`, the receiver and the key held when they are not names or literals. `false` for a
    /// target this does not write.
    pub(super) fn compound_member_stmt(
        &mut self,
        a: &AssignmentExpression<'_>,
        op: BinaryOperator,
        indent: usize,
        out: &mut Vec<String>,
    ) -> bool {
        let place = place(&a.left);
        let Some((object, key, name)) = self.member_parts(&place) else {
            return false;
        };
        let p = pad(indent);
        let held = self
            .hold_member(object, key, name, &p, Some(out))
            .expect("a statement holds in lines");
        let current = Py::atom(format!(
            "_js_get({}, {})",
            held.object_again, held.key_again
        ));
        let right = self.expr(&a.right);
        // J105-FX4: a property a Python caller reads as it stands (`o.v += x`).
        let value = combine_member(op, current, right);
        let value = self.f64_out(&a.right, value);
        let helper = self.write_helper("_js_put", a.span.start);
        out.push(format!(
            "{p}{helper}({}, {}, {})",
            held.object, held.key, value.code
        ));
        true
    }

    /// `x ??= v`, `x ||= v`, `x &&= v` as a statement: the target read once, and written (the right
    /// side evaluated) only under the test. A local name, `this.k`, or a member with any receiver
    /// and key; anything else is refused as the target it is.
    pub(super) fn logical_assign_stmt(
        &mut self,
        a: &AssignmentExpression<'_>,
        indent: usize,
        out: &mut Vec<String>,
    ) {
        let p = pad(indent);
        let q = pad(indent + 1);
        let place = place(&a.left);
        if let Place::Name(id) = place {
            let name = id.name.as_str();
            let target = self.local_target(name, id.span);
            let right = self.expr(&a.right);
            self.check_carried(name, &right);
            self.bind(name, right.fact());
            out.push(format!("{p}if {}:", writes_when(a.operator, &target.code)));
            out.push(format!("{q}{} = {}", target.code, right.code));
            return;
        }
        if let Place::Static(m) = place
            && self.class_this(&m.object)
        {
            let target = self.this_member(m.property.name.as_str(), m.span);
            // J105-FX4: a field a Python caller reads as it stands.
            let right = self.exit_expr(&a.right);
            out.push(format!("{p}if {}:", writes_when(a.operator, &target.code)));
            out.push(format!("{q}{} = {}", target.code, right.code));
            return;
        }
        // J105-EX1: a Float64Array element: read with `_js_ta_get`, stored converted.
        if let Some((py, key)) = self.typed_parts(&place) {
            let k = self
                .typed_key(key, &p, Some(out))
                .expect("a statement holds in lines");
            let current = format!("_js_ta_get({py}, {})", k.1);
            let right = self.expr(&a.right);
            out.push(format!("{p}if {}:", writes_when(a.operator, &current)));
            out.push(format!("{q}_js_ta_put({py}, {}, {})", k.0, right.code));
            return;
        }
        let Some((object, key, name)) = self.member_parts(&place) else {
            self.refuse(a.left.span(), "assignment target");
            return;
        };
        let held = self
            .hold_member(object, key, name, &p, Some(out))
            .expect("a statement holds in lines");
        let current = format!("_js_get({}, {})", held.object_again, held.key_again);
        // J105-FX4: a property a Python caller reads as it stands.
        let right = self.exit_expr(&a.right);
        out.push(format!("{p}if {}:", writes_when(a.operator, &current)));
        let helper = self.write_helper("_js_put", a.span.start);
        out.push(format!(
            "{q}{helper}({}, {}, {})",
            held.object, held.key, right.code
        ));
    }

    /// An assignment to a member used as a value (`f(out[k] = [])`, `a.x = b.y = v`,
    /// `(o[k] += 1)`, `(o.k ??= v)`): the value assigned, through `_js_set` (`_js_put` answering
    /// its value). `None` for a target this does not write, or where a walrus it needs cannot
    /// stand.
    pub(super) fn member_assign_expr(&mut self, a: &AssignmentExpression<'_>) -> Option<Py> {
        let place = place(&a.left);
        if let Place::Static(m) = place
            && !m.optional
            && matches!(strip(&m.object), Expression::ThisExpression(_))
            // J105-SY3: in a function's own `this` (an object-literal method or accessor, FM3)
            // the receiver is a value like any other: the general member path below.
            && self.class_ctx.is_some()
        {
            return self.this_assign_expr(a, m);
        }
        if let Some((py, key)) = self.typed_parts(&place) {
            return self.typed_assign_expr(a, py, key);
        }
        let (object, key, name) = self.member_parts(&place)?;
        let value_of = |code: String, of: Py| Py {
            code,
            prec: ATOM,
            pure: false,
            own: false,
            tuple: None,
            elem: None,
            returns: None,
            ..of
        };
        if a.operator == AssignmentOperator::Assign {
            // Evaluated as JS evaluates it: the receiver, the key, the value, then the write.
            let o = self.expr(object);
            let k = match key {
                Some(k) => self.expr(k).code,
                None => py_str(name),
            };
            // J105-FX4: a property a Python caller reads as it stands.
            let right = self.exit_expr(&a.right);
            let helper = self.write_helper("_js_set", a.span.start);
            let code = format!("{helper}({}, {k}, {})", o.code, right.code);
            return Some(value_of(code, right));
        }
        if !self.walrus_ok() {
            // J105-EX1: inside a callback, a lambda or a comprehension: the helper evaluates the
            // receiver and the key once (its arguments), reads, and calls the right side's thunk.
            let o = self.expr(object);
            let k = match key {
                Some(k) => self.expr(k).code,
                None => py_str(name),
            };
            return Some(self.member_with(a, o.code, k));
        }
        let held = self.hold_member(object, key, name, "", None)?;
        if let Some(op) = compound_op(a.operator) {
            let current = Py::atom(format!(
                "_js_get({}, {})",
                held.object_again, held.key_again
            ));
            let right = self.expr(&a.right);
            let value = combine_member(op, current, right);
            let value = self.f64_out(&a.right, value);
            let helper = self.write_helper("_js_set", a.span.start);
            let code = format!("{helper}({}, {}, {})", held.object, held.key, value.code);
            return Some(value_of(code, value));
        }
        // A logical form: the target's value read once (a walrus), the write under the test.
        self.hot_tmp += 1;
        let v = format!("_js_u{}", self.hot_tmp);
        let read = format!("({v} := _js_get({}, {}))", held.object, held.key);
        let right = self.exit_expr(&a.right);
        let helper = self.write_helper("_js_set", a.span.start);
        let write = format!(
            "{helper}({}, {}, {})",
            held.object_again, held.key_again, right.code
        );
        let code = match a.operator {
            AssignmentOperator::LogicalNullish => {
                format!("({v} if not _js_is_nullish({read}) else {write})")
            }
            AssignmentOperator::LogicalOr => format!("({v} if _js_truthy({read}) else {write})"),
            _ => format!("({write} if _js_truthy({read}) else {v})"),
        };
        Some(Py {
            code,
            prec: ATOM,
            pure: false,
            ..Py::default()
        })
    }

    /// J105-EX1: `this.k = v`, `this.k op= v` or `this.k ??= v` used as a value (`var d =
    /// this.d = new X()`, `f(this.n += 1)`), `k` a member the class declares (`this_member`):
    /// `_js_set(self, "k", ...)`, which writes as the statement does (a setter runs, a getter-only
    /// accessor is Node's TypeError) and answers the value assigned, never a re-read. A compound
    /// form reads `self.k` once, then the right side, then writes; a logical one reads it once (a
    /// walrus) and writes, the right side evaluated, only under its test. `None` (refused) where
    /// such a walrus cannot stand, and in a `[[python_args]]` class's own constructor, whose
    /// statement form writes through `_js_init_own`.
    fn this_assign_expr(
        &mut self,
        a: &AssignmentExpression<'_>,
        m: &StaticMemberExpression<'_>,
    ) -> Option<Py> {
        let name = m.property.name.as_str();
        if self.python_args_ctor && self.ctor.is_some_and(|(depth, _)| depth == self.rets.len()) {
            return None;
        }
        // The declared-member check and the receiver (`self`), each as the statement has them.
        let current = self.this_member(name, m.span);
        if self.class_ctx.is_none() {
            // `this` outside a class: one refusal (`this_member`'s), not a second for the receiver.
            return Some(current);
        }
        let object = self.expr(&m.object);
        let key = py_str(name);
        if is_logical(a.operator) && !self.walrus_ok() {
            return Some(self.member_with(a, object.code, key));
        }
        let value_of = |code: String, of: Py| Py {
            code,
            prec: ATOM,
            pure: false,
            own: false,
            tuple: None,
            elem: None,
            returns: None,
            ..of
        };
        // The write, as the statement writes a declared member (`self.k = v`, which runs a setter
        // or raises for a getter-only accessor as `_js_put` does): `setattr` answering the value
        // through a walrus, one builtin call; `_js_set` where no walrus can stand.
        // A getter-only accessor keeps `_js_put` (Node's TypeError), as the statement (J105-CM1).
        let walrus = self.walrus_ok()
            && object.code == "self"
            && !self
                .class_ctx
                .as_ref()
                .is_some_and(|class| class.getters.contains(name));
        let write = |this: &mut Self, value: &str| {
            if walrus {
                this.hot_tmp += 1;
                let t = format!("_js_u{}", this.hot_tmp);
                format!("(setattr(self, {key}, {t} := {value}) or {t})")
            } else {
                format!("_js_set({}, {key}, {value})", object.code)
            }
        };
        if a.operator == AssignmentOperator::Assign {
            // J105-FX4: a field a Python caller reads as it stands.
            let right = self.exit_expr(&a.right);
            let code = write(self, &right.code);
            return Some(value_of(code, right));
        }
        if let Some(op) = compound_op(a.operator) {
            let right = self.expr(&a.right);
            let value = combine_member(op, Py::atom(current.code), right);
            let value = self.f64_out(&a.right, value);
            let code = write(self, &value.code);
            return Some(value_of(code, value));
        }
        self.hot_tmp += 1;
        let v = format!("_js_u{}", self.hot_tmp);
        let read = format!("({v} := {})", current.code);
        let right = self.exit_expr(&a.right);
        let write = write(self, &right.code);
        let code = match a.operator {
            AssignmentOperator::LogicalNullish => {
                format!("({v} if not _js_is_nullish({read}) else {write})")
            }
            AssignmentOperator::LogicalOr => format!("({v} if _js_truthy({read}) else {write})"),
            _ => format!("({write} if _js_truthy({read}) else {v})"),
        };
        Some(Py {
            code,
            prec: ATOM,
            pure: false,
            ..Py::default()
        })
    }

    /// J105-EX1: a Float64Array element as a target (`ta[k]`): the array's Python name and the key.
    fn typed_parts<'b, 'a>(&self, place: &Place<'b, 'a>) -> Option<(String, &'b Expression<'a>)> {
        let Place::Computed(m) = place else {
            return None;
        };
        if m.optional {
            return None;
        }
        let name = self.typed_array(&m.object)?;
        Some((self.local_py(&name), &m.expression))
    }

    /// The key of a typed element target, evaluated once: `(first use, later uses)`; a name or a
    /// literal is read where it stands, anything else held (a line, or a walrus; `None` where a
    /// walrus cannot stand).
    fn typed_key(
        &mut self,
        key: &Expression<'_>,
        p: &str,
        lines: Option<&mut Vec<String>>,
    ) -> Option<(String, String)> {
        let simple = matches!(
            strip(key),
            Expression::Identifier(_)
                | Expression::StringLiteral(_)
                | Expression::NumericLiteral(_)
        );
        if lines.is_none() && !simple && !self.walrus_ok() {
            return None;
        }
        let k = self.expr(key);
        if simple {
            return Some((k.code.clone(), k.code));
        }
        Some(match lines {
            Some(lines) => {
                self.tmp += 1;
                let t = format!("_js_t{}", self.tmp);
                lines.push(format!("{p}{t} = {}", k.code));
                (t.clone(), t)
            }
            None => {
                self.hot_tmp += 1;
                let t = format!("_js_u{}", self.hot_tmp);
                (format!("({t} := {})", k.code), t)
            }
        })
    }

    /// J105-EX1: `ta[k] op= v` as a statement, `ta` a Float64Array: the element read
    /// (`_js_ta_get`: `undefined` past the end), combined, stored converted (`_js_ta_put`: nothing
    /// at an invalid index), the key evaluated once.
    pub(super) fn typed_compound_stmt(
        &mut self,
        a: &AssignmentExpression<'_>,
        key: &Expression<'_>,
        py: &str,
        op: BinaryOperator,
        indent: usize,
        out: &mut Vec<String>,
    ) {
        let p = pad(indent);
        let (k, again) = self
            .typed_key(key, &p, Some(out))
            .expect("a statement holds in lines");
        let current = Py::atom(format!("_js_ta_get({py}, {again})"));
        let right = self.expr(&a.right);
        let value = combine_member(op, current, right);
        out.push(format!("{p}_js_ta_put({py}, {k}, {})", value.code));
    }

    /// J105-EX1: `ta[k] = v`, `ta[k] op= v`, `ta[k] ??= v` used as a value, `ta` a Float64Array:
    /// `_js_ta_set` stores the converted number and answers the value assigned (`v` itself, as JS
    /// answers it, never the stored double).
    fn typed_assign_expr(
        &mut self,
        a: &AssignmentExpression<'_>,
        py: String,
        key: &Expression<'_>,
    ) -> Option<Py> {
        if a.operator == AssignmentOperator::Assign {
            let k = self.expr(key);
            // J105-FX4: the value assigned, int-when-exact as an assignment's value is.
            let right = self.exit_expr(&a.right);
            return Some(Py {
                pure: false,
                ..Py::atom(format!("_js_ta_set({py}, {}, {})", k.code, right.code))
            });
        }
        let (k, again) = self.typed_key(key, "", None)?;
        if let Some(op) = compound_op(a.operator) {
            let current = Py::atom(format!("_js_ta_get({py}, {again})"));
            let right = self.expr(&a.right);
            let value = combine_member(op, current, right);
            // J105-FX4: the element read is a float, so the sum may be an integral float.
            let value = if value.code.starts_with("_js_double_out(") {
                value
            } else {
                Py::atom(format!("_js_double_out({})", value.code))
            };
            return Some(Py {
                pure: false,
                ..Py::atom(format!("_js_ta_set({py}, {k}, {})", value.code))
            });
        }
        if !self.walrus_ok() {
            return None;
        }
        self.hot_tmp += 1;
        let v = format!("_js_u{}", self.hot_tmp);
        // J105-EXX (EXR B1): the element kept is the value, int-when-exact as the written one.
        let read = format!("({v} := _js_double_out(_js_ta_get({py}, {k})))");
        let right = self.exit_expr(&a.right);
        let write = format!("_js_ta_set({py}, {again}, {})", right.code);
        let code = match a.operator {
            AssignmentOperator::LogicalNullish => {
                format!("({v} if not _js_is_nullish({read}) else {write})")
            }
            AssignmentOperator::LogicalOr => format!("({v} if _js_truthy({read}) else {write})"),
            _ => format!("({write} if _js_truthy({read}) else {v})"),
        };
        Some(Py {
            pure: false,
            ..Py::atom(code)
        })
    }

    /// J105-EX1: a compound or logical member assignment used as a value where no walrus can
    /// stand (a callback, a lambda, a comprehension): `_js_update_with(o, k, lambda c: <c op v>)`
    /// or `_js_logical_with(o, k, "??", lambda: v)`. The receiver and the key are the helper's
    /// arguments (evaluated once, in order); it reads the member once, then calls the thunk (the
    /// right side, evaluated after the read as JS evaluates it; for a logical form only when it
    /// writes), writes with `_js_put` and answers the value assigned (or the member kept).
    fn member_with(&mut self, a: &AssignmentExpression<'_>, object: String, key: String) -> Py {
        self.open_thunk();
        let code = if let Some(op) = compound_op(a.operator) {
            self.tmp += 1;
            let c = format!("_js_c{}", self.tmp);
            let right = self.expr(&a.right);
            let value = combine_member(op, Py::atom(c.clone()), right);
            // J105-FX4: a property a Python caller reads as it stands.
            let value = self.f64_out(&a.right, value);
            let binds = self.lambda_binds();
            let params = std::iter::once(c)
                .chain(binds)
                .collect::<Vec<_>>()
                .join(", ");
            format!(
                "_js_update_with({object}, {key}, lambda {params}: {})",
                value.code
            )
        } else {
            let right = self.exit_expr(&a.right);
            let binds = self.lambda_binds();
            let lambda = if binds.is_empty() {
                "lambda".to_string()
            } else {
                format!("lambda {}", binds.join(", "))
            };
            let op = match a.operator {
                AssignmentOperator::LogicalNullish => "??",
                AssignmentOperator::LogicalOr => "||",
                _ => "&&",
            };
            format!(
                "_js_logical_with({object}, {key}, {}, {lambda}: {})",
                py_str(op),
                right.code
            )
        };
        Py {
            pure: false,
            ..Py::atom(code)
        }
    }
}

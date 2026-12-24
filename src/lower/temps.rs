//! J105-OP2: assignments whose target or value needs a temporary. `docs/compiler/subset.md`
//! (Expressions: assignment) has the table; the rules are JS's own evaluation order:
//!
//! - **The target is evaluated once, first.** `o[k] op= v` evaluates `o`, then `k`, then reads
//!   `o[k]`, then evaluates `v`, then writes. A receiver or a key that is not a plain name or a
//!   literal is held in a temporary (a line `_js_tN = ...` before a statement, a walrus
//!   `(_js_uN := ...)` inside an expression), so it runs once; a name or a literal is read where it
//!   stands, unless code that can rebind the name runs between its two reads (J105-LM5e, `rebound`): the
//!   key, or in a logical form the read of the member (a getter).
//! - **A compound operator is the binary operator's own row** (`Lowerer::compound`, J105-LM5e): the row
//!   the site of `target op v` would choose, written as that site writes it. No bare Python operator
//!   meets an operand that is not proven.
//! - **A logical assignment short-circuits**: `??=`, `||=` and `&&=` read the target once, and
//!   neither evaluate the right side nor write (no setter, no frozen-object TypeError) when the
//!   target is kept.
//!   J105-LM5e: it is the site of `target ?? v`. For the core's row the test and the write are the text
//!   here (`writes_when`, `kept_or`; the test of `||=` and `&&=` is the `op:truthy` row's, J105-LMX1); another row's helper is given the target's value and a function of no
//!   arguments that writes the target and answers `v`, so it writes only if the helper calls it.
//! - **An assignment used as a value is the value assigned** (`_js_set` answers it; a walrus for a
//!   name), never a re-read of the target.
//!
//! TS's non-null `!` on a member target (`x[k]! += 1`, `o.k! = v`) is erased (`place`). A name
//! under `!` (`x! = v`) and every other target keep their refusals.

use oxc_ast::ast::*;
use oxc_span::GetSpan;

use super::{ATOM, Lowerer, NOT, OR, Py, TERNARY, has_assign, pad, py_str, rows, strip};
use crate::dictionary::{self, Meaning, Status};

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

/// The right side of a logical assignment (`Lowerer::logical_right`).
pub(super) struct LogicalRight {
    pub(super) value: Py,
    /// A row that is not the core's, and the names its function binds; `None`: the core's text.
    pub(super) by: Option<(&'static Meaning, Vec<String>)>,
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
    /// J105-LM5e: the right side of `target ??= v` (`&&=`, `||=`), lowered, and the row of `target ?? v`, `current` the
    /// target's value (`exit`: as `exit_expr` lowers it). The right side is a function of its own only for a row that is
    /// not the core's; one that assigns or awaits is no function, so such a row refuses it, as `logical` does.
    pub(super) fn logical_right(
        &mut self,
        a: &AssignmentExpression<'_>,
        current: &Py,
        exit: bool,
    ) -> LogicalRight {
        let (js, core) = match a.operator {
            AssignmentOperator::LogicalNullish => ("??", "_js_coalesce"),
            AssignmentOperator::LogicalOr => ("||", "_js_or"),
            _ => ("&&", "_js_and"),
        };
        let is_core = |row: &Meaning| row.status == Status::Verified && row.helper() == core;
        let inline = dictionary::active()
            .rows_of(&format!("op:{js}"))
            .all(is_core)
            || self.stays_inline(&a.right);
        if !inline {
            self.open_thunk();
        }
        let value = if exit {
            self.exit_expr(&a.right)
        } else {
            self.expr(&a.right)
        };
        let binds = if inline {
            Vec::new()
        } else {
            self.lambda_binds()
        };
        let operands = [(current, None), (&value, Some(&a.right))];
        let by = match self.pick_op(js, &operands, a.span) {
            rows::OpPick::None => {
                self.refuse(a.span, format!("operator {js}"));
                None
            }
            rows::OpPick::Base(row) | rows::OpPick::Row(row) if is_core(row) => None,
            rows::OpPick::Base(row) | rows::OpPick::Row(row) => {
                if row.status == Status::Refuse {
                    self.write_op(row, Vec::new(), a.span);
                    None
                } else if inline {
                    let construct = format!(
                        "operator {js}= by row {} (its right side assigns or awaits, so it is no function)",
                        row.id
                    );
                    self.refuse(a.span, construct);
                    None
                } else {
                    Some((row, binds))
                }
            }
        };
        LogicalRight { value, by }
    }

    /// The test under which the logical assignment `a` writes, on the target's value `v`; `current` is what is known of
    /// it. J105-LMX1: ToBoolean is the `op:truthy` row's.
    pub(super) fn writes_when(
        &mut self,
        a: &AssignmentExpression<'_>,
        current: &Py,
        v: &str,
    ) -> String {
        match a.operator {
            AssignmentOperator::LogicalNullish => format!("_js_is_nullish({v})"),
            AssignmentOperator::LogicalOr => {
                format!("not {}", self.target_test(a, current, v, NOT))
            }
            _ => self.target_test(a, current, v, TERNARY),
        }
    }

    /// The value of a logical assignment by the core's row of its operator: the target's value `v` where it is kept,
    /// else `write`, which answers the value written; `read` is what is tested (it binds `v`, or is `v`).
    pub(super) fn kept_or(
        &mut self,
        a: &AssignmentExpression<'_>,
        current: &Py,
        v: &str,
        read: &str,
        write: &str,
    ) -> String {
        match a.operator {
            AssignmentOperator::LogicalNullish => {
                format!("({v} if not _js_is_nullish({read}) else {write})")
            }
            AssignmentOperator::LogicalOr => {
                format!(
                    "({v} if {} else {write})",
                    self.target_test(a, current, read, OR)
                )
            }
            _ => format!(
                "({write} if {} else {v})",
                self.target_test(a, current, read, OR)
            ),
        }
    }

    /// The target of `||=` or `&&=` tested: the text `read` by the row of `op:truthy` that `current` chooses.
    fn target_test(
        &mut self,
        a: &AssignmentExpression<'_>,
        current: &Py,
        read: &str,
        prec: u8,
    ) -> String {
        match self.truth_row(current, None, a.left.span()) {
            None => format!("_js_truthy({read})"),
            Some(row) => {
                let held = Py {
                    code: read.to_string(),
                    ..current.clone()
                };
                self.write_op(row, vec![held], a.left.span()).at(prec)
            }
        }
    }

    /// J105-LM5e: a logical assignment by a row that is not the core's: its helper, given the target's value and the
    /// function that writes the target (`write` answers the value written).
    pub(super) fn logical_by(
        &mut self,
        (row, binds): (&'static Meaning, Vec<String>),
        current: &str,
        write: &str,
        a: &AssignmentExpression<'_>,
    ) -> Py {
        let thunk = if binds.is_empty() {
            format!("lambda: {write}")
        } else {
            format!("lambda {}: {write}", binds.join(", "))
        };
        let operands = vec![Py::atom(current), Py::atom(thunk)];
        Py {
            pure: false,
            ..self.write_op(row, operands, a.span)
        }
    }

    /// `compound` on a member (`o.k -= v`, `o[k] -= v`). J105-OPX: the difference with a current value that is
    /// not a proven number carries no facts.
    fn compound_member(
        &mut self,
        op: BinaryOperator,
        current: Py,
        right: Py,
        a: &AssignmentExpression<'_>,
    ) -> Py {
        let plain = op == BinaryOperator::Subtraction && !(current.is_num && right.is_num);
        let value = self.compound(op, current, right, a);
        if !plain {
            return value;
        }
        let bare = Py::new(value.code, value.prec);
        if value.top {
            bare.with_fact(None)
        } else {
            bare
        }
    }

    /// J105-LM5e: `e` is a name that may be bound to another value by code that runs after it is read: `then`, evaluated
    /// next, assigns it, or a nested function does (`Assume::closure_writes`), which any call or getter may run.
    /// J105-LMX1: so may an import whose module assigns it (`live_reads`: read through that module at every read).
    pub(super) fn rebound(&self, e: &Expression<'_>, then: Option<&Expression<'_>>) -> bool {
        let Expression::Identifier(id) = strip(e) else {
            return false;
        };
        let name = id.name.as_str();
        if self.live_reads.contains(name) && self.scope_of(name, id.span.start).is_none() {
            return true;
        }
        let Some(key) = self.write_key(name) else {
            return false;
        };
        self.assume.closure_writes.contains(&key)
            || then.is_some_and(|e| {
                let span = e.span();
                has_assign(e)
                    && self
                        .assume
                        .assign_spans
                        .get(&key)
                        .is_some_and(|at| at.range(span.start..span.end).next().is_some())
            })
    }

    /// `o.k` / `o[k]` as an assignment target that is read before it is written: the receiver and
    /// the key evaluated once, in order. In a statement a temporary is a line before it (`lines`);
    /// in an expression (`lines` is `None`) a walrus, so `None` where a walrus cannot stand. `logical`: the member is
    /// read before the receiver and the key are, a second time, by the write.
    fn hold_member(
        &mut self,
        object: &Expression<'_>,
        key: Option<&Expression<'_>>,
        static_key: &str,
        logical: bool,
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
        let simple = |e: &Expression<'_>| {
            matches!(
                strip(e),
                Expression::Identifier(_)
                    | Expression::StringLiteral(_)
                    | Expression::NumericLiteral(_)
            )
        };
        let then = key.filter(|k| !simple(k));
        let simple_object = matches!(strip(object), Expression::Identifier(_))
            && !((logical || then.is_some()) && self.rebound(object, then));
        let lowered = self.expr(object);
        let (object, object_again) = hold(self, lowered.code, simple_object);
        let (key, key_again) = match key {
            None => {
                let k = py_str(static_key);
                (k.clone(), k)
            }
            Some(k) => {
                let simple = simple(k) && !(logical && self.rebound(k, None));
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
            .hold_member(object, key, name, is_logical(a.operator), &p, Some(out))
            .expect("a statement holds in lines");
        let current = Py::atom(format!(
            "_js_get({}, {})",
            held.object_again, held.key_again
        ));
        let right = self.expr(&a.right);
        // J105-FX4: a property a Python caller reads as it stands (`o.v += x`).
        let value = self.compound_member(op, current, right, a);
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
            if let Some(check) = self.early_check(name, id.span.start) {
                out.push(format!("{p}{check}"));
            }
            let LogicalRight { value: right, by } = self.logical_right(a, &target, false);
            if let Some(by) = by {
                // The name takes the helper's answer: its own value where it is kept.
                let value = self.logical_by(by, &target.code, &right.code, a);
                self.check_carried(name, &value);
                self.bind(name, value.fact());
                out.push(format!("{p}{} = {}", target.code, value.code));
                return;
            }
            self.check_carried(name, &right);
            self.bind(name, right.fact());
            out.push(format!(
                "{p}if {}:",
                self.writes_when(a, &target, &target.code)
            ));
            out.push(format!("{q}{} = {}", target.code, right.code));
            return;
        }
        if let Place::Static(m) = place
            && self.class_this(&m.object)
        {
            let target = self.this_member(m.property.name.as_str(), m.span);
            // J105-FX4: a field a Python caller reads as it stands.
            let LogicalRight { value: right, by } = self.logical_right(a, &target, true);
            if let Some(by) = by {
                let key = py_str(m.property.name.as_str());
                let write = format!("_js_set(self, {key}, {})", right.code);
                let value = self.logical_by(by, &target.code, &write, a);
                out.push(format!("{p}{}", value.code));
                return;
            }
            out.push(format!(
                "{p}if {}:",
                self.writes_when(a, &target, &target.code)
            ));
            out.push(format!("{q}{} = {}", target.code, right.code));
            return;
        }
        // J105-EX1: a Float64Array element: read with `_js_ta_get`, stored converted.
        if let Some((py, key)) = self.typed_parts(&place) {
            let k = self
                .typed_key(key, &p, Some(out))
                .expect("a statement holds in lines");
            let current = format!("_js_ta_get({py}, {})", k.1);
            let read = Py::atom(current.as_str());
            let LogicalRight { value: right, by } = self.logical_right(a, &read, false);
            if let Some(by) = by {
                let write = format!("_js_ta_set({py}, {}, {})", k.0, right.code);
                let value = self.logical_by(by, &current, &write, a);
                out.push(format!("{p}{}", value.code));
                return;
            }
            out.push(format!("{p}if {}:", self.writes_when(a, &read, &current)));
            out.push(format!("{q}_js_ta_put({py}, {}, {})", k.0, right.code));
            return;
        }
        let Some((object, key, name)) = self.member_parts(&place) else {
            self.refuse(a.left.span(), "assignment target");
            return;
        };
        let held = self
            .hold_member(object, key, name, is_logical(a.operator), &p, Some(out))
            .expect("a statement holds in lines");
        let current = format!("_js_get({}, {})", held.object_again, held.key_again);
        // J105-FX4: a property a Python caller reads as it stands.
        let read = Py::atom(current.as_str());
        let LogicalRight { value: right, by } = self.logical_right(a, &read, true);
        if let Some(by) = by {
            let helper = self.write_helper("_js_set", a.span.start);
            let write = format!("{helper}({}, {}, {})", held.object, held.key, right.code);
            let value = self.logical_by(by, &current, &write, a);
            out.push(format!("{p}{}", value.code));
            return;
        }
        out.push(format!("{p}if {}:", self.writes_when(a, &read, &current)));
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
        let held = self.hold_member(object, key, name, is_logical(a.operator), "", None)?;
        if let Some(op) = compound_op(a.operator) {
            let current = Py::atom(format!(
                "_js_get({}, {})",
                held.object_again, held.key_again
            ));
            let right = self.expr(&a.right);
            let value = self.compound_member(op, current, right, a);
            let value = self.f64_out(&a.right, value);
            let helper = self.write_helper("_js_set", a.span.start);
            let code = format!("{helper}({}, {}, {})", held.object, held.key, value.code);
            return Some(value_of(code, value));
        }
        // A logical form: the target's value read once (a walrus), the write under the test.
        let current = format!("_js_get({}, {})", held.object, held.key);
        self.hot_tmp += 1;
        let v = format!("_js_u{}", self.hot_tmp);
        let read = format!("({v} := {current})");
        let value = Py::atom(current.as_str());
        let LogicalRight { value: right, by } = self.logical_right(a, &value, true);
        let helper = self.write_helper("_js_set", a.span.start);
        let write = format!(
            "{helper}({}, {}, {})",
            held.object_again, held.key_again, right.code
        );
        if let Some(by) = by {
            return Some(self.logical_by(by, &current, &write, a));
        }
        let code = self.kept_or(a, &value, &v, &read, &write);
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
            let value = self.compound_member(op, Py::atom(current.code), right, a);
            let value = self.f64_out(&a.right, value);
            let code = write(self, &value.code);
            return Some(value_of(code, value));
        }
        self.hot_tmp += 1;
        let v = format!("_js_u{}", self.hot_tmp);
        let read = format!("({v} := {})", current.code);
        let LogicalRight { value: right, by } = self.logical_right(a, &current, true);
        if let Some(by) = by {
            let write = format!("_js_set({}, {key}, {})", object.code, right.code);
            return Some(self.logical_by(by, &current.code, &write, a));
        }
        let write = write(self, &right.code);
        let code = self.kept_or(a, &current, &v, &read, &write);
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
        let value = self.compound_member(op, current, right, a);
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
            let value = self.compound_member(op, current, right, a);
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
        let current = format!("_js_double_out(_js_ta_get({py}, {k}))");
        let read = format!("({v} := {current})");
        let value = Py::atom(current.as_str());
        let LogicalRight { value: right, by } = self.logical_right(a, &value, true);
        let write = format!("_js_ta_set({py}, {again}, {})", right.code);
        if let Some(by) = by {
            return Some(self.logical_by(by, &current, &write, a));
        }
        let code = self.kept_or(a, &value, &v, &read, &write);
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
        if is_logical(a.operator) {
            return self.member_logical_with(a, object, key);
        }
        self.open_thunk();
        let code = {
            let op = compound_op(a.operator).expect("compound operator");
            self.tmp += 1;
            let c = format!("_js_c{}", self.tmp);
            let right = self.expr(&a.right);
            let value = self.compound_member(op, Py::atom(c.clone()), right, a);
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
        };
        Py {
            pure: false,
            ..Py::atom(code)
        }
    }

    /// `member_with` of a logical form. J105-LM5e: by the core's row, `_js_logical_with`; by another, its helper, the
    /// receiver and the key held as the parameters of a lambda called at once.
    fn member_logical_with(
        &mut self,
        a: &AssignmentExpression<'_>,
        object: String,
        key: String,
    ) -> Py {
        self.open_thunk();
        let read = Py::atom("");
        let LogicalRight { value: right, by } = self.logical_right(a, &read, true);
        let mut binds = self.lambda_binds();
        let lambda = |binds: &[String]| {
            if binds.is_empty() {
                "lambda".to_string()
            } else {
                format!("lambda {}", binds.join(", "))
            }
        };
        let code = if let Some(by) = by {
            self.tmp += 2;
            let (o, k) = (
                format!("_js_c{}", self.tmp - 1),
                format!("_js_c{}", self.tmp),
            );
            let current = format!("_js_get({o}, {k})");
            let helper = self.write_helper("_js_set", a.span.start);
            let write = format!("{helper}({o}, {k}, {})", right.code);
            for bind in &by.1 {
                if !binds.contains(bind) {
                    binds.push(bind.clone());
                }
            }
            let value = self.logical_by(by, &current, &write, a);
            let params: Vec<String> = [o, k].into_iter().chain(binds).collect();
            format!("({}: {})({object}, {key})", lambda(&params), value.code)
        } else if let Some(row) = (a.operator != AssignmentOperator::LogicalNullish)
            .then(|| self.truth_row(&read, None, a.left.span()))
            .flatten()
        {
            // J105-LMX1: the helper tests the member itself, by the core's row.
            let construct = format!(
                "operator {} (its test is the row {}, which cannot be written inline here)",
                a.operator.as_str(),
                row.id
            );
            return self.refuse(a.span, construct);
        } else {
            let op = match a.operator {
                AssignmentOperator::LogicalNullish => "??",
                AssignmentOperator::LogicalOr => "||",
                _ => "&&",
            };
            format!(
                "_js_logical_with({object}, {key}, {}, {}: {})",
                py_str(op),
                lambda(&binds),
                right.code
            )
        };
        Py {
            pure: false,
            ..Py::atom(code)
        }
    }
}

//! J105-MYC2: an operand mypyc reads too late. Python evaluates `a + (a := 2)` and `f((yield x), (yield y))` left
//! to right and holds the left value; mypyc keeps no copy of a local's register, nor of what a `yield` in a
//! generator answered, so the later operand overwrites it (`4` for `3`, `y`'s value twice). A conditional
//! expression has a register of its own, and CPython drops the constant test: `(a if True else None)` is the
//! same bytecode as `a` (`tests/myc2_compiled_values.rs` holds both premises).

use super::{ATOM, Lowerer, Py, is_name, strip};
use oxc_ast::ast::{
    Argument, ArrayExpressionElement, AssignmentExpression, AssignmentOperator, AssignmentTarget,
    ChainElement, Expression, MemberExpression, ObjectPropertyKind, SimpleAssignmentTarget,
};
use oxc_span::{GetSpan, Span};

impl Lowerer<'_> {
    /// Note the operands of `e` that a later operand of `e` overwrites in a compiled module.
    pub(super) fn note_late(&mut self, e: &Expression<'_>) {
        // `&&`, `||`, `??` and `?:` test their first operand before another runs.
        if matches!(
            e,
            Expression::LogicalExpression(_) | Expression::ConditionalExpression(_)
        ) {
            return;
        }
        let mut operands = operands(e);
        // The first operand comes after none, and is the deep one of a chain (`a + b + c`).
        let mut later: Vec<&Expression<'_>> = Vec::new();
        while let Some(operand) = operands.pop() {
            let held = match answer(operand) {
                Expression::Identifier(id) => {
                    self.is_scoped(id.name.as_str()) && later.iter().any(|e| writes(e, &id.name))
                }
                Expression::AwaitExpression(_) | Expression::YieldExpression(_) => {
                    later.iter().any(|e| awaits(e))
                }
                _ => false,
            };
            if held {
                self.held.insert(operand.span());
            }
            if !operands.is_empty() && has_effect(operand) {
                later.push(operand);
            }
        }
    }

    /// `value`, the lowering of the operand at `span`, in a register of its own where it is held.
    pub(super) fn in_register(&self, span: Span, value: Py) -> Py {
        if self.held.contains(&span)
            && (is_name(&value.code) || ["(yield ", ":= "].iter().any(|s| value.code.contains(s)))
        {
            return registered(value);
        }
        value
    }
}

/// The read of its target that `x += e` begins with, held where `e` assigns `x`.
pub(super) fn target_in_register(current: Py, a: &AssignmentExpression<'_>) -> Py {
    match &a.left {
        AssignmentTarget::AssignmentTargetIdentifier(id)
            if is_name(&current.code) && writes(&a.right, &id.name) =>
        {
            registered(current)
        }
        _ => current,
    }
}

const HELD: &str = " if True else None)";

/// The name `code` reads, held or not.
pub(super) fn held_name(code: &str) -> Option<&str> {
    let name = code
        .strip_prefix('(')
        .and_then(|c| c.strip_suffix(HELD))
        .unwrap_or(code);
    is_name(name).then_some(name)
}

fn registered(value: Py) -> Py {
    Py {
        code: format!("({}{HELD}", value.code),
        prec: ATOM,
        ..value
    }
}

/// The expression whose register `e` answers from: an assignment's is its right side's.
fn answer<'b, 'a>(e: &'b Expression<'a>) -> &'b Expression<'a> {
    match strip(e) {
        Expression::AssignmentExpression(a) if a.operator == AssignmentOperator::Assign => {
            answer(&a.right)
        }
        other => other,
    }
}

/// The operands `e` evaluates, in order, each without its parentheses and casts. A nested function runs later.
fn operands<'b, 'a>(e: &'b Expression<'a>) -> Vec<&'b Expression<'a>> {
    fn arguments<'b, 'a>(args: &'b [Argument<'a>], out: &mut Vec<&'b Expression<'a>>) {
        out.extend(args.iter().filter_map(|a| match a {
            Argument::SpreadElement(s) => Some(&s.argument),
            other => other.as_expression(),
        }));
    }
    fn member<'b, 'a>(m: &'b MemberExpression<'a>, out: &mut Vec<&'b Expression<'a>>) {
        out.push(m.object());
        if let MemberExpression::ComputedMemberExpression(c) = m {
            out.push(&c.expression);
        }
    }
    // `a.m(x)` hands `a` to the call.
    fn callee<'b, 'a>(c: &'b Expression<'a>, out: &mut Vec<&'b Expression<'a>>) {
        match strip(c).as_member_expression() {
            Some(m) => member(m, out),
            None => out.push(c),
        }
    }
    let mut out = Vec::new();
    let e = strip(e);
    if let Some(m) = e.as_member_expression() {
        member(m, &mut out);
    }
    match e {
        Expression::BinaryExpression(b) => out.extend([&b.left, &b.right]),
        Expression::LogicalExpression(l) => out.extend([&l.left, &l.right]),
        Expression::ConditionalExpression(c) => {
            out.extend([&c.test, &c.consequent, &c.alternate]);
        }
        Expression::UnaryExpression(u) => out.push(&u.argument),
        Expression::AwaitExpression(a) => out.push(&a.argument),
        Expression::YieldExpression(y) => out.extend(&y.argument),
        Expression::SequenceExpression(s) => out.extend(&s.expressions),
        Expression::TemplateLiteral(t) => out.extend(&t.expressions),
        Expression::CallExpression(c) => {
            callee(&c.callee, &mut out);
            arguments(&c.arguments, &mut out);
        }
        Expression::NewExpression(n) => {
            callee(&n.callee, &mut out);
            arguments(&n.arguments, &mut out);
        }
        Expression::ChainExpression(c) => match &c.expression {
            ChainElement::CallExpression(c) => {
                callee(&c.callee, &mut out);
                arguments(&c.arguments, &mut out);
            }
            chain => {
                if let Some(m) = chain.as_member_expression() {
                    member(m, &mut out);
                }
            }
        },
        Expression::ArrayExpression(a) => out.extend(a.elements.iter().filter_map(|e| match e {
            ArrayExpressionElement::SpreadElement(s) => Some(&s.argument),
            other => other.as_expression(),
        })),
        Expression::ObjectExpression(o) => {
            for p in &o.properties {
                match p {
                    ObjectPropertyKind::ObjectProperty(p) => {
                        out.extend(p.key.as_expression().filter(|_| p.computed));
                        out.push(&p.value);
                    }
                    ObjectPropertyKind::SpreadProperty(s) => out.push(&s.argument),
                }
            }
        }
        Expression::AssignmentExpression(a) => {
            if let Some(m) = a.left.as_member_expression() {
                member(m, &mut out);
            }
            out.push(&a.right);
        }
        Expression::UpdateExpression(u) => {
            if let Some(m) = u.argument.as_member_expression() {
                member(m, &mut out);
            }
        }
        _ => {}
    }
    out.into_iter().map(strip).collect()
}

fn has_effect(e: &Expression<'_>) -> bool {
    !matches!(
        e,
        Expression::Identifier(_)
            | Expression::NumericLiteral(_)
            | Expression::StringLiteral(_)
            | Expression::BooleanLiteral(_)
            | Expression::NullLiteral(_)
    )
}

/// `e` assigns the binding `name` as it is evaluated.
fn writes(e: &Expression<'_>, name: &str) -> bool {
    let target = match strip(e) {
        Expression::AssignmentExpression(a) => match &a.left {
            AssignmentTarget::AssignmentTargetIdentifier(id) => Some(id.name.as_str()),
            _ => None,
        },
        Expression::UpdateExpression(u) => match &u.argument {
            SimpleAssignmentTarget::AssignmentTargetIdentifier(id) => Some(id.name.as_str()),
            _ => None,
        },
        _ => None,
    };
    target == Some(name) || operands(e).into_iter().any(|e| writes(e, name))
}

/// `e` waits as it is evaluated.
fn awaits(e: &Expression<'_>) -> bool {
    matches!(
        strip(e),
        Expression::AwaitExpression(_) | Expression::YieldExpression(_)
    ) || operands(e).into_iter().any(awaits)
}

//! J105-OP2: assignments whose target or value needs a temporary (`docs/compiler/subset.md`,
//! Expressions: assignment).
//!
//! TS's non-null `!` on a member target (`x[k]! += 1`, `o.k! = v`, `x[k]!++`) is erased (`place`).
//! A name under `!` (`x! = v`) and every other target keep their refusals.

use oxc_ast::ast::*;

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

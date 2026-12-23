//! J105-G1C (row 1, docs/compiler/object-model.md 2.3, rule P.3): a reflective builtin reached
//! through a value.
//!
//! lodash-es reads `var func = getNative(Object, 'defineProperty'); func({}, '', {});`: the
//! `Object` value goes into a function and `Object.defineProperty` comes back out of it, so the
//! call `func(...)` is a reflective write the lowering never sees as one, and its receiver `{}`
//! is a literal no rule P promoted. Rule R then meets a non-default descriptor on a `dict` and
//! stops loudly. Once the host `Object` or `Reflect` is read as a value that goes anywhere (passed,
//! bound, stored, returned), any call of the unit may be `defineProperty`, `defineProperties`,
//! `setPrototypeOf`, `seal` or `preventExtensions` on any object, which is exactly rule P.3's
//! premise (a reflective write whose receiver is not followed): the unit promotes every object
//! literal, noted as one `Recv::Unfollowed` site per read, named in `Plan::causes`.
//!
//! A read that is an operand of `==` / `===` / `!=` / `!==` (`global.Object === Object`,
//! `x.constructor !== Object`) or of `typeof` hands the value to nothing and notes nothing;
//! `x instanceof Object` and `Object.m(...)` never reach the value read. bantamkit and
//! ex-workflow read neither name as a value, so their output does not change by one byte.

use oxc_ast::ast::{BinaryExpression, Expression, UnaryExpression, UnaryOperator};
use oxc_span::Span;

use super::{Lowerer, strip};

/// The host globals through whose value a reflective write can be reached.
const REFLECTIVE: &[&str] = &["Object", "Reflect"];

impl Lowerer<'_> {
    /// `binary()`'s hook: an `Object` / `Reflect` operand of an equality is only compared.
    pub(super) fn note_compared_builtins(&mut self, b: &BinaryExpression<'_>) {
        if !b.operator.is_equality() {
            return;
        }
        for side in [&b.left, &b.right] {
            if let Expression::Identifier(id) = strip(side)
                && REFLECTIVE.contains(&id.name.as_str())
            {
                self.reflect_binds.compared.insert(id.span.start);
            }
        }
    }

    /// `unary()`'s hook: `typeof Object` reads the value only to name its type.
    pub(super) fn note_typeof_builtin(&mut self, u: &UnaryExpression<'_>) {
        if u.operator == UnaryOperator::Typeof
            && let Expression::Identifier(id) = strip(&u.argument)
            && REFLECTIVE.contains(&id.name.as_str())
        {
            self.reflect_binds.compared.insert(id.span.start);
        }
    }

    /// The identifier arm's hook, after the global's value row was picked: `name` read as a value
    /// at `span` puts the unit on rule P.3 unless it is only compared.
    pub(super) fn note_reflective_value(&mut self, name: &str, span: Span) {
        if REFLECTIVE.contains(&name) && !self.reflect_binds.compared.contains(&span.start) {
            let recv = crate::reflect::Recv::Unfollowed(format!("{name} read as a value"));
            self.note_site(recv, span);
        }
    }
}

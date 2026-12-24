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
//! literal that can reach one, noted as one `Recv::Value` site per read, named in `Plan::causes`.
//! J105-G1CXa: `reflect::plan` drops a site whose value goes nowhere (`var R = typeof Reflect ===
//! 'object' ? Reflect : null`, then only `R.apply`), as `reflect_flow.rs` follows it.
//!
//! A read that is an operand of `==` / `===` / `!=` / `!==` (`global.Object === Object`,
//! `x.constructor !== Object`) or of `typeof` hands the value to nothing and notes nothing;
//! `x instanceof Object` and `Object.m(...)` never reach the value read. A module that reads
//! neither name as a value keeps its output byte for byte.
//!
//! Row 5 (events `event-names-order-and-symbols`): `events[type] = listener` stores a listener under
//! a symbol its caller made, on an `Object.create(null)` the module keeps in `this._events`. A key
//! the lowering cannot prove a string or a number may be a symbol, which a `dict` cannot hold (rule
//! R stops loudly). In a unit one of whose modules names `Symbol`, such a write is a site of rule P
//! like `o[sym] = v` (`reflect::Binds::keyed`): its receiver's literals are promoted (P.2), or every
//! literal of the unit that can reach it when it is not followed (P.3). A unit that names no `Symbol` cannot make one,
//! so its writes note nothing.

use oxc_ast::ast::{
    BinaryExpression, ComputedMemberExpression, Expression, UnaryExpression, UnaryOperator,
};
use oxc_span::Span;

use super::{Lowerer, ident_refs, strip};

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
        if let Some(name) = REFLECTIVE.iter().find(|r| **r == name)
            && !self.reflect_binds.compared.contains(&span.start)
        {
            self.note_site(crate::reflect::Recv::Value(name), span);
        }
    }

    /// `program()`'s hook: whether the module names `Symbol` at all (an identifier, not a word in
    /// a string or comment): it may then make a symbol that a write elsewhere uses as a key.
    pub(super) fn note_makes_symbols(&mut self) {
        self.reflect_binds.makes_symbols = !ident_refs(self.src, "Symbol").is_empty();
        // J105-G1C row 2: an object of this module may have its own `[Symbol.toPrimitive]` (or be
        // `Symbol.prototype`), which must not answer `o.toString()`: the call reads `toString`.
        self.null_proto_text |= self.reflect_binds.makes_symbols;
    }

    /// `note_keyed_write`'s hook: `o[k] = v` with a key not proven a string or a number.
    pub(super) fn note_maybe_symbol_key(
        &mut self,
        m: &ComputedMemberExpression<'_>,
        span: Span,
        assigned: bool,
    ) {
        let proven = match strip(&m.expression) {
            Expression::StringLiteral(_) | Expression::NumericLiteral(_) => true,
            Expression::TemplateLiteral(t) => t.expressions.is_empty(),
            e @ Expression::Identifier(_) => {
                let key = self.peek(e);
                key.is_str || key.is_num
            }
            _ => false,
        };
        if !proven {
            let recv = self.reflect_recv(&m.object);
            let (line, col) = crate::line_col(self.src, span.start);
            let sites = if assigned {
                &mut self.reflect_binds.keyed
            } else {
                &mut self.reflect_binds.updates
            };
            sites.push(crate::reflect::Site {
                recv,
                span,
                at: format!("{line}:{col}"),
            });
        }
    }
}

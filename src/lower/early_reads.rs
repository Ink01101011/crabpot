//! J105-G1IN: which names a parameter default reads while it is evaluated.
//!
//! JS binds parameters left to right, so a default that reads its own parameter or a later one is a
//! ReferenceError: the lowering refuses it (`param_defaults`). A name read only inside a function the
//! default stores (`o = { f: () => b }, b = 2`) is read when that function is called. That is after
//! `b` is bound if nothing between the two runs code: the literal hands the function to no one, and
//! the defaults up to `b`'s are inert.

use super::*;

impl Lowerer<'_> {
    /// The default `init` of `params.items[at]` may read `name`, a binding of that parameter or of a
    /// later one, before it is bound.
    pub(super) fn reads_early(
        &self,
        params: &FormalParameters<'_>,
        at: usize,
        init: &Expression<'_>,
        name: &str,
    ) -> bool {
        let text = self.text(init.span());
        if !reads_ident(text, name) {
            return false;
        }
        let binds = |p: &FormalParameter<'_>| {
            let mut names = Vec::new();
            binding_names(&p.pattern, &mut names);
            names.iter().any(|n| n == name)
        };
        let last = params.items.iter().rposition(binds).unwrap_or(at).max(at);
        let named =
            |p: &FormalParameter<'_>| matches!(p.pattern, BindingPattern::BindingIdentifier(_));
        let quiet = params.items[at..=last].iter().all(named)
            && params.items[at + 1..=last]
                .iter()
                .all(|p| p.initializer.as_ref().is_none_or(|e| inert(e)));
        if !quiet {
            return true;
        }
        let mut stored = Vec::new();
        stored_functions(init, &mut stored);
        let base = init.span().start as usize;
        let mut rest = text.to_string();
        for span in stored.iter().rev() {
            rest.replace_range(span.start as usize - base..span.end as usize - base, "0");
        }
        reads_ident(&rest, name)
    }
}

/// The functions `e` only stores, in source order: the default itself, or an element or a property of
/// a literal it is. One that is called, handed to a call or an operand is not among them.
fn stored_functions(e: &Expression<'_>, out: &mut Vec<Span>) {
    match strip(e) {
        Expression::ArrowFunctionExpression(f) => out.push(f.span),
        Expression::FunctionExpression(f) => out.push(f.span),
        Expression::ObjectExpression(o) => {
            for property in &o.properties {
                if let ObjectPropertyKind::ObjectProperty(p) = property {
                    stored_functions(&p.value, out);
                }
            }
        }
        Expression::ArrayExpression(a) => {
            for element in a.elements.iter().filter_map(|x| x.as_expression()) {
                stored_functions(element, out);
            }
        }
        Expression::ConditionalExpression(c) => {
            stored_functions(&c.consequent, out);
            stored_functions(&c.alternate, out);
        }
        Expression::LogicalExpression(l) => {
            stored_functions(&l.left, out);
            stored_functions(&l.right, out);
        }
        _ => {}
    }
}

/// Evaluating `e` runs no code of the program: no call, no getter, no conversion of an object.
fn inert(e: &Expression<'_>) -> bool {
    match strip(e) {
        Expression::ArrowFunctionExpression(_)
        | Expression::FunctionExpression(_)
        | Expression::Identifier(_)
        | Expression::StringLiteral(_)
        | Expression::NumericLiteral(_)
        | Expression::BigIntLiteral(_)
        | Expression::BooleanLiteral(_)
        | Expression::NullLiteral(_)
        | Expression::RegExpLiteral(_)
        | Expression::ThisExpression(_) => true,
        Expression::TemplateLiteral(t) => t.expressions.is_empty(),
        Expression::UnaryExpression(u) => {
            matches!(u.operator, UnaryOperator::LogicalNot | UnaryOperator::Void)
                && inert(&u.argument)
                || matches!(strip(&u.argument), Expression::NumericLiteral(_))
        }
        Expression::ObjectExpression(o) => o.properties.iter().all(|p| match p {
            ObjectPropertyKind::ObjectProperty(p) => !p.computed && inert(&p.value),
            ObjectPropertyKind::SpreadProperty(_) => false,
        }),
        Expression::ArrayExpression(a) => a
            .elements
            .iter()
            .all(|x| x.as_expression().is_some_and(inert)),
        Expression::ConditionalExpression(c) => {
            inert(&c.test) && inert(&c.consequent) && inert(&c.alternate)
        }
        Expression::LogicalExpression(l) => inert(&l.left) && inert(&l.right),
        _ => false,
    }
}

//! J105-OC8: whether the arguments of `o.name(...)` themselves write a member `name` of any object: JS has read the
//! member called by then, where the helper of a method call reads it after them. A function counts only where it is
//! called on the spot; what a function called by name writes is not seen.

use super::calls::{arg_count, callee_text, callee_text_opt};
use super::globals::is_js_method_name;
use super::held::held_name;
use super::receiver::solid_shape;
use super::*;

impl Lowerer<'_> {
    /// `c`, a call `o.name(...)` an argument of which writes a member `name`: the member is read first
    /// (`_js_call_member`); of a builtin's name, only where `o` is an object of the program at run time.
    pub(super) fn read_before(
        &mut self,
        c: &CallExpression<'_>,
        m: &StaticMemberExpression<'_>,
        class_method: bool,
    ) -> Option<Py> {
        let method = m.property.name.as_str();
        if self.read_after == Some(c.span) || !writes_member(&c.arguments, method) {
            return None;
        }
        let refused = "a call whose argument writes the called member";
        let text = callee_text(&c.callee).or_else(|| callee_text_opt(&c.callee));
        let kept = class_method && self.kept_by_private_name(method);
        let receiver = self.expr(&m.object);
        let builtin = is_js_method_name(method);
        let object = matches!(
            strip(&m.object),
            Expression::ObjectExpression(_) | Expression::NewExpression(_)
        );
        if builtin && !object && held_name(&receiver.code).is_none() {
            // A literal, or what is proven a string or a builtin collection.
            let known = receiver.is_str || receiver.is_list || receiver.is_map || receiver.is_set;
            return match known || solid_shape(&m.object) {
                true => None,
                false => Some(self.refuse(c.span, refused)),
            };
        }
        let (Some(text), false) = (text, kept) else {
            return Some(self.refuse(c.span, refused));
        };
        self.spread_call = true;
        let args = self.args(&c.arguments, None, false)?;
        let o = &receiver.code;
        let read = format!(
            "_js_call_member({o}, {}, {}, {})({})",
            py_str(method),
            py_str(&text),
            arg_count(&c.arguments),
            args.join(", ")
        );
        if !builtin || object {
            return Some(Py::atom(read));
        }
        let saved = self.read_after.replace(c.span);
        let other = self.call(c);
        self.read_after = saved;
        Some(Py::new(
            format!(
                "{read} if isinstance({o}, (_JsObject, dict)) else {}",
                other.at(TERNARY)
            ),
            TERNARY,
        ))
    }
}

fn writes_member(args: &[Argument<'_>], name: &str) -> bool {
    args.iter().any(|a| match a {
        Argument::SpreadElement(s) => writes(&s.argument, name),
        _ => a.as_expression().is_some_and(|e| writes(e, name)),
    })
}

fn is_named(m: &MemberExpression<'_>, name: &str) -> bool {
    m.static_property_name().is_some_and(|n| n == name)
}

fn in_member(m: &MemberExpression<'_>, name: &str) -> bool {
    writes(m.object(), name)
        || matches!(m, MemberExpression::ComputedMemberExpression(c) if writes(&c.expression, name))
}

fn target(t: &AssignmentTarget<'_>, name: &str) -> bool {
    if let Some(m) = t.as_member_expression() {
        return is_named(m, name) || in_member(m, name);
    }
    let maybe = |t: &AssignmentTargetMaybeDefault<'_>| match t {
        AssignmentTargetMaybeDefault::AssignmentTargetWithDefault(d) => {
            target(&d.binding, name) || writes(&d.init, name)
        }
        _ => t.as_assignment_target().is_some_and(|t| target(t, name)),
    };
    match t {
        AssignmentTarget::TSAsExpression(e) => written(&e.expression, name),
        AssignmentTarget::TSSatisfiesExpression(e) => written(&e.expression, name),
        AssignmentTarget::TSNonNullExpression(e) => written(&e.expression, name),
        AssignmentTarget::TSTypeAssertion(e) => written(&e.expression, name),
        AssignmentTarget::ArrayAssignmentTarget(a) => {
            a.elements.iter().flatten().any(maybe)
                || a.rest.as_ref().is_some_and(|r| target(&r.target, name))
        }
        AssignmentTarget::ObjectAssignmentTarget(o) => {
            o.properties.iter().any(|p| match p {
                AssignmentTargetProperty::AssignmentTargetPropertyIdentifier(p) => {
                    p.init.as_ref().is_some_and(|e| writes(e, name))
                }
                AssignmentTargetProperty::AssignmentTargetPropertyProperty(p) => maybe(&p.binding),
            }) || o.rest.as_ref().is_some_and(|r| target(&r.target, name))
        }
        _ => false,
    }
}

/// `e` is written or deleted.
fn written(e: &Expression<'_>, name: &str) -> bool {
    let e = strip(e);
    e.as_member_expression().is_some_and(|m| is_named(m, name)) || writes(e, name)
}

fn call(callee: &Expression<'_>, args: &[Argument<'_>], name: &str) -> bool {
    writes_member(args, name) || on_the_spot(callee, name) || writes(callee, name)
}

/// A function called where it stands (`(() => { ... })()`, `(function () { ... }).call(o)`).
fn on_the_spot(callee: &Expression<'_>, name: &str) -> bool {
    match strip(callee) {
        Expression::ArrowFunctionExpression(f) => match &f.body {
            ArrowFunctionBody::FunctionBody(body) => block(&body.statements, name),
            body => body.as_expression().is_some_and(|e| writes(e, name)),
        },
        Expression::FunctionExpression(f) => {
            f.body.as_ref().is_some_and(|b| block(&b.statements, name))
        }
        Expression::StaticMemberExpression(m)
            if matches!(m.property.name.as_str(), "call" | "apply") =>
        {
            on_the_spot(&m.object, name)
        }
        _ => false,
    }
}

fn declared(d: &VariableDeclaration<'_>, name: &str) -> bool {
    let mut inits = d.declarations.iter().filter_map(|d| d.init.as_ref());
    inits.any(|e| writes(e, name))
}

fn block(statements: &[Statement<'_>], name: &str) -> bool {
    statements.iter().any(|s| statement(s, name))
}

fn statement(s: &Statement<'_>, name: &str) -> bool {
    let left = |l: &ForStatementLeft<'_>| l.as_assignment_target().is_some_and(|t| target(t, name));
    match s {
        Statement::BlockStatement(b) => block(&b.body, name),
        Statement::ExpressionStatement(e) => writes(&e.expression, name),
        Statement::ReturnStatement(r) => r.argument.as_ref().is_some_and(|e| writes(e, name)),
        Statement::ThrowStatement(t) => writes(&t.argument, name),
        Statement::VariableDeclaration(d) => declared(d, name),
        Statement::IfStatement(i) => {
            writes(&i.test, name)
                || statement(&i.consequent, name)
                || i.alternate.as_ref().is_some_and(|s| statement(s, name))
        }
        Statement::ForStatement(f) => {
            f.init.as_ref().is_some_and(|i| match i {
                ForStatementInit::VariableDeclaration(d) => declared(d, name),
                _ => i.as_expression().is_some_and(|e| writes(e, name)),
            }) || f.test.as_ref().is_some_and(|e| writes(e, name))
                || f.update.as_ref().is_some_and(|e| writes(e, name))
                || statement(&f.body, name)
        }
        Statement::ForInStatement(f) => {
            left(&f.left) || writes(&f.right, name) || statement(&f.body, name)
        }
        Statement::ForOfStatement(f) => {
            left(&f.left) || writes(&f.right, name) || statement(&f.body, name)
        }
        Statement::WhileStatement(w) => writes(&w.test, name) || statement(&w.body, name),
        Statement::DoWhileStatement(w) => writes(&w.test, name) || statement(&w.body, name),
        Statement::LabeledStatement(l) => statement(&l.body, name),
        Statement::SwitchStatement(s) => {
            writes(&s.discriminant, name) || s.cases.iter().any(|c| block(&c.consequent, name))
        }
        Statement::TryStatement(t) => {
            block(&t.block.body, name)
                || t.handler
                    .as_ref()
                    .is_some_and(|h| block(&h.body.body, name))
                || t.finalizer.as_ref().is_some_and(|b| block(&b.body, name))
        }
        _ => false,
    }
}

fn writes(e: &Expression<'_>, name: &str) -> bool {
    let e = strip(e);
    if let Some(m) = e.as_member_expression() {
        return in_member(m, name);
    }
    match e {
        Expression::AssignmentExpression(a) => target(&a.left, name) || writes(&a.right, name),
        Expression::UpdateExpression(u) => {
            let member = u.argument.as_member_expression();
            member.is_some_and(|m| is_named(m, name) || in_member(m, name))
        }
        Expression::UnaryExpression(u) if u.operator == UnaryOperator::Delete => {
            written(&u.argument, name)
        }
        Expression::UnaryExpression(u) => writes(&u.argument, name),
        Expression::SequenceExpression(s) => s.expressions.iter().any(|e| writes(e, name)),
        Expression::BinaryExpression(b) => writes(&b.left, name) || writes(&b.right, name),
        Expression::LogicalExpression(b) => writes(&b.left, name) || writes(&b.right, name),
        Expression::ConditionalExpression(c) => {
            writes(&c.test, name) || writes(&c.consequent, name) || writes(&c.alternate, name)
        }
        Expression::AwaitExpression(a) => writes(&a.argument, name),
        Expression::YieldExpression(y) => y.argument.as_ref().is_some_and(|e| writes(e, name)),
        Expression::CallExpression(c) => call(&c.callee, &c.arguments, name),
        Expression::NewExpression(n) => call(&n.callee, &n.arguments, name),
        Expression::ChainExpression(c) => match &c.expression {
            ChainElement::CallExpression(c) => call(&c.callee, &c.arguments, name),
            chain => chain
                .as_member_expression()
                .is_some_and(|m| in_member(m, name)),
        },
        Expression::ArrayExpression(a) => a.elements.iter().any(|e| match e {
            ArrayExpressionElement::SpreadElement(s) => writes(&s.argument, name),
            _ => e.as_expression().is_some_and(|e| writes(e, name)),
        }),
        Expression::ObjectExpression(o) => o.properties.iter().any(|p| match p {
            ObjectPropertyKind::ObjectProperty(p) => {
                writes(&p.value, name)
                    || p.computed && p.key.as_expression().is_some_and(|e| writes(e, name))
            }
            ObjectPropertyKind::SpreadProperty(s) => writes(&s.argument, name),
        }),
        Expression::TemplateLiteral(t) => t.expressions.iter().any(|e| writes(e, name)),
        Expression::TaggedTemplateExpression(t) => {
            on_the_spot(&t.tag, name) || t.quasi.expressions.iter().any(|e| writes(e, name))
        }
        _ => false,
    }
}

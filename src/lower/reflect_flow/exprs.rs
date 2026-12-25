//! J105-G1CXa (`reflect_flow.rs`): expressions: object literals, member reads, assignments and what combines values.

use oxc_ast::ast::*;

use super::*;

impl<'a> Walk<'a> {
    /// `{...}`, going to `to`; each property's value goes to `values`.
    pub(super) fn object(&mut self, o: &'a ObjectExpression<'a>, to: Use, values: Use) {
        let site = self.make(Some(Made::Object(o.span.start)), to);
        for property in &o.properties {
            match property {
                ObjectPropertyKind::SpreadProperty(s) => {
                    self.expr(&s.argument, Use::SAFE);
                    self.nodes[site].flags |= SYM | HOOK;
                }
                ObjectPropertyKind::ObjectProperty(p) => {
                    let hook = !inert(&p.value);
                    if let Some(e) = p.key.as_expression().filter(|_| p.computed) {
                        let key = self.make(None, Use::flag(COERCE));
                        self.expr(e, Use::node(key));
                        self.keyed.push(KeyedWrite {
                            key,
                            untyped: false,
                            object: site,
                            hook,
                            span: None,
                            assigned: true,
                        });
                    } else if hook && is_hook(key_name(&p.key)) {
                        self.nodes[site].flags |= HOOK;
                    }
                    let values = self.put(site, values);
                    self.put_in(key_name(&p.key), &p.value);
                    self.expr(&p.value, values);
                }
            }
        }
    }

    pub(super) fn expr(&mut self, e: &'a Expression<'a>, to: Use) {
        if let Some(m) = e.as_member_expression() {
            self.member(m, to, 0);
            return;
        }
        match e {
            Expression::BooleanLiteral(_)
            | Expression::NullLiteral(_)
            | Expression::NumericLiteral(_)
            | Expression::BigIntLiteral(_)
            | Expression::StringLiteral(_) => self.value(Made::Primitive, to),
            Expression::ThisExpression(_) if self.static_this && to.flags & DIRECT == 0 => {
                let n = self.make(Some(Made::Other), to);
                self.constructors.push(n);
            }
            Expression::RegExpLiteral(_)
            | Expression::Super(_)
            | Expression::ThisExpression(_)
            | Expression::ImportMeta(_)
            | Expression::NewTarget(_) => self.value(Made::Other, to),
            Expression::Identifier(id) => {
                let name = id.name.as_str();
                if name == "arguments"
                    && let Some(&f) = self.around.last()
                {
                    self.functions[f].arguments = true;
                }
                self.reads.push((name, self.scope, to, id.span.start));
            }
            Expression::TemplateLiteral(t) => {
                for e in &t.expressions {
                    self.expr(e, Use::flag(COERCE));
                }
                self.value(Made::Primitive, to);
            }
            Expression::TaggedTemplateExpression(t) => {
                match strip(&t.tag).as_member_expression() {
                    Some(m) => self.member(m, Use::SAFE, THIS),
                    None => self.expr(&t.tag, Use::SAFE),
                }
                for e in &t.quasi.expressions {
                    self.expr(e, Use::flag(ESC));
                }
                self.value(Made::Other, to);
            }
            Expression::ArrayExpression(a) => {
                let empty = a.elements.is_empty();
                let made = if empty {
                    Made::List(a.span.start)
                } else {
                    Made::Array
                };
                let site = (empty || to.node.is_some()).then(|| self.make(Some(made), to));
                for element in &a.elements {
                    match element {
                        ArrayExpressionElement::SpreadElement(s) => {
                            let to = Use::flag(ITER);
                            let to = site.map_or(to, |site| self.put(site, to));
                            self.expr(&s.argument, to);
                        }
                        ArrayExpressionElement::Elision(_) => {}
                        element => match element.as_expression() {
                            Some(e) => {
                                let to = Use::flag(ESC | to.flags & UNTYPED);
                                let to = site.map_or(to, |site| self.put(site, to));
                                self.expr(e, to);
                            }
                            None => self.opaque = true,
                        },
                    }
                }
            }
            Expression::ArrowFunctionExpression(f) => self.arrow(f, to),
            Expression::FunctionExpression(f) => self.function(f, to),
            Expression::ClassExpression(c) => {
                self.class(c, false);
                self.make(Some(Made::Class), to);
            }
            Expression::AssignmentExpression(a) => self.assignment(a, to),
            Expression::AwaitExpression(a) => {
                self.expr(&a.argument, Use::flag(ESC));
                self.value(Made::Other, to);
            }
            Expression::YieldExpression(y) => {
                if let Some(argument) = &y.argument {
                    self.expr(argument, Use::flag(ESC));
                }
                self.value(Made::Other, to);
            }
            Expression::BinaryExpression(b) => {
                use BinaryOperator as Op;
                let (left, right) = match b.operator {
                    Op::StrictEquality | Op::StrictInequality => (0, 0),
                    Op::In => (COERCE, 0),
                    // `Symbol.hasInstance` of the right side gets the left one.
                    Op::Instanceof => (ESC, ESC),
                    _ => (COERCE, COERCE),
                };
                self.expr(&b.left, Use::flag(left));
                let hands = match b.operator {
                    Op::Instanceof => direct(&b.right),
                    _ => 0,
                };
                self.expr(&b.right, Use::flag(right | hands));
                self.value(Made::Primitive, to);
            }
            Expression::PrivateInExpression(p) => {
                self.expr(&p.right, Use::SAFE);
                self.value(Made::Primitive, to);
            }
            Expression::LogicalExpression(l) => {
                if l.operator == LogicalOperator::And {
                    // The left side is the answer only when falsy: never an object or a symbol.
                    self.expr(&l.left, Use::SAFE);
                    self.value(Made::Primitive, to);
                } else {
                    self.expr(&l.left, to);
                }
                self.expr(&l.right, to);
            }
            Expression::ConditionalExpression(c) => {
                self.expr(&c.test, Use::SAFE);
                self.expr(&c.consequent, to);
                self.expr(&c.alternate, to);
            }
            Expression::CallExpression(c) => self.call(c, to),
            Expression::NewExpression(n) => {
                let made = match global(&n.callee) {
                    Some("Object") if n.arguments.is_empty() => {
                        self.host("Object");
                        self.make(Some(Made::Object(n.span.start)), to);
                        return;
                    }
                    Some(name) => match ARRAYS.iter().find(|a| **a == name) {
                        Some(array) => {
                            self.host(array);
                            Made::Array
                        }
                        None => Made::Other,
                    },
                    None => Made::Other,
                };
                if made == Made::Other {
                    self.construct(n);
                }
                self.args(&n.arguments, Use::flag(ESC));
                // `new Map<string, any>()`: what is read out of it has no type (J105-G1K).
                let flags = to.flags | self.untyped_args(n.type_arguments.as_deref());
                self.value(made, Use { flags, ..to });
            }
            Expression::ChainExpression(c) => match &c.expression {
                ChainElement::CallExpression(call) => {
                    self.value(Made::Primitive, to);
                    self.call(call, to);
                }
                ChainElement::TSNonNullExpression(n) => self.expr(&n.expression, to),
                element => match element.as_member_expression() {
                    Some(m) => self.member(m, to, 0),
                    None => self.opaque = true,
                },
            },
            Expression::ImportExpression(i) => {
                self.expr(&i.source, Use::flag(COERCE));
                if let Some(options) = &i.options {
                    self.expr(options, Use::flag(ESC));
                }
                self.value(Made::Other, to);
            }
            Expression::ObjectExpression(o) => {
                self.object(o, to, Use::flag(ESC | to.flags & UNTYPED));
            }
            Expression::ParenthesizedExpression(p) => self.expr(&p.expression, to),
            Expression::SequenceExpression(s) => {
                let last = s.expressions.len().saturating_sub(1);
                for (i, e) in s.expressions.iter().enumerate() {
                    self.expr(e, if i == last { to } else { Use::SAFE });
                }
            }
            Expression::UnaryExpression(u) => {
                let flags = match u.operator {
                    UnaryOperator::UnaryPlus
                    | UnaryOperator::UnaryNegation
                    | UnaryOperator::BitwiseNot => COERCE,
                    _ => 0,
                };
                self.expr(&u.argument, Use::flag(flags));
                self.value(Made::Primitive, to);
            }
            Expression::UpdateExpression(u) => {
                match &u.argument {
                    SimpleAssignmentTarget::AssignmentTargetIdentifier(id) => {
                        let name = id.name.as_str();
                        self.reads.push((
                            name,
                            self.scope,
                            Use::flag(COERCE | READ),
                            id.span.start,
                        ));
                        let target = self.write_name(name);
                        self.value(Made::Primitive, target);
                    }
                    argument => match argument.as_member_expression() {
                        Some(m) => {
                            let span = (u.span.start, u.span.end);
                            self.member_write(m, false, Some(span), false);
                        }
                        None => self.opaque = true,
                    },
                }
                self.value(Made::Primitive, to);
            }
            Expression::TSAsExpression(e) => self.cast(&e.expression, to),
            Expression::TSSatisfiesExpression(e) => self.expr(&e.expression, to),
            Expression::TSTypeAssertion(e) => self.cast(&e.expression, to),
            Expression::TSNonNullExpression(e) => self.expr(&e.expression, to),
            Expression::TSInstantiationExpression(e) => self.expr(&e.expression, to),
            _ => {
                self.opaque = true;
                self.value(Made::Other, to);
            }
        }
    }

    /// The callee of `new <callee>(...)`: what it constructs, with how many arguments.
    fn construct(&mut self, n: &'a NewExpression<'a>) {
        let spread = n.arguments.iter().any(|a| a.is_spread());
        let args = if spread { 0 } else { n.arguments.len() };
        match strip(&n.callee) {
            Expression::Identifier(id) => self.news.push((id.name.as_str(), self.scope, args)),
            Expression::ThisExpression(_) => self.any_made(args),
            // Any other `.constructor` is a value (`static_read`).
            Expression::StaticMemberExpression(m) if m.property.name == "constructor" => {
                self.any_made(args);
                self.expr(&m.object, Use::flag(READ | direct(&m.object)));
                return;
            }
            _ => {}
        }
        self.expr(&n.callee, Use::flag(READ | direct(&n.callee)));
    }

    pub(super) fn any_made(&mut self, args: usize) {
        self.made_any = Some(self.made_any.map_or(args, |least| least.min(args)));
    }

    pub(super) fn assignment(&mut self, a: &'a AssignmentExpression<'a>, to: Use) {
        let span = Some((a.span.start, a.span.end));
        let hook = !inert(&a.right);
        match a.operator {
            AssignmentOperator::Assign => {
                let target = self.target(&a.left, hook, span);
                let value = self.both(target, to);
                if let AssignmentTarget::StaticMemberExpression(m) = &a.left {
                    self.put_in(m.property.name.as_str(), &a.right);
                }
                self.expr(&a.right, value);
            }
            AssignmentOperator::LogicalAnd
            | AssignmentOperator::LogicalOr
            | AssignmentOperator::LogicalNullish => {
                let target = self.target(&a.left, hook, span);
                let value = self.both(target, to);
                self.expr(&a.right, value);
                // The answer may be the value that was there.
                match &a.left {
                    AssignmentTarget::AssignmentTargetIdentifier(id) => {
                        self.reads
                            .push((id.name.as_str(), self.scope, to, id.span.start));
                    }
                    _ => self.value(Made::Other, to),
                }
            }
            // An arithmetic assignment writes a string, number or bigint.
            _ => {
                let target = self.target(&a.left, false, span);
                self.value(Made::Primitive, target);
                if let AssignmentTarget::AssignmentTargetIdentifier(id) = &a.left {
                    self.reads.push((
                        id.name.as_str(),
                        self.scope,
                        Use::flag(COERCE | READ),
                        id.span.start,
                    ));
                }
                self.expr(&a.right, Use::flag(COERCE));
                self.value(Made::Primitive, to);
            }
        }
    }

    pub(super) fn member(&mut self, m: &'a MemberExpression<'a>, to: Use, flags: u16) {
        match m {
            MemberExpression::StaticMemberExpression(s) => {
                self.static_read(&s.object, s.property.name.as_str(), s.span, to, flags);
            }
            MemberExpression::ComputedMemberExpression(c) => {
                if let Expression::StringLiteral(key) = strip(&c.expression) {
                    let key = key.value.as_str().unwrap_or("");
                    self.static_read(&c.object, key, c.span, to, flags);
                    return;
                }
                let node = self.whole(to);
                let flags = flags | READ | direct(&c.object);
                self.expr(&c.object, Use { flags, node });
                self.expr(&c.expression, Use::flag(COERCE));
                self.part(node, to);
            }
            MemberExpression::PrivateFieldExpression(p) => {
                self.expr(&p.object, Use::flag(flags));
                self.value(Made::Other, to);
            }
        }
    }

    pub(super) fn static_read(
        &mut self,
        object: &'a Expression<'a>,
        name: &str,
        span: Span,
        to: Use,
        flags: u16,
    ) {
        // `Object.keys`: the lowering's own row (or refusal) of the static, no value of `Object`.
        let host = match global(object).and_then(reflective_global) {
            Some(host) => {
                self.host(host);
                true
            }
            None => false,
        };
        let mut node = None;
        if !host {
            let read = if READING.contains(&name) { 0 } else { READ };
            node = self.whole(to);
            let flags = flags | read | direct(object);
            self.expr(object, Use { flags, node });
        }
        if name == "constructor" {
            let n = self.make(Some(Made::Class), to);
            self.constructors.push(n);
            return;
        }
        match reflective_global(name) {
            // V3: `root.Object`, on whatever `root` is.
            Some(name) => {
                self.make(Some(Made::Builtin(span.start, Some(name))), to);
            }
            // J105-G1CXe: a member of a namespace is an import too (`untyped.rs`).
            None if self.namespace(object) => {
                let member = self.make(Some(Made::Other), to);
                let ns = global(object).expect("a name").to_string();
                self.members.push((ns, name.to_string(), member));
            }
            None if host && name == "create" && global(object) == Some("Object") => {
                self.value(Made::Create, to);
            }
            None if name == "apply" => self.value(Made::Apply, to),
            None if name == "length" => self.value(Made::Length, to),
            None => self.part(node, to),
        }
    }
}

/// `e` is no function that reads its caller's `this`.
fn inert(e: &Expression<'_>) -> bool {
    matches!(
        strip(e),
        Expression::BooleanLiteral(_)
            | Expression::NullLiteral(_)
            | Expression::NumericLiteral(_)
            | Expression::BigIntLiteral(_)
            | Expression::StringLiteral(_)
            | Expression::TemplateLiteral(_)
            | Expression::RegExpLiteral(_)
            | Expression::BinaryExpression(_)
            | Expression::UnaryExpression(_)
            | Expression::UpdateExpression(_)
            | Expression::ArrayExpression(_)
            | Expression::ObjectExpression(_)
            | Expression::ArrowFunctionExpression(_)
    )
}

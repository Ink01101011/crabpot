//! reflective receivers noted for the object model (rule P) (split out of `src/lower.rs` by J105-LS; no logic changed).

use super::*;

impl<'s> Lowerer<'s> {
    /// J105-RF1 (`reflect.rs`): how a declaration binds each of its names.
    pub(super) fn note_decl_binds(&mut self, v: &VariableDeclaration<'_>) {
        for d in &v.declarations {
            match &d.id {
                BindingPattern::BindingIdentifier(id) => {
                    self.note_bind(id.name.as_str(), d.init.as_ref());
                }
                other => {
                    let mut ids = Vec::new();
                    binding_ids(other, &mut ids);
                    for (_, name) in ids {
                        self.reflect_binds.other(&name);
                    }
                }
            }
        }
    }

    /// J105-RF1 (`reflect.rs`): an assignment to a name binds it to its right side.
    pub(super) fn note_assign_binds(&mut self, a: &AssignmentExpression<'_>) {
        if let AssignmentTarget::AssignmentTargetIdentifier(id) = &a.left {
            let init = (a.operator == AssignmentOperator::Assign).then_some(&a.right);
            self.note_bind(id.name.as_str(), init);
        }
        // J105-LM7c: `o.toString = f`, `o['toString'] = f`.
        match &a.left {
            AssignmentTarget::StaticMemberExpression(m) => {
                self.note_object_name(m.property.name.as_str(), Some(&a.right));
            }
            AssignmentTarget::ComputedMemberExpression(m) => {
                if let Expression::StringLiteral(key) = strip(&m.expression)
                    && let Some(key) = key.value.as_str()
                {
                    self.note_object_name(key, Some(&a.right));
                }
            }
            _ => {}
        }
        // A symbol-keyed write `o[sym] = v` is a reflective write (rule P.2).
        if let AssignmentTarget::ComputedMemberExpression(m) = &a.left
            && self.is_symbol_expr(&m.expression)
        {
            let recv = self.reflect_recv(&m.object);
            self.note_site(recv, a.span);
        } else if let AssignmentTarget::ComputedMemberExpression(m) = &a.left {
            self.note_maybe_symbol_key(m, a.span); // J105-G1C (row 5, `reflect_values.rs`)
        }
    }

    /// J105-RF2: `Object.create(null)` with the host `Object`.
    pub(super) fn is_object_create_null(&self, c: &CallExpression<'_>) -> bool {
        c.arguments.len() == 1
            && matches!(
                c.arguments[0].as_expression().map(strip),
                Some(Expression::NullLiteral(_))
            )
            && matches!(strip(&c.callee), Expression::StaticMemberExpression(m)
                if m.property.name == "create"
                    && matches!(strip(&m.object), Expression::Identifier(o)
                        if o.name == "Object" && self.is_host_global("Object")))
    }

    fn note_bind(&mut self, name: &str, init: Option<&Expression<'_>>) {
        match init.map(strip) {
            Some(Expression::ObjectExpression(o)) => self.reflect_binds.literal(name, o.span.start),
            // J105-RF2: `Object.create(null)` is an allocation site like a literal.
            Some(Expression::CallExpression(c)) if self.is_object_create_null(c) => {
                self.reflect_binds.literal(name, c.span.start)
            }
            // A compiled class instance gets its side record at run time. J105-TF2X row 4: it, a
            // function, an arrow and a class are never an object literal of the unit.
            Some(
                Expression::NewExpression(_)
                | Expression::FunctionExpression(_)
                | Expression::ArrowFunctionExpression(_)
                | Expression::ClassExpression(_),
            ) => self.reflect_binds.fresh(name),
            Some(e) if self.is_symbol_expr(e) => {
                self.reflect_binds.symbols.insert(name.to_string());
                self.reflect_binds.other(name);
            }
            _ => self.reflect_binds.other(name),
        }
    }

    /// J105-RF1 (rule P.1): `e` is written as a symbol: `Symbol(...)`, `Symbol.for(...)`, a
    /// well-known `Symbol.<name>`, or a local name bound to one of those.
    pub(super) fn is_symbol_expr(&self, e: &Expression<'_>) -> bool {
        match strip(e) {
            Expression::CallExpression(c) => match strip(&c.callee) {
                Expression::Identifier(id) => id.name == "Symbol" && self.is_host_global("Symbol"),
                Expression::StaticMemberExpression(m) => {
                    m.property.name == "for"
                        && matches!(strip(&m.object), Expression::Identifier(o)
                            if o.name == "Symbol" && self.is_host_global("Symbol"))
                }
                _ => false,
            },
            Expression::StaticMemberExpression(m) => {
                matches!(strip(&m.object), Expression::Identifier(o)
                    if o.name == "Symbol" && self.is_host_global("Symbol"))
                    && m.property.name != "prototype"
            }
            Expression::Identifier(id) => self.reflect_binds.symbols.contains(id.name.as_str()),
            _ => false,
        }
    }

    /// J105-RF1 (`reflect.rs`): what a reflective write's receiver is.
    pub(super) fn reflect_recv(&self, e: &Expression<'_>) -> crate::reflect::Recv {
        use crate::reflect::Recv;
        match strip(e) {
            Expression::ThisExpression(_) if self.class_ctx.is_some() => Recv::Instance,
            Expression::ObjectExpression(o) => Recv::Literal(o.span.start),
            Expression::CallExpression(c) if self.is_object_create_null(c) => {
                Recv::Literal(c.span.start)
            }
            Expression::NewExpression(_)
            | Expression::FunctionExpression(_)
            | Expression::ArrowFunctionExpression(_)
            | Expression::ClassExpression(_) => Recv::Instance,
            Expression::Identifier(id) => {
                let name = id.name.as_str();
                let binds = &self.reflect_binds;
                let unbound = !binds.literals.contains_key(name) && !binds.other.contains(name);
                if unbound && (self.sigs.contains_key(name) || self.classes.contains_key(name)) {
                    // A function or class: its own properties are J105-PM1's.
                    Recv::Instance
                } else {
                    Recv::Name(name.to_string())
                }
            }
            other => Recv::Unfollowed(self.code_text(other.span()).chars().take(60).collect()),
        }
    }

    pub(super) fn note_site(&mut self, recv: crate::reflect::Recv, span: Span) {
        let (line, col) = crate::line_col(self.src, span.start);
        self.reflect_sites.push(crate::reflect::Site {
            recv,
            at: format!("{line}:{col}"),
        });
    }

    /// J105-RF1 (rule P.2): `Object.defineProperty` (a descriptor that is not compile-time
    /// default), `defineProperties`, `seal`, `preventExtensions`, `setPrototypeOf` and their
    /// `Reflect` forms note their receiver.
    pub(super) fn note_reflective_call(
        &mut self,
        object: &str,
        method: &str,
        c: &CallExpression<'_>,
    ) {
        // J105-LM7c: `Object.defineProperty(o, 'toString', ...)`.
        if method == "defineProperty" {
            self.note_defined_name(c);
        }
        let reflective = matches!(
            (object, method),
            (
                "Object" | "Reflect",
                "defineProperty" | "preventExtensions" | "setPrototypeOf"
            ) | ("Object", "defineProperties" | "seal")
        );
        if !reflective {
            return;
        }
        let Some(recv) = c.arguments.first().and_then(|a| a.as_expression()) else {
            return;
        };
        let recv = self.reflect_recv(recv);
        self.note_site(recv, c.span);
    }
}

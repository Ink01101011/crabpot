//! reflective receivers noted for the object model (rule P) (split out of `src/lower.rs` by J105-LS; no logic changed).

use super::*;

impl<'s> Lowerer<'s> {
    /// J105-RF1 (`reflect.rs`): how a declaration binds each of its names.
    pub(super) fn note_decl_binds(&mut self, v: &VariableDeclaration<'_>) {
        self.note_const_keys(v); // J105-LMF6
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
                self.note_object_name(m.property.name.as_str());
                self.note_held(m.property.name.as_str(), &a.right);
            }
            AssignmentTarget::ComputedMemberExpression(m) => {
                self.note_computed_write(m);
                if !self.never_object(&m.object) {
                    self.note_keyed_data(&m.expression, &a.right);
                }
                self.note_keyed_write(m, a.span, true);
            }
            _ => {}
        }
    }

    /// A computed-key write: `o[k] = v`, `o[k]++`, a destructuring target (J105-G1F); `span` is the
    /// one `reflect_flow.rs` files it under, `assigned` whether it is the first form. A symbol-keyed one
    /// is a reflective write (rule P.2).
    pub(super) fn note_keyed_write(
        &mut self,
        m: &ComputedMemberExpression<'_>,
        span: Span,
        assigned: bool,
    ) {
        if self.is_symbol_expr(&m.expression) {
            let recv = self.reflect_recv(&m.object);
            self.note_site(recv, span);
        } else {
            self.note_maybe_symbol_key(m, span, assigned); // J105-G1C (row 5, `reflect_values.rs`)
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

    /// An expression that makes a plain object rule P may promote (an allocation site), by span
    /// start: a literal, `Object.create(null)` (J105-RF2), and J105-G1CXa (M3) `new Object()` and
    /// `Object.fromEntries(...)`; J105-EV3: and `JSON.parse(...)`.
    fn allocation(&self, e: &Expression<'_>) -> Option<u32> {
        match strip(e) {
            Expression::ObjectExpression(o) => Some(o.span.start),
            Expression::CallExpression(c) => {
                let entries = matches!(strip(&c.callee), Expression::StaticMemberExpression(m)
                    if m.property.name == "fromEntries"
                        && matches!(strip(&m.object), Expression::Identifier(o)
                            if o.name == "Object" && self.is_host_global("Object")));
                let parsed = matches!(strip(&c.callee), Expression::StaticMemberExpression(m)
                    if m.property.name == "parse"
                        && matches!(strip(&m.object), Expression::Identifier(o)
                            if o.name == "JSON" && self.is_host_global("JSON")));
                (entries || parsed || self.is_object_create_null(c)).then_some(c.span.start)
            }
            Expression::NewExpression(n) => {
                let object = matches!(strip(&n.callee), Expression::Identifier(o)
                    if o.name == "Object" && self.is_host_global("Object"));
                (object && n.arguments.is_empty()).then_some(n.span.start)
            }
            _ => None,
        }
    }

    /// J105-G1CXa (M3): the plain `dict` a runtime helper made at the allocation site `at`, as the
    /// `_JsObj` rule P asks for. A host row's own word stays as the row writes it: only the core's helpers are known
    /// to answer a new `dict`.
    pub(super) fn allocated(&mut self, at: u32, py: Py) -> Py {
        let fresh = ["_js_object_from_entries(", "_js_ob_object("];
        if fresh.iter().any(|helper| py.code.starts_with(helper))
            && self.ctx.reflect.promotes(&self.ctx.path, at)
        {
            Py::atom(format!("_JsObj({})", py.code))
        } else {
            py
        }
    }

    /// J105-EV3: the answer of the `JSON.parse(...)` at `at`; a plain object is a `_JsObj` where rule P.2 follows it
    /// to a reflective write (`Plan::parsed`).
    pub(super) fn parsed(&mut self, at: u32, py: Py) -> Py {
        self.reflect_binds.parsed.insert(at);
        if self
            .ctx
            .reflect
            .parsed
            .contains(&(self.ctx.path.clone(), at))
        {
            Py::atom(format!("_js_xp_parsed({})", py.code))
        } else {
            py
        }
    }

    fn note_bind(&mut self, name: &str, init: Option<&Expression<'_>>) {
        if let Some(at) = init.and_then(|e| self.allocation(e)) {
            self.reflect_binds.literal(name, at);
            return;
        }
        match init.map(strip) {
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

    /// J105-EV3: `{...f}` in a module that names `Symbol`, `f` a function or a `new` result: what it holds under a
    /// symbol key puts the unit on no fallback (J105-TF2X row 4), and the copy takes it.
    pub(super) fn spreads_symbols(&self, o: &ObjectExpression<'_>) -> bool {
        self.reflect_binds.makes_symbols
            && o.properties.iter().any(|p| {
                let ObjectPropertyKind::SpreadProperty(s) = p else {
                    return false;
                };
                match self.reflect_recv(&s.argument) {
                    crate::reflect::Recv::Instance => true,
                    crate::reflect::Recv::Name(name) => self.reflect_binds.fresh.contains(&name),
                    _ => false,
                }
            })
    }

    /// J105-RF1 (`reflect.rs`): what a reflective write's receiver is.
    pub(super) fn reflect_recv(&self, e: &Expression<'_>) -> crate::reflect::Recv {
        use crate::reflect::Recv;
        if let Some(at) = self.allocation(e) {
            return Recv::Literal(at);
        }
        match strip(e) {
            Expression::ThisExpression(_) if self.class_ctx.is_some() => Recv::Instance,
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
            span,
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
        self.note_defining_call(method, c); // J105-LM7c, J105-LMF6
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

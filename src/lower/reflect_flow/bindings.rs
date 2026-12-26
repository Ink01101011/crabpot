//! J105-G1CXa (`reflect_flow.rs`): what binds a name: declarations, patterns, parameters, functions, classes and
//! assignment targets.

use oxc_ast::ast::*;
use oxc_span::GetSpan;

use super::*;

impl<'a> Walk<'a> {
    /// `pattern` declares its names; the value bound flows from `source` (`None`: unknown).
    pub(super) fn bind(
        &mut self,
        p: &'a BindingPattern<'a>,
        var: bool,
        source: Option<usize>,
    ) -> Use {
        match p {
            BindingPattern::BindingIdentifier(id) => {
                let n = self.declare(id.name.as_str(), var);
                if let Some(s) = source {
                    self.edge(s, n);
                }
                Use::node(n)
            }
            BindingPattern::AssignmentPattern(a) => {
                let to = self.bind(&a.left, var, source);
                self.expr(&a.right, to);
                to
            }
            BindingPattern::ObjectPattern(o) => {
                let whole = self.taken_apart(source);
                let mut flags = 0;
                for property in &o.properties {
                    flags |= self.pattern_key(&property.key, property.computed);
                    self.bind_part(&property.value, var, whole);
                }
                if let Some(rest) = &o.rest {
                    self.bind_part(&rest.argument, var, whole);
                    flags |= READ;
                }
                self.taken(flags, source, whole)
            }
            BindingPattern::ArrayPattern(a) => {
                let whole = self.taken_apart(source);
                for element in a.elements.iter().flatten() {
                    self.bind_part(element, var, whole);
                }
                if let Some(rest) = &a.rest {
                    self.bind_part(&rest.argument, var, whole);
                }
                self.taken(ITER, source, whole)
            }
        }
    }

    /// J105-G1K: the node of what a pattern takes apart (`Walk::whole`).
    fn taken_apart(&mut self, source: Option<usize>) -> Option<usize> {
        let whole = self.typed.then(|| self.make(None, Use::SAFE))?;
        if let Some(s) = source {
            self.edge(s, whole);
        }
        Some(whole)
    }

    /// `p`, in a pattern, binds something unknown out of `whole`.
    fn bind_part(&mut self, p: &'a BindingPattern<'a>, var: bool, whole: Option<usize>) {
        let other = self.make(Some(Made::Other), Use::SAFE);
        self.parts.extend(whole.map(|w| (w, other)));
        self.bind(p, var, Some(other));
    }

    /// A pattern took its value apart, with these uses.
    fn taken(&mut self, flags: u16, source: Option<usize>, node: Option<usize>) -> Use {
        if let Some(s) = source {
            self.nodes[s].flags |= flags;
        }
        Use { flags, node }
    }

    /// The key of an object pattern: what reading it is to the object.
    pub(super) fn pattern_key(&mut self, key: &'a PropertyKey<'a>, computed: bool) -> u16 {
        if let Some(e) = key.as_expression().filter(|_| computed) {
            self.expr(e, Use::flag(COERCE));
            return READ;
        }
        let name = key_name(key);
        if name == "constructor" {
            self.any_made(0);
        }
        // `const { Object: O } = globalThis`: a reflective builtin the graph does not follow.
        if let Some(name) = reflective_global(name) {
            let at = key.span().start;
            self.make(Some(Made::Builtin(at, Some(name))), Use::flag(ESC));
        }
        if READING.contains(&name) { 0 } else { READ }
    }

    pub(super) fn params(&mut self, params: &'a FormalParameters<'a>) -> (Vec<usize>, bool) {
        let mut nodes = Vec::new();
        for p in &params.items {
            self.opaque |= !p.decorators.is_empty();
            let untyped = self.untyped(p.type_annotation.as_deref());
            let n = self.make(Some(Made::Other), Use::flag(untyped));
            nodes.push(n);
            let to = self.bind(&p.pattern, true, Some(n));
            self.note_any(p.type_annotation.as_deref(), to);
            // J105-PT1: a parameter property hands the parameter to a field.
            if (p.accessibility.is_some() || p.readonly || p.r#override)
                && let Some(binding) = to.node
            {
                self.nodes[binding].flags |= ESC | HANDED;
            }
            if let Some(init) = &p.initializer {
                self.expr(init, to);
            }
        }
        if let Some(rest) = &params.rest {
            let n = self.make(Some(Made::Other), Use::SAFE);
            self.bind(&rest.rest.argument, true, Some(n));
        }
        (nodes, params.rest.is_some())
    }

    /// A function's body. With an expression among the parameters its bindings have a scope of their own
    /// (J105-G1F): what the parameters read is never the body's; a `var` named like a parameter starts
    /// with its value.
    fn body(&mut self, params: &'a FormalParameters<'a>, stmts: &'a [Statement<'a>]) {
        let plain = |p: &FormalParameter<'_>| {
            p.initializer.is_none() && matches!(p.pattern, BindingPattern::BindingIdentifier(_))
        };
        if params.items.iter().all(plain) {
            return self.stmts(stmts);
        }
        let outer = self.open(true);
        self.stmts(stmts);
        let own = self.scopes[self.scope].names.iter();
        let params = &self.scopes[outer].names;
        let mut both: Vec<(usize, usize)> = own
            .filter_map(|(name, n)| Some((*params.get(name)?, *n)))
            .collect();
        both.sort_unstable();
        for (param, n) in both {
            self.edge(param, n);
        }
        self.scope = outer;
    }

    pub(super) fn function(&mut self, f: &'a Function<'a>, to: Use) {
        let static_this = std::mem::take(&mut self.static_next);
        let Some(body) = &f.body else { return };
        let static_this = std::mem::replace(&mut self.static_this, static_this);
        let id = self.functions.len();
        self.functions.push(Called {
            params: Vec::new(),
            loose: Vec::new(),
            rest: false,
            arguments: false,
        });
        self.value(Made::Function(id), to);
        let before = self.open(true);
        if let Some(name) = f.id.as_ref().filter(|_| f.is_expression()) {
            // Its own name, in a scope around its parameters.
            let n = self.declare_in(self.scope, name.name.as_str());
            self.make(Some(Made::Function(id)), Use::node(n));
            self.open(true);
        }
        self.around.push(id);
        let (params, rest) = self.params(&f.params);
        self.note_given(&f.params);
        self.functions[id].params = params;
        self.note_params(id, &f.params);
        self.functions[id].rest = rest;
        self.body(&f.params, &body.statements);
        self.around.pop();
        self.static_this = static_this;
        self.scope = before;
    }

    pub(super) fn arrow(&mut self, f: &'a ArrowFunctionExpression<'a>, to: Use) {
        let id = self.functions.len();
        self.functions.push(Called {
            params: Vec::new(),
            loose: Vec::new(),
            rest: false,
            arguments: false,
        });
        self.value(Made::Function(id), to);
        let before = self.open(true);
        let (params, rest) = self.params(&f.params);
        self.functions[id].params = params;
        self.note_params(id, &f.params);
        self.functions[id].rest = rest;
        match &f.body {
            ArrowFunctionBody::FunctionBody(body) => self.body(&f.params, &body.statements),
            body => match body.as_expression() {
                Some(e) => self.expr(e, Use::flag(ESC)),
                None => self.opaque = true,
            },
        }
        self.scope = before;
    }

    pub(super) fn class(&mut self, c: &'a Class<'a>, declared: bool) {
        self.opaque |= !c.decorators.is_empty();
        if let Some(id) = &c.id
            && declared
        {
            let n = self.declare(id.name.as_str(), false);
            self.classes.insert(n, id.name.as_str());
            self.make(Some(Made::Class), Use::node(n));
        }
        if let Some(heritage) = &c.heritage {
            let flags = ESC | direct(&heritage.expression);
            self.expr(&heritage.expression, Use::flag(flags));
        }
        let before = self.open(false);
        if let Some(id) = &c.id {
            let n = self.declare(id.name.as_str(), false);
            self.classes.insert(n, id.name.as_str());
            self.make(Some(Made::Class), Use::node(n));
        }
        for element in &c.body.body {
            // A field's value and a static block run in a function of their own.
            let around = self.open(true);
            match element {
                ClassElement::StaticBlock(b) => self.stmts(&b.body),
                ClassElement::MethodDefinition(m) => {
                    self.opaque |= !m.decorators.is_empty();
                    self.key(&m.key, m.computed);
                    self.static_next = m.r#static;
                    self.function(&m.value, Use::SAFE);
                }
                ClassElement::PropertyDefinition(p) => {
                    self.opaque |= !p.decorators.is_empty();
                    self.key(&p.key, p.computed);
                    if let Some(value) = &p.value {
                        self.expr(value, Use::flag(ESC));
                    }
                }
                ClassElement::AccessorProperty(_) => self.opaque = true,
                ClassElement::TSIndexSignature(_) => {}
            }
            self.scope = around;
        }
        self.scope = before;
    }

    pub(super) fn key(&mut self, key: &'a PropertyKey<'a>, computed: bool) {
        if let Some(e) = key.as_expression().filter(|_| computed) {
            self.expr(e, Use::flag(COERCE));
        }
    }

    /// Where the value written to `t` goes. `hook`: it may be a function that reads `this`;
    /// `span`: the assignment, whose computed-key write `reflect::plan` asks about.
    pub(super) fn target(
        &mut self,
        t: &'a AssignmentTarget<'a>,
        hook: bool,
        span: Option<(u32, u32)>,
    ) -> Use {
        if let Some(m) = t.as_member_expression() {
            // A target of a pattern is filed under itself.
            let own = m.span();
            let filed = span.unwrap_or((own.start, own.end));
            self.member_write(m, hook, Some(filed), span.is_some());
            return Use::flag(ESC);
        }
        match t {
            AssignmentTarget::AssignmentTargetIdentifier(id) => self.write_name(id.name.as_str()),
            AssignmentTarget::TSAsExpression(e) => self.cast_target(&e.expression, hook),
            AssignmentTarget::TSSatisfiesExpression(e) => self.cast_target(&e.expression, hook),
            AssignmentTarget::TSNonNullExpression(e) => self.cast_target(&e.expression, hook),
            AssignmentTarget::TSTypeAssertion(e) => self.cast_target(&e.expression, hook),
            AssignmentTarget::ObjectAssignmentTarget(o) => {
                let node = self.taken_apart(None);
                let mut flags = 0;
                for property in &o.properties {
                    match property {
                        AssignmentTargetProperty::AssignmentTargetPropertyIdentifier(p) => {
                            let to = self.write_name(p.binding.name.as_str());
                            self.part(node, to);
                            if let Some(init) = &p.init {
                                self.expr(init, to);
                            }
                            flags |= READ;
                        }
                        AssignmentTargetProperty::AssignmentTargetPropertyProperty(p) => {
                            flags |= self.pattern_key(&p.name, p.computed);
                            self.target_default(&p.binding, node);
                        }
                    }
                }
                if let Some(rest) = &o.rest {
                    let to = self.target(&rest.target, true, None);
                    self.part(node, to);
                    flags |= READ;
                }
                Use { flags, node }
            }
            AssignmentTarget::ArrayAssignmentTarget(a) => {
                let node = self.taken_apart(None);
                for element in a.elements.iter().flatten() {
                    self.target_default(element, node);
                }
                if let Some(rest) = &a.rest {
                    let to = self.target(&rest.target, true, None);
                    self.part(node, to);
                }
                Use { flags: ITER, node }
            }
            _ => {
                self.opaque = true;
                Use::flag(ESC)
            }
        }
    }

    pub(super) fn cast_target(&mut self, e: &'a Expression<'a>, hook: bool) -> Use {
        match strip(e) {
            Expression::Identifier(id) => self.write_name(id.name.as_str()),
            e => match e.as_member_expression() {
                Some(m) => {
                    self.member_write(m, hook, None, true);
                    Use::flag(ESC)
                }
                None => {
                    self.opaque = true;
                    Use::flag(ESC)
                }
            },
        }
    }

    fn target_default(&mut self, t: &'a AssignmentTargetMaybeDefault<'a>, whole: Option<usize>) {
        let (target, init) = match t {
            AssignmentTargetMaybeDefault::AssignmentTargetWithDefault(d) => {
                (&d.binding, Some(&d.init))
            }
            t => match t.as_assignment_target() {
                Some(target) => (target, None),
                None => {
                    self.opaque = true;
                    return;
                }
            },
        };
        let to = self.target(target, true, None);
        self.part(whole, to);
        if let Some(init) = init {
            self.expr(init, to);
        }
    }

    pub(super) fn member_write(
        &mut self,
        m: &'a MemberExpression<'a>,
        hook: bool,
        span: Option<(u32, u32)>,
        assigned: bool,
    ) {
        match m {
            MemberExpression::StaticMemberExpression(s) => {
                let flags = write_flags(s.property.name.as_str(), hook);
                self.expr(&s.object, Use::flag(flags));
            }
            MemberExpression::ComputedMemberExpression(c) => {
                if let Expression::StringLiteral(key) = strip(&c.expression) {
                    let flags = write_flags(key.value.as_str().unwrap_or(""), hook);
                    self.expr(&c.object, Use::flag(flags));
                    return;
                }
                let object = self.make(None, Use::flag(READ));
                self.expr(&c.object, Use::node(object));
                let key = self.make(None, Use::flag(COERCE));
                self.expr(&c.expression, Use::node(key));
                self.index_given(c);
                let untyped = !self.typed || self.any_key(&c.expression);
                self.keyed.push(KeyedWrite {
                    key,
                    untyped,
                    object,
                    hook,
                    span,
                    assigned,
                });
            }
            MemberExpression::PrivateFieldExpression(p) => self.expr(&p.object, Use::SAFE),
        }
    }
}

/// What writing the property `key` is to its object.
fn write_flags(key: &str, hook: bool) -> u16 {
    READ | if key == "__proto__" { ESC } else { 0 } | if hook && is_hook(key) { HOOK } else { 0 }
}

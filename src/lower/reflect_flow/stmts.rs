//! J105-G1CXa (`reflect_flow.rs`): statements.

use oxc_ast::ast::*;

use super::*;

impl<'a> Walk<'a> {
    pub(super) fn stmts(&mut self, stmts: &'a [Statement<'a>]) {
        for s in stmts {
            self.stmt(s);
        }
    }

    pub(super) fn block(&mut self, stmts: &'a [Statement<'a>]) {
        let before = self.open(false);
        self.stmts(stmts);
        self.scope = before;
    }

    pub(super) fn var(&mut self, v: &'a VariableDeclaration<'a>) {
        if v.declare {
            return;
        }
        let var = v.kind == VariableDeclarationKind::Var;
        for d in &v.declarations {
            let to = self.bind(&d.id, var, None);
            self.note_any(d.type_annotation.as_deref(), to);
            if let Some(init) = &d.init {
                let untyped = self.untyped(d.type_annotation.as_deref());
                let to = Use {
                    flags: to.flags | untyped,
                    ..to
                };
                self.expr(init, to);
            }
        }
    }

    pub(super) fn function_decl(&mut self, f: &'a Function<'a>) {
        if f.declare || f.body.is_none() {
            return;
        }
        let Some(id) = &f.id else {
            self.function(f, Use::SAFE);
            return;
        };
        let n = self.declare(id.name.as_str(), false);
        if !self.scopes[self.scope].function {
            // Sloppy code also binds the name in the function around: not followed there.
            let outer = self.declare(id.name.as_str(), true);
            self.nodes[outer].flags |= ESC;
            self.make(Some(Made::Other), Use::node(outer));
        }
        self.function(f, Use::node(n));
    }

    pub(super) fn decl(&mut self, d: &'a Declaration<'a>) {
        match d {
            Declaration::VariableDeclaration(v) => self.var(v),
            Declaration::FunctionDeclaration(f) => self.function_decl(f),
            Declaration::ClassDeclaration(c) => {
                if !c.declare {
                    self.class(c, true);
                }
            }
            Declaration::TSTypeAliasDeclaration(_) | Declaration::TSInterfaceDeclaration(_) => {}
            _ => self.opaque = true,
        }
    }

    /// The head of a for-in or for-of: each round binds a value of kind `made`.
    /// Answers its node.
    pub(super) fn head(&mut self, left: &'a ForStatementLeft<'a>, made: Made) -> usize {
        let source = self.make(Some(made), Use::SAFE);
        match left {
            ForStatementLeft::VariableDeclaration(v) => {
                let var = v.kind == VariableDeclarationKind::Var;
                for d in &v.declarations {
                    let to = self.bind(&d.id, var, Some(source));
                    if let Some(init) = &d.init {
                        self.expr(init, to);
                    }
                }
            }
            left => match left.as_assignment_target() {
                Some(t) => {
                    let to = self.target(t, false, None);
                    self.nodes[source].flags |= to.flags;
                    if let Some(n) = to.node {
                        self.edge(source, n);
                    }
                }
                None => self.opaque = true,
            },
        }
        source
    }

    pub(super) fn stmt(&mut self, s: &'a Statement<'a>) {
        match s {
            Statement::BlockStatement(b) => self.block(&b.body),
            Statement::BreakStatement(_)
            | Statement::ContinueStatement(_)
            | Statement::DebuggerStatement(_)
            | Statement::EmptyStatement(_)
            | Statement::ExportAllDeclaration(_) => {}
            Statement::DoWhileStatement(w) => {
                self.block(std::slice::from_ref(&w.body));
                self.expr(&w.test, Use::SAFE);
            }
            Statement::WhileStatement(w) => {
                self.expr(&w.test, Use::SAFE);
                self.block(std::slice::from_ref(&w.body));
            }
            Statement::ExpressionStatement(e) => self.expr(&e.expression, Use::SAFE),
            Statement::ForInStatement(f) => {
                let before = self.open(false);
                self.head(&f.left, Made::Primitive);
                self.expr(&f.right, Use::SAFE);
                self.block(std::slice::from_ref(&f.body));
                self.scope = before;
            }
            Statement::ForOfStatement(f) => {
                let before = self.open(false);
                let each = self.head(&f.left, Made::Other);
                let node = self.whole(Use::node(each));
                self.parts.extend(node.map(|whole| (whole, each)));
                self.expr(&f.right, Use { flags: ITER, node });
                self.block(std::slice::from_ref(&f.body));
                self.scope = before;
            }
            Statement::ForStatement(f) => {
                let before = self.open(false);
                match &f.init {
                    Some(ForStatementInit::VariableDeclaration(v)) => self.var(v),
                    Some(init) => match init.as_expression() {
                        Some(e) => self.expr(e, Use::SAFE),
                        None => self.opaque = true,
                    },
                    None => {}
                }
                for e in [&f.test, &f.update].into_iter().flatten() {
                    self.expr(e, Use::SAFE);
                }
                self.block(std::slice::from_ref(&f.body));
                self.scope = before;
            }
            Statement::IfStatement(i) => {
                self.expr(&i.test, Use::SAFE);
                self.block(std::slice::from_ref(&i.consequent));
                if let Some(alternate) = &i.alternate {
                    self.block(std::slice::from_ref(alternate));
                }
            }
            Statement::LabeledStatement(l) => self.stmt(&l.body),
            Statement::ReturnStatement(r) => {
                if let Some(argument) = &r.argument {
                    self.expr(argument, Use::flag(ESC));
                }
            }
            Statement::SwitchStatement(sw) => {
                self.expr(&sw.discriminant, Use::SAFE);
                let before = self.open(false);
                for case in &sw.cases {
                    if let Some(test) = &case.test {
                        self.expr(test, Use::SAFE);
                    }
                    self.stmts(&case.consequent);
                }
                self.scope = before;
            }
            Statement::ThrowStatement(t) => self.expr(&t.argument, Use::flag(ESC)),
            Statement::TryStatement(t) => {
                self.block(&t.block.body);
                if let Some(handler) = &t.handler {
                    let before = self.open(false);
                    if let Some(param) = &handler.param {
                        let other = self.make(Some(Made::Other), Use::SAFE);
                        self.bind(&param.pattern, false, Some(other));
                    }
                    self.block(&handler.body.body);
                    self.scope = before;
                }
                if let Some(finalizer) = &t.finalizer {
                    self.block(&finalizer.body);
                }
            }
            Statement::ImportDeclaration(i) => {
                for specifier in i.specifiers.iter().flatten() {
                    let name = specifier.local().name.as_str();
                    let n = self.declare(name, false);
                    self.classes.insert(n, name);
                    self.imports.insert(n);
                    if let ImportDeclarationSpecifier::ImportNamespaceSpecifier(_) = specifier {
                        self.namespaces.insert(n);
                    }
                    self.nodes[n].flags |= ESC;
                    self.make(Some(Made::Other), Use::node(n));
                }
            }
            Statement::ExportDefaultDeclaration(e) => match &e.declaration {
                ExportDefaultDeclarationKind::FunctionDeclaration(f) => self.function_decl(f),
                ExportDefaultDeclarationKind::ClassDeclaration(c) => self.class(c, true),
                ExportDefaultDeclarationKind::TSInterfaceDeclaration(_) => {}
                kind => match kind.as_expression() {
                    Some(e) => self.expr(e, Use::flag(ESC | direct(e))),
                    None => self.opaque = true,
                },
            },
            Statement::ExportDeclaration(e) => {
                self.decl(&e.declaration);
                let mut names = Vec::new();
                match &e.declaration {
                    Declaration::VariableDeclaration(v) => {
                        for d in &v.declarations {
                            pattern_names(&d.id, &mut names);
                        }
                    }
                    Declaration::FunctionDeclaration(f) => {
                        names.extend(f.id.as_ref().map(|id| id.name.as_str()));
                    }
                    _ => {}
                }
                for name in names {
                    self.reads
                        .push((name, self.scope, Use::flag(ESC | DIRECT), 0));
                }
            }
            Statement::ExportNamedDeclaration(e) => {
                for s in &e.specifiers {
                    let name = match &s.local {
                        ModuleExportName::IdentifierName(id) => id.name.as_str(),
                        ModuleExportName::IdentifierReference(id) => id.name.as_str(),
                        ModuleExportName::StringLiteral(_) => continue,
                    };
                    self.reads
                        .push((name, self.scope, Use::flag(ESC | DIRECT), 0));
                }
            }
            Statement::TSExportAssignment(a) => self.expr(&a.expression, Use::flag(ESC)),
            s => match s.as_declaration() {
                Some(d) => self.decl(d),
                None => self.opaque = true,
            },
        }
    }
}

fn pattern_names<'a>(p: &'a BindingPattern<'a>, out: &mut Vec<&'a str>) {
    match p {
        BindingPattern::BindingIdentifier(id) => out.push(id.name.as_str()),
        BindingPattern::AssignmentPattern(a) => pattern_names(&a.left, out),
        BindingPattern::ObjectPattern(o) => {
            for p in &o.properties {
                pattern_names(&p.value, out);
            }
            if let Some(rest) = &o.rest {
                pattern_names(&rest.argument, out);
            }
        }
        BindingPattern::ArrayPattern(a) => {
            for p in a.elements.iter().flatten() {
                pattern_names(p, out);
            }
            if let Some(rest) = &a.rest {
                pattern_names(&rest.argument, out);
            }
        }
    }
}

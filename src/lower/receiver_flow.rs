//! J105-LMF5: the receivers of a module that are proven neither `null` nor `undefined` by the program's own
//! order, for `receiver.rs`: `v.m(<args>)` where `v` is bound once to a value that is never nullish
//! (`const seen = new Set()`), or where every way to the call has read a member of `v` (which throws for a
//! nullish `v`) or tested it (`if (!v) return`). It is a walk of the syntax, once a round: a form it does
//! not know proves nothing. That nothing assigns a binding `Proof::Seen` names is the reader's to ask.

use std::collections::{HashMap, HashSet};

use oxc_ast::ast::*;
use oxc_span::Span;

use super::control::exits;
use super::receiver::solid_shape;
use super::strip;

/// Why a receiver is not nullish.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Proof {
    /// A `const` bound to a value that is never nullish.
    Bound,
    /// Read, tested or bound so before: it holds for a binding nothing assigns again.
    Seen { declared: bool },
}

/// What is proven of the names here. What a scope changes is written down as it goes (`log`), so that leaving the scope
/// costs what it changed, not what is proven around it.
#[derive(Default)]
struct Env {
    /// `Proof::Seen { declared: false }`, which a hoisted function does not take over (`Walk::hoisted`).
    seen: HashMap<String, Proof>,
    /// Every other proof. A name is in one of the two at most.
    fixed: HashMap<String, Proof>,
    /// Each change, with what the name had before.
    log: Vec<(String, Option<Proof>)>,
}

impl Env {
    fn get(&self, name: &str) -> Option<Proof> {
        self.fixed
            .get(name)
            .or_else(|| self.seen.get(name))
            .copied()
    }

    fn put(&mut self, name: &str, proof: Option<Proof>) {
        let (into, from) = match proof {
            Some(Proof::Seen { declared: false }) | None => (&mut self.seen, &mut self.fixed),
            Some(_) => (&mut self.fixed, &mut self.seen),
        };
        from.remove(name);
        match proof {
            Some(proof) => into.insert(name.to_string(), proof),
            None => into.remove(name),
        };
    }

    /// `name` has `proof` from here on; answers what it had.
    fn set(&mut self, name: &str, proof: Option<Proof>) -> Option<Proof> {
        let had = self.get(name);
        if had != proof {
            self.log.push((name.to_string(), had));
            self.put(name, proof);
        }
        had
    }

    /// Undo every change since `log` had `mark` entries: what the names changed since then had last.
    fn leave(&mut self, mark: usize) -> HashMap<String, Option<Proof>> {
        let mut last = HashMap::new();
        while self.log.len() > mark
            && let Some((name, had)) = self.log.pop()
        {
            if !last.contains_key(&name) {
                last.insert(name.clone(), self.get(&name));
            }
            self.put(&name, had);
        }
        last
    }
}

/// The global constructors that answer `instanceof` as `Function.prototype[Symbol.hasInstance]` does: false of
/// a value that is no object. A constructor of the program's own may answer true of `null`.
const PLAIN: &[&str] = &[
    "AggregateError",
    "Array",
    "ArrayBuffer",
    "BigInt64Array",
    "BigUint64Array",
    "Boolean",
    "Buffer",
    "DataView",
    "Date",
    "Error",
    "EvalError",
    "Float32Array",
    "Float64Array",
    "Function",
    "Int16Array",
    "Int32Array",
    "Int8Array",
    "Map",
    "Number",
    "Object",
    "Promise",
    "RangeError",
    "ReferenceError",
    "RegExp",
    "Set",
    "String",
    "SyntaxError",
    "TypeError",
    "URIError",
    "URL",
    "URLSearchParams",
    "Uint16Array",
    "Uint32Array",
    "Uint8Array",
    "Uint8ClampedArray",
    "WeakMap",
    "WeakRef",
    "WeakSet",
];

/// The proven receivers of `program`, by the span start of the name.
pub(super) fn solid_receivers(program: &Program<'_>, src: &str) -> HashMap<u32, Proof> {
    let mut walk = Walk {
        src,
        env: Env::default(),
        bound: Vec::new(),
        banned: HashSet::new(),
        found: HashMap::new(),
        again: false,
    };
    let vars = walk.vars(&program.body, &[]);
    walk.shadow(&vars);
    walk.list(&program.body);
    walk.found
}

struct Walk<'s> {
    src: &'s str,
    env: Env,
    /// The names bound here, the nearest last, each with whether it is a class that answers `instanceof` as
    /// `PLAIN`'s do.
    bound: Vec<(String, bool)>,
    /// Names something other than an assignment may bind again: two `var`s, a `var` and a parameter,
    /// a parameter of a function that names `arguments`.
    banned: HashSet<String>,
    found: HashMap<u32, Proof>,
    /// An expression is walked again for what it proves (`when`), with names it had not proven yet
    /// when it ran: no receiver in it is marked.
    again: bool,
}

fn names(p: &BindingPattern<'_>, out: &mut Vec<String>) {
    match p {
        BindingPattern::BindingIdentifier(id) => out.push(id.name.to_string()),
        BindingPattern::ObjectPattern(o) => {
            o.properties.iter().for_each(|p| names(&p.value, out));
            o.rest.iter().for_each(|r| names(&r.argument, out));
        }
        BindingPattern::ArrayPattern(a) => {
            a.elements.iter().flatten().for_each(|p| names(p, out));
            a.rest.iter().for_each(|r| names(&r.argument, out));
        }
        BindingPattern::AssignmentPattern(a) => names(&a.left, out),
    }
}

/// Every name the `var`s of `s` bind (not a nested function's), once per declarator.
fn var_names(s: &Statement<'_>, out: &mut Vec<String>) {
    let mut of = |d: &VariableDeclaration<'_>| {
        if d.kind.is_var() {
            d.declarations.iter().for_each(|d| names(&d.id, out));
        }
    };
    match s {
        Statement::VariableDeclaration(d) => of(d),
        Statement::ExportDeclaration(e) => {
            if let Declaration::VariableDeclaration(d) = &e.declaration {
                of(d);
            }
        }
        Statement::BlockStatement(b) => b.body.iter().for_each(|s| var_names(s, out)),
        Statement::IfStatement(i) => {
            var_names(&i.consequent, out);
            i.alternate.iter().for_each(|s| var_names(s, out));
        }
        Statement::ForStatement(f) => {
            if let Some(ForStatementInit::VariableDeclaration(d)) = &f.init {
                of(d);
            }
            var_names(&f.body, out);
        }
        Statement::ForInStatement(f) => {
            if let ForStatementLeft::VariableDeclaration(d) = &f.left {
                of(d);
            }
            var_names(&f.body, out);
        }
        Statement::ForOfStatement(f) => {
            if let ForStatementLeft::VariableDeclaration(d) = &f.left {
                of(d);
            }
            var_names(&f.body, out);
        }
        Statement::WhileStatement(w) => var_names(&w.body, out),
        Statement::DoWhileStatement(w) => var_names(&w.body, out),
        Statement::LabeledStatement(l) => var_names(&l.body, out),
        Statement::SwitchStatement(sw) => sw
            .cases
            .iter()
            .flat_map(|c| &c.consequent)
            .for_each(|s| var_names(s, out)),
        Statement::TryStatement(t) => {
            t.block.body.iter().for_each(|s| var_names(s, out));
            let rest = t.handler.iter().map(|h| &h.body).chain(&t.finalizer);
            rest.flat_map(|b| &b.body).for_each(|s| var_names(s, out));
        }
        _ => {}
    }
}

fn declaration<'b, 'a>(s: &'b Statement<'a>) -> Option<&'b Declaration<'a>> {
    match s {
        Statement::ExportDeclaration(e) => Some(&e.declaration),
        _ => s.as_declaration(),
    }
}

impl Walk<'_> {
    /// The `var` names of a body, those bound twice banned.
    fn vars(&mut self, body: &[Statement<'_>], params: &[String]) -> Vec<String> {
        let mut vars = Vec::new();
        body.iter().for_each(|s| var_names(s, &mut vars));
        let mut once: HashSet<&String> = params.iter().collect();
        let twice = vars.iter().filter(|v| !once.insert(v));
        let twice: Vec<String> = twice.cloned().collect();
        self.banned.extend(twice);
        vars
    }

    fn shadow(&mut self, names: &[String]) {
        names.iter().for_each(|n| {
            self.env.set(n, None);
            self.bound.push((n.clone(), false));
        });
    }

    /// `<v> instanceof <e>` is false of `null` and `undefined`: `e` names a constructor of `PLAIN`, or a class
    /// declared here that has no own `Symbol.hasInstance`.
    fn plain(&self, e: &Expression<'_>) -> bool {
        let Expression::Identifier(id) = strip(e) else {
            return false;
        };
        match self.bound.iter().rfind(|(n, _)| *n == id.name.as_str()) {
            Some((_, plain)) => *plain,
            None => PLAIN.contains(&id.name.as_str()),
        }
    }

    /// The class `c` neither has nor inherits a static member whose name is computed (`[Symbol.hasInstance]`).
    fn plain_class(&self, c: &Class<'_>) -> bool {
        let computed = c.body.body.iter().any(|element| match element {
            ClassElement::MethodDefinition(m) => m.r#static && m.computed,
            ClassElement::PropertyDefinition(p) => p.r#static && p.computed,
            ClassElement::AccessorProperty(p) => p.r#static && p.computed,
            _ => false,
        });
        !computed && c.heritage.iter().all(|h| self.plain(&h.expression))
    }

    /// Run `f`; what it proves does not hold after it. Answers what the names it changed had at its end.
    fn scoped(&mut self, f: impl FnOnce(&mut Self)) -> HashMap<String, Option<Proof>> {
        let mark = self.env.log.len();
        let bound = self.bound.len();
        f(self);
        self.bound.truncate(bound);
        self.env.leave(mark)
    }

    /// `e` is not nullish from here on, when it is a name.
    fn see(&mut self, e: &Expression<'_>) {
        if let Expression::Identifier(id) = strip(e)
            && !self.banned.contains(id.name.as_str())
        {
            let name = id.name.as_str();
            if self.env.get(name).is_none() {
                self.env.set(name, Some(Proof::Seen { declared: false }));
            }
        }
    }

    /// A list of statements with its own `let`, `const`, class and function names.
    fn list(&mut self, body: &[Statement<'_>]) {
        let mut own = Vec::new();
        let mut solid = Vec::new();
        let mut classes = Vec::new();
        for s in body {
            match s {
                Statement::ImportDeclaration(i) => {
                    let specifiers = i.specifiers.iter().flatten();
                    own.extend(specifiers.map(|s| s.local().name.to_string()));
                }
                Statement::ExportDefaultDeclaration(e) => match &e.declaration {
                    ExportDefaultDeclarationKind::FunctionDeclaration(f) => {
                        own.extend(f.id.iter().map(|id| id.name.to_string()));
                    }
                    ExportDefaultDeclarationKind::ClassDeclaration(c) => classes.push(&**c),
                    _ => {}
                },
                _ => {}
            }
            match declaration(s) {
                Some(Declaration::VariableDeclaration(d)) if !d.kind.is_var() => {
                    for d1 in &d.declarations {
                        names(&d1.id, &mut own);
                        if let BindingPattern::BindingIdentifier(id) = &d1.id
                            && d1.init.as_ref().is_some_and(solid_shape)
                        {
                            let proof = match d.kind.is_const() {
                                true => Proof::Bound,
                                false => Proof::Seen { declared: true },
                            };
                            solid.push((id.name.to_string(), proof));
                        }
                    }
                }
                Some(Declaration::FunctionDeclaration(f)) => {
                    own.extend(f.id.iter().map(|id| id.name.to_string()));
                }
                Some(Declaration::ClassDeclaration(c)) => classes.push(&**c),
                Some(other) => own.extend(other.id().map(|id| id.name.to_string())),
                None => {}
            }
        }
        let bound = self.bound.len();
        self.bound.extend(own.iter().map(|n| (n.clone(), false)));
        for c in classes {
            if let Some(id) = &c.id {
                let plain = self.plain_class(c);
                self.bound.push((id.name.to_string(), plain));
                own.push(id.name.to_string());
            }
        }
        let outer: Vec<_> = own
            .iter()
            .map(|n| (n.clone(), self.env.set(n, None)))
            .collect();
        for (name, proof) in solid {
            self.env.set(&name, Some(proof));
        }
        body.iter().for_each(|s| self.statement(s));
        self.bound.truncate(bound);
        for (name, proof) in outer {
            self.env.set(&name, proof);
        }
    }

    fn statement(&mut self, s: &Statement<'_>) {
        match s {
            Statement::ExpressionStatement(e) => self.expr(&e.expression),
            Statement::ReturnStatement(r) => r.argument.iter().for_each(|e| self.expr(e)),
            Statement::ThrowStatement(t) => self.expr(&t.argument),
            Statement::BlockStatement(b) => self.list(&b.body),
            Statement::IfStatement(i) => {
                self.expr(&i.test);
                let yes = self.scoped(|w| {
                    w.when(&i.test, true);
                    w.statement(&i.consequent);
                });
                let no = self.scoped(|w| {
                    w.when(&i.test, false);
                    i.alternate.iter().for_each(|s| w.statement(s));
                });
                let gone = |s: Option<&Statement<'_>>| s.is_some_and(exits);
                let kept = match (gone(Some(&i.consequent)), gone(i.alternate.as_ref())) {
                    (true, _) => no,
                    (_, true) => yes,
                    // What both ways prove, as the first has it.
                    _ => {
                        let of = |way: &HashMap<_, Option<Proof>>, name: &String| {
                            way.get(name).copied().unwrap_or(self.env.get(name))
                        };
                        let both = |n: &String| of(&yes, n).filter(|_| of(&no, n).is_some());
                        let names = yes.keys().chain(no.keys());
                        names.map(|n| (n.clone(), both(n))).collect()
                    }
                };
                for (name, proof) in kept {
                    self.env.set(&name, proof);
                }
            }
            Statement::ForStatement(f) => {
                self.scoped(|w| {
                    match &f.init {
                        Some(ForStatementInit::VariableDeclaration(d)) => w.variables(d, true),
                        Some(init) => init.as_expression().iter().for_each(|e| w.expr(e)),
                        None => {}
                    }
                    f.test.iter().for_each(|e| w.expr(e));
                    w.scoped(|w| {
                        f.test.iter().for_each(|e| w.when(e, true));
                        w.statement(&f.body);
                    });
                    f.update.iter().for_each(|e| w.expr(e));
                });
            }
            Statement::ForInStatement(f) => self.each(&f.left, &f.right, &f.body),
            Statement::ForOfStatement(f) => self.each(&f.left, &f.right, &f.body),
            Statement::WhileStatement(l) => {
                self.expr(&l.test);
                self.scoped(|w| {
                    w.when(&l.test, true);
                    w.statement(&l.body);
                });
            }
            Statement::DoWhileStatement(l) => {
                self.scoped(|w| w.statement(&l.body));
                self.scoped(|w| w.expr(&l.test));
            }
            Statement::LabeledStatement(l) => {
                self.scoped(|w| w.statement(&l.body));
            }
            Statement::SwitchStatement(sw) => {
                self.expr(&sw.discriminant);
                let mut own = Vec::new();
                for s in sw.cases.iter().flat_map(|c| &c.consequent) {
                    match declaration(s) {
                        Some(Declaration::VariableDeclaration(d)) => {
                            d.declarations.iter().for_each(|d| names(&d.id, &mut own));
                        }
                        Some(Declaration::FunctionDeclaration(f)) => {
                            own.extend(f.id.iter().map(|id| id.name.to_string()));
                        }
                        Some(Declaration::ClassDeclaration(c)) => {
                            own.extend(c.id.iter().map(|id| id.name.to_string()));
                        }
                        _ => {}
                    }
                }
                self.scoped(|w| {
                    w.shadow(&own);
                    for case in &sw.cases {
                        w.scoped(|w| {
                            case.test.iter().for_each(|e| w.expr(e));
                            case.consequent.iter().for_each(|s| w.statement(s));
                        });
                    }
                });
            }
            Statement::TryStatement(t) => {
                self.scoped(|w| w.list(&t.block.body));
                if let Some(h) = &t.handler {
                    self.scoped(|w| {
                        let mut own = Vec::new();
                        h.param.iter().for_each(|p| names(&p.pattern, &mut own));
                        w.shadow(&own);
                        w.list(&h.body.body);
                    });
                }
                t.finalizer.iter().for_each(|b| self.list(&b.body));
            }
            Statement::ExportDefaultDeclaration(e) => match &e.declaration {
                ExportDefaultDeclarationKind::FunctionDeclaration(f) => self.hoisted(f),
                ExportDefaultDeclarationKind::ClassDeclaration(c) => self.class(c),
                other => other.as_expression().iter().for_each(|e| self.expr(e)),
            },
            _ => match declaration(s) {
                Some(Declaration::VariableDeclaration(d)) => self.variables(d, false),
                Some(Declaration::FunctionDeclaration(f)) => self.hoisted(f),
                Some(Declaration::ClassDeclaration(c)) => self.class(c),
                _ => {}
            },
        }
    }

    /// A function declaration may run before what its block has proven so far: it keeps only what is
    /// bound for good.
    fn hoisted(&mut self, f: &Function<'_>) {
        let seen = std::mem::take(&mut self.env.seen);
        self.scoped(|w| w.function(f));
        self.env.seen = seen;
    }

    fn variables(&mut self, d: &VariableDeclaration<'_>, head: bool) {
        for d1 in &d.declarations {
            let init = d1.init.as_ref();
            init.iter().for_each(|e| self.expr(e));
            if head {
                let mut own = Vec::new();
                names(&d1.id, &mut own);
                self.shadow(&own);
            }
            if let (
                BindingPattern::ObjectPattern(_) | BindingPattern::ArrayPattern(_),
                Some(init),
            ) = (&d1.id, init)
            {
                self.see(init);
            }
        }
    }

    fn each(&mut self, left: &ForStatementLeft<'_>, right: &Expression<'_>, body: &Statement<'_>) {
        self.expr(right);
        self.scoped(|w| {
            if let ForStatementLeft::VariableDeclaration(d) = left {
                let mut own = Vec::new();
                d.declarations.iter().for_each(|d| names(&d.id, &mut own));
                w.shadow(&own);
            }
            w.statement(body);
        });
    }

    fn body(&mut self, params: &FormalParameters<'_>, body: &[Statement<'_>], span: Span) {
        self.scoped(|w| {
            let mut own = Vec::new();
            params
                .items
                .iter()
                .for_each(|p| names(&p.pattern, &mut own));
            params
                .rest
                .iter()
                .for_each(|r| names(&r.rest.argument, &mut own));
            w.shadow(&own);
            let text = w.src.get(span.start as usize..span.end as usize);
            if text.is_none_or(|t| t.contains("arguments")) {
                w.banned.extend(own.iter().cloned());
            }
            let vars = w.vars(body, &own);
            w.shadow(&vars);
            w.list(body);
        });
    }

    fn function(&mut self, f: &Function<'_>) {
        self.scoped(|w| {
            let own: Vec<String> = f.id.iter().map(|id| id.name.to_string()).collect();
            w.shadow(&own);
            if let Some(body) = &f.body {
                w.body(&f.params, &body.statements, f.span);
            }
        });
    }

    fn class(&mut self, c: &Class<'_>) {
        c.heritage.iter().for_each(|h| self.expr(&h.expression));
        self.scoped(|w| {
            let own: Vec<String> = c.id.iter().map(|id| id.name.to_string()).collect();
            let plain = w.plain_class(c);
            w.shadow(&own);
            w.bound.extend(own.into_iter().map(|n| (n, plain)));
            for element in &c.body.body {
                match element {
                    ClassElement::MethodDefinition(m) => w.function(&m.value),
                    ClassElement::PropertyDefinition(p) => {
                        w.scoped(|w| p.value.iter().for_each(|e| w.expr(e)));
                    }
                    ClassElement::StaticBlock(b) => {
                        w.scoped(|w| w.list(&b.body));
                    }
                    _ => {}
                }
            }
        });
    }

    fn arguments(&mut self, args: &[Argument<'_>]) {
        for arg in args {
            match arg {
                Argument::SpreadElement(s) => self.expr(&s.argument),
                other => other.as_expression().iter().for_each(|e| self.expr(e)),
            }
        }
    }

    fn call(&mut self, c: &CallExpression<'_>) {
        if !self.again
            && let Expression::StaticMemberExpression(m) = strip(&c.callee)
            && let Expression::Identifier(id) = strip(&m.object)
            && let Some(proof) = self.env.get(id.name.as_str())
        {
            self.found.insert(id.span.start, proof);
        }
        self.expr(&c.callee);
        self.arguments(&c.arguments);
    }

    /// `e` evaluated: the names whose member it reads are not nullish after it. The links of an optional
    /// chain run only where the ones before them are defined, so inside it `v?.k` proves `v` too.
    fn expr(&mut self, e: &Expression<'_>) {
        match strip(e) {
            Expression::StaticMemberExpression(m) => {
                self.expr(&m.object);
                self.see(&m.object);
            }
            Expression::ComputedMemberExpression(m) => {
                self.expr(&m.object);
                self.expr(&m.expression);
                self.see(&m.object);
            }
            Expression::PrivateFieldExpression(m) => {
                self.expr(&m.object);
                self.see(&m.object);
            }
            Expression::CallExpression(c) => self.call(c),
            Expression::ChainExpression(c) => {
                self.scoped(|w| match &c.expression {
                    ChainElement::CallExpression(c) => w.call(c),
                    ChainElement::TSNonNullExpression(n) => w.expr(&n.expression),
                    ChainElement::StaticMemberExpression(m) => w.expr(&m.object),
                    ChainElement::ComputedMemberExpression(m) => {
                        w.expr(&m.object);
                        w.see(&m.object);
                        w.expr(&m.expression);
                    }
                    ChainElement::PrivateFieldExpression(m) => w.expr(&m.object),
                });
            }
            Expression::NewExpression(n) => {
                self.expr(&n.callee);
                self.arguments(&n.arguments);
            }
            Expression::ArrayExpression(a) => {
                for item in &a.elements {
                    match item {
                        ArrayExpressionElement::SpreadElement(s) => self.expr(&s.argument),
                        other => other.as_expression().iter().for_each(|e| self.expr(e)),
                    }
                }
            }
            Expression::ObjectExpression(o) => {
                for p in &o.properties {
                    match p {
                        ObjectPropertyKind::SpreadProperty(s) => self.expr(&s.argument),
                        ObjectPropertyKind::ObjectProperty(p) => {
                            if p.computed {
                                p.key.as_expression().iter().for_each(|e| self.expr(e));
                            }
                            self.expr(&p.value);
                        }
                    }
                }
            }
            Expression::FunctionExpression(f) => self.function(f),
            Expression::ArrowFunctionExpression(a) => match &a.body {
                ArrowFunctionBody::FunctionBody(b) => self.body(&a.params, &b.statements, a.span),
                other => {
                    let e = other.as_expression().expect("an expression body");
                    self.scoped(|w| {
                        w.body(&a.params, &[], a.span);
                        let mut own = Vec::new();
                        a.params
                            .items
                            .iter()
                            .for_each(|p| names(&p.pattern, &mut own));
                        a.params
                            .rest
                            .iter()
                            .for_each(|r| names(&r.rest.argument, &mut own));
                        w.shadow(&own);
                        w.expr(e);
                    });
                }
            },
            Expression::ClassExpression(c) => self.class(c),
            Expression::TemplateLiteral(t) => t.expressions.iter().for_each(|e| self.expr(e)),
            Expression::TaggedTemplateExpression(t) => {
                self.expr(&t.tag);
                t.quasi.expressions.iter().for_each(|e| self.expr(e));
            }
            Expression::UnaryExpression(u) => self.expr(&u.argument),
            Expression::BinaryExpression(b) => {
                self.expr(&b.left);
                self.expr(&b.right);
            }
            Expression::AwaitExpression(a) => self.expr(&a.argument),
            Expression::YieldExpression(y) => y.argument.iter().for_each(|e| self.expr(e)),
            Expression::SequenceExpression(s) => s.expressions.iter().for_each(|e| self.expr(e)),
            Expression::LogicalExpression(l) => {
                self.expr(&l.left);
                self.scoped(|w| {
                    if l.operator != LogicalOperator::Coalesce {
                        w.when(&l.left, l.operator == LogicalOperator::And);
                    }
                    w.expr(&l.right);
                });
            }
            Expression::ConditionalExpression(c) => {
                self.expr(&c.test);
                for (branch, when) in [(&c.consequent, true), (&c.alternate, false)] {
                    self.scoped(|w| {
                        w.when(&c.test, when);
                        w.expr(branch);
                    });
                }
            }
            Expression::AssignmentExpression(a) => {
                let object = match &a.left {
                    AssignmentTarget::StaticMemberExpression(m) => Some(&m.object),
                    AssignmentTarget::ComputedMemberExpression(m) => Some(&m.object),
                    _ => None,
                };
                object.iter().for_each(|e| self.expr(e));
                if let AssignmentTarget::ComputedMemberExpression(m) = &a.left {
                    self.expr(&m.expression);
                }
                if a.operator.is_logical() {
                    self.scoped(|w| w.expr(&a.right));
                } else {
                    self.expr(&a.right);
                }
                object.iter().for_each(|e| self.see(e));
            }
            _ => {}
        }
    }

    /// What `test` being `when` proves.
    fn when(&mut self, test: &Expression<'_>, when: bool) {
        match strip(test) {
            Expression::Identifier(_) if when => self.see(test),
            Expression::UnaryExpression(u) if u.operator == UnaryOperator::LogicalNot => {
                self.when(&u.argument, !when);
            }
            Expression::LogicalExpression(l)
                if when && l.operator == LogicalOperator::And
                    || !when && l.operator == LogicalOperator::Or =>
            {
                let again = std::mem::replace(&mut self.again, true);
                self.expr(&l.right);
                self.again = again;
                self.when(&l.left, when);
                self.when(&l.right, when);
            }
            Expression::BinaryExpression(b) => {
                let equal = match b.operator {
                    BinaryOperator::StrictEquality | BinaryOperator::Equality => when,
                    BinaryOperator::StrictInequality | BinaryOperator::Inequality => !when,
                    BinaryOperator::Instanceof if when && self.plain(&b.right) => {
                        return self.see(&b.left);
                    }
                    _ => return,
                };
                let loose = matches!(
                    b.operator,
                    BinaryOperator::Equality | BinaryOperator::Inequality
                );
                for (side, other) in [(&b.left, &b.right), (&b.right, &b.left)] {
                    match strip(other) {
                        Expression::NullLiteral(_) if loose && !equal => self.see(side),
                        Expression::StringLiteral(s) if equal => match strip(side) {
                            Expression::UnaryExpression(u)
                                if u.operator == UnaryOperator::Typeof
                                    && !matches!(
                                        s.value.as_str(),
                                        Some("object" | "undefined")
                                    ) =>
                            {
                                self.see(&u.argument);
                            }
                            _ => self.see(side),
                        },
                        Expression::NumericLiteral(_) if equal => self.see(side),
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }
}

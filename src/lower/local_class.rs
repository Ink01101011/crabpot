//! J105-G1A (row 1): a class declared in a function body (a block of it, a loop body).
//!
//! JS evaluates a class declaration where it stands: each run of the statement makes a new class
//! (two calls of the function, two iterations of a loop: two distinct constructors), bound as a
//! block-scoped `const` of its name, whose methods close over the function's bindings. Python's
//! `class` statement in a `def` is the same: it runs each time, binds a local, and its methods'
//! free names are the function's cells, read live. So the class is lowered as a module-level one
//! is (`class_decl`), indented into the function, under a key of its own (`path#Name@start`, no
//! module class's rows), and its name is a local the body reads as a value: `new C(...)` is
//! `_js_ob_construct`, `x instanceof C` the run-time check.
//!
//! In a loop, JS's methods close over the iteration's own bindings; a Python method would read
//! the function's one local, the last iteration's value. So a class that reads a binding of its
//! loop is made by a function that takes each such binding as a keyword default (`loop_binds`, as
//! a function made in a loop does): `def _js_class_C(*, w=w): class C ...; return C`, called where
//! the declaration stands, so its methods read the value of the iteration that made it.
//!
//! A write from a method (or a field initialiser, a static block) to a binding of the enclosing
//! function would need `nonlocal` in that one method; it is refused instead (LOUD at compile
//! time), as is a class whose name is a per-iteration cell (a closure of a loop over it).

use std::collections::BTreeSet;

use oxc_ast::ast::{
    BindingIdentifier, BindingPattern, Class, ClassElement, Expression, Function,
    MethodDefinitionKind, Statement, VariableDeclaration, VariableDeclarationKind,
};
use oxc_span::Span;

use super::object_names::Owner;
use super::static_methods::apart_def;
use super::{BreakTarget, DefFrame, Fact, Lowerer, pad, property_key_name, strip};

impl Lowerer<'_> {
    /// The class's method names are compiled methods in this module from where its function is
    /// collected (J89-5a: as a module class no export names, so `x.m()` of an instance dispatches
    /// to the method; another module's call of one stays `_js_call_member`'s loud refusal).
    pub(super) fn note_local_class_methods(&mut self, c: &Class<'_>) {
        for element in &c.body.body {
            if let ClassElement::MethodDefinition(m) = element
                && m.kind == MethodDefinitionKind::Method
                && !m.r#static
                && let Some(name) = property_key_name(&m.key)
            {
                self.observed.local_methods.insert(name.clone());
                self.note_own_name(Owner::Local, &name);
                self.imported_methods.insert(name);
            }
        }
    }

    pub(super) fn local_class<'a>(
        &mut self,
        c: &Class<'a>,
        named: Option<&BindingIdentifier<'a>>,
        reassignable: bool,
        indent: usize,
        out: &mut Vec<String>,
    ) {
        let Some(id) = named.or(c.id.as_ref()) else {
            self.refuse(c.span, "anonymous class");
            return;
        };
        let name = id.name.to_string();
        let py = self.local_py(&name);
        if py.contains('[') {
            self.refuse(
                c.span,
                format!("function-local class {name} that a closure of its loop iteration reads"),
            );
            return;
        }
        let saved_class = self.classes.insert(name.clone(), py.clone());
        let saved_statics = self.class_static_methods.remove(&name);
        let was_error = self.error_classes.remove(&name);
        self.local_class = Some(c.span.start);
        self.defs.push((self.scopes.len(), BTreeSet::new()));
        self.def_globals.push(BTreeSet::new());
        self.def_frames.push(DefFrame {
            scope: self.scopes.len(),
            catches: self.catch_params.len(),
            reads: BTreeSet::new(),
            assigns: BTreeSet::new(),
            catch_read: false,
            start: c.span.start,
            binds: BTreeSet::new(),
            kept: BTreeSet::new(),
            kept_catch: false,
        });
        // Its methods' loops, jumps, `try`s and generator or kept-async state are their own (as
        // a nested `def`'s are; a module class is lowered with none).
        let saved_loops = std::mem::take(&mut self.loops);
        let saved_breaks = std::mem::take(&mut self.breaks);
        let saved_generator = std::mem::replace(&mut self.in_generator, false);
        let saved_yields = std::mem::replace(&mut self.yields, 0);
        let saved_try = std::mem::replace(&mut self.try_depth, 0);
        let saved_async = (
            self.async_fn.take(),
            std::mem::replace(&mut self.async_concurrent, false),
        );
        let saved_unconsumed = std::mem::take(&mut self.unconsumed);
        let mut lines = Vec::new();
        self.class_decl(c, named, &mut lines);
        self.local_class = None;
        let statics = self.class_static_methods.get(&name).cloned();
        self.unconsumed = saved_unconsumed;
        (self.async_fn, self.async_concurrent) = saved_async;
        self.try_depth = saved_try;
        self.yields = saved_yields;
        self.in_generator = saved_generator;
        self.breaks = saved_breaks;
        self.loops = saved_loops;
        let mut frame = self.def_frames.pop().expect("pushed above");
        self.note_kept(&frame, false);
        // J105-G1X (G1R B1): the class's own name, read in its body, is its inner binding (the
        // class the maker below returns), not the loop's per-iteration one it is declaring.
        let reads_itself = frame.reads.remove(&name);
        let writes = self.defs.pop().map(|(_, w)| w).unwrap_or_default();
        let globals = self.def_globals.pop().unwrap_or_default();
        let in_loop = self.breaks.contains(&BreakTarget::Loop)
            || self
                .loops
                .iter()
                .any(|l| l.decls.values().flatten().any(|d| d.head));
        let mut binds = if in_loop {
            self.loop_binds(c.span, &frame)
        } else {
            Vec::new()
        };
        for py in &frame.binds {
            let bind = format!("{py}={py}");
            if !binds.contains(&bind) {
                binds.push(bind);
            }
        }
        self.error_classes.remove(&name);
        if was_error {
            self.error_classes.insert(name.clone());
        }
        self.class_static_methods.remove(&name);
        if let Some(statics) = saved_statics {
            self.class_static_methods.insert(name.clone(), statics);
        }
        match saved_class {
            Some(module) => self.classes.insert(name.clone(), module),
            None => self.classes.remove(&name),
        };
        if let Some(written) = writes.iter().chain(globals.iter()).next() {
            self.refuse(
                c.span,
                format!(
                    "assignment to `{written}` from a method of the function-local class {name} \
                     (a binding of the enclosing code)"
                ),
            );
            return;
        }
        // J105-G1X (G1R B1): in a loop, a class that names itself is made by its maker even with
        // no binding to take, so its methods read the class of their own iteration.
        let (p, made) = if binds.is_empty() && !(in_loop && reads_itself) {
            (pad(indent), None)
        } else {
            let maker = format!("_js_class_{py}");
            let params = if binds.is_empty() {
                String::new()
            } else {
                format!("*, {}", binds.join(", "))
            };
            out.push(format!("{}def {maker}({params}):", pad(indent)));
            (pad(indent + 1), Some(maker))
        };
        out.extend(
            lines
                .into_iter()
                .map(|l| if l.is_empty() { l } else { format!("{p}{l}") }),
        );
        if let Some(maker) = made {
            out.push(format!("{p}return {py}"));
            out.push(format!("{}{py} = {maker}()", pad(indent)));
        }
        self.bind(&name, Fact::default());
        // `new C(...)` and `C.m(...)` of its static method, where `C` is this binding
        // (`local_ctor`, `local_static`): the class itself, as for a module class. Not a `let`
        // (another value may be assigned to it).
        if !reassignable && let Some(at) = self.scope_of(&name, c.span.start) {
            let owner = self.scope_owner[at];
            self.local_statics
                .insert((owner, py, id.span.start), statics.unwrap_or_default());
        }
    }

    /// The code text of the function `f` with each class declared in its body blanked: a class's
    /// `this` is its own, so a module function whose only `this` is a local class's keeps its typed
    /// body and plain `def` (FM3's `names_this` test reads this text).
    pub(super) fn text_outside_local_classes(&self, f: &Function<'_>) -> String {
        let mut spans = Vec::new();
        if let Some(body) = &f.body {
            for s in &body.statements {
                class_spans(s, &mut spans);
            }
        }
        let mut bytes = self.code_text(f.span).into_bytes();
        for span in spans {
            let (a, b) = (
                (span.start - f.span.start) as usize,
                (span.end - f.span.start) as usize,
            );
            if let Some(range) = bytes.get_mut(a..b) {
                range.fill(b' ');
            }
        }
        String::from_utf8(bytes).unwrap_or_default()
    }

    /// `C` names a function-local class here that nothing reassigns: its Python class.
    pub(super) fn local_ctor(&self, name: &str, at: u32) -> Option<String> {
        let scope = self.scope_of(name, at)?;
        let py = self.local_py(name);
        self.local_statics
            .contains_key(&(self.scope_owner[scope], py.clone(), self.site_at(name, at)))
            .then_some(py)
    }

    /// `C.m` is a static method of the function-local class `C` names here: its attribute.
    pub(super) fn local_static(&self, name: &str, at: u32, method: &str) -> Option<String> {
        let scope = self.scope_of(name, at)?;
        let py = self.local_py(name);
        self.local_statics
            .get(&(self.scope_owner[scope], py, self.site_at(name, at)))
            .and_then(|s| {
                [method.to_string(), apart_def(method)]
                    .into_iter()
                    .find(|def| s.contains(def))
            })
    }
}

/// `const C = class { ... }` (or `let`), one declarator: a class expression with no name of its
/// own, or its binding's (a class's own name is bound in its body; another stays `class_value`'s).
pub(super) fn local_class_binding<'b, 'a>(
    v: &'b VariableDeclaration<'a>,
) -> Option<(&'b BindingIdentifier<'a>, &'b Class<'a>)> {
    if v.kind == VariableDeclarationKind::Var || v.declare {
        return None;
    }
    let [d] = v.declarations.as_slice() else {
        return None;
    };
    let BindingPattern::BindingIdentifier(id) = &d.id else {
        return None;
    };
    let Expression::ClassExpression(c) = strip(d.init.as_ref()?) else {
        return None;
    };
    if c.id.as_ref().is_some_and(|own| own.name != id.name) {
        return None;
    }
    Some((id, c))
}

/// The spans of the classes `local_class` lowers in `s` (a declaration, `const C = class`), in its
/// blocks, branches, loops, `try` and `switch` bodies; a class elsewhere is not one.
fn class_spans(s: &Statement<'_>, out: &mut Vec<Span>) {
    match s {
        Statement::ClassDeclaration(c) => out.push(c.span),
        Statement::VariableDeclaration(v) => {
            if let Some((_, c)) = local_class_binding(v) {
                out.push(c.span);
            }
        }
        Statement::BlockStatement(b) => b.body.iter().for_each(|s| class_spans(s, out)),
        Statement::IfStatement(i) => {
            class_spans(&i.consequent, out);
            if let Some(alt) = &i.alternate {
                class_spans(alt, out);
            }
        }
        Statement::WhileStatement(w) => class_spans(&w.body, out),
        Statement::DoWhileStatement(w) => class_spans(&w.body, out),
        Statement::ForStatement(f) => class_spans(&f.body, out),
        Statement::ForInStatement(f) => class_spans(&f.body, out),
        Statement::ForOfStatement(f) => class_spans(&f.body, out),
        Statement::LabeledStatement(l) => class_spans(&l.body, out),
        Statement::TryStatement(t) => {
            t.block.body.iter().for_each(|s| class_spans(s, out));
            if let Some(h) = &t.handler {
                h.body.body.iter().for_each(|s| class_spans(s, out));
            }
            if let Some(f) = &t.finalizer {
                f.body.iter().for_each(|s| class_spans(s, out));
            }
        }
        Statement::SwitchStatement(sw) => {
            for case in &sw.cases {
                case.consequent.iter().for_each(|s| class_spans(s, out));
            }
        }
        _ => {}
    }
}

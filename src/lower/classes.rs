//! classes: declarations, members, private names, statics, the class's `this` (split out of `src/lower.rs` by J105-LS; no logic changed).

use super::field_names::{bound_inside, without_strings};
use super::object_names::Owner;
use super::static_methods::{apart_def, apart_lines, apart_setter};
use super::*;

/// J105-CM1 (C05): whether a member the class assigns but never declares may be an attribute of
/// the attribute bag: an ASCII Python identifier (Python reads a non-ASCII one NFKC-folded, JS
/// does not), no Python keyword, no `__` name (mangled in a class body) or runtime `_js` name,
/// none of the attributes Python's exceptions carry on an Error subclass, and no name an object
/// inherits from `Object.prototype` (read before its assignment, JS answers the inherited
/// function). Any other name stays refused.
///
/// J105-CMX (B1): on an Error subclass `stack` is refused too. V8 gives every Error an own,
/// non-enumerable `stack` string from construction on, so JS reads it as a string and `in` answers
/// true before any assignment, and an assignment keeps it out of own keys and spread; a bag member
/// is `undefined` until assigned and enumerable after.
///
/// J105-CMX (B4): `then` is refused on every class: a callable `then` makes the instance a
/// thenable, which JS's `await` and an async return call. (J105-FM3, CMR M2: an erased `await`
/// adopts one now, `_js_adopt`; a kept one, a `Promise.resolve` and a `.then` callback's answer
/// do not, so the bag name stays refused.)
pub(super) fn bag_name_ok(name: &str, is_error: bool) -> bool {
    let mut chars = name.chars();
    chars
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
        && !is_py_keyword(name)
        && name != "then"
        && !name.starts_with("__")
        && !name.to_ascii_lowercase().starts_with("_js")
        && !(is_error && matches!(name, "args" | "with_traceback" | "add_note" | "stack"))
        && !is_object_proto_name(name)
}
impl<'s> Lowerer<'s> {
    /// J105-PM2: a static method (not an accessor) whose body reads `this`. J105-OC3: a `super.m(...)` hands on the
    /// `this` the method was called with (J105-OC8: an async method's too, and one in a parameter's default).
    fn static_reads_this(&self, m: &MethodDefinition<'_>) -> bool {
        if !m.r#static || m.kind != MethodDefinitionKind::Method {
            return false;
        }
        let body = m
            .value
            .body
            .as_ref()
            .map(|b| self.code_text(b.span))
            .unwrap_or_default();
        // `this` outside string and template text (G6: a word in a string is no read).
        // J105-PF1: a `super.m(...)` whose method reads none hands on nothing.
        let free = || {
            let name = property_key_name(&m.key);
            self.cur_class
                .as_ref()
                .zip(name)
                .is_some_and(|(key, name)| self.ctx.static_this_free(key, &name))
        };
        names_this(&body) || word_count(&self.code_text(m.value.span), "super") > 0 && !free()
    }

    /// J105-PM2 (object model 6.6): `class [Name] extends <expr> {}`, an empty body, as a value: the
    /// heritage is evaluated once and a subclass of it made at run time (`_js_ob_class_extends`):
    /// a compiled or Error class (anything else is V8's TypeError, or outside the subset). Its name
    /// is its own, or the one an assignment or declaration gives it (NamedEvaluation); any other
    /// class expression stays refused.
    pub(super) fn class_value(&mut self, c: &Class<'_>) -> Py {
        let ctx = self.class_name_ctx.take();
        let before = self.code_text(Span::new(0, c.span.start));
        let name = match (&c.id, ctx.or_else(|| assigned_name(&before))) {
            (Some(id), _) => id.name.to_string(),
            (None, Some(n)) => n,
            (None, None) => return self.refuse(c.span, "class"),
        };
        let Some(base) = &c.heritage else {
            return self.refuse(c.span, "class");
        };
        if !c.body.body.is_empty() || !c.decorators.is_empty() || c.r#abstract {
            return self.refuse(c.span, "class");
        }
        let base = self.expr(&base.expression);
        Py::atom(format!(
            "_js_ob_class_extends({}, {})",
            base.code,
            py_str(&name)
        ))
    }

    /// J105-PM1 (object model 6.1, 6.5): `new <callee>(...args)` of a value the compiler does not
    /// know as a compiled class or a builtin: `_js_ob_construct`, which constructs a compiled
    /// class, a function constructor or a bound one, throws V8's `<text> is not a constructor`
    /// for a value that is not a function (`text` is V8's callee text where it is reproduced, else
    /// `None`: that error then stops loudly) and stops loudly for any other function.
    pub(super) fn construct_value(&mut self, n: &NewExpression<'_>) -> Py {
        let callee = self.expr(&n.callee);
        let text = match callee_text(&n.callee) {
            Some(t) => py_str(&t),
            None => "None".to_string(),
        };
        self.spread_call = true;
        let Some(lowered) = self.args_py(&n.arguments, None, false) else {
            return Py::atom("None");
        };
        let mut all = vec![callee.code, text];
        all.extend(lowered.into_iter().map(|a| a.code));
        Py::atom(format!("_js_ob_construct({})", all.join(", ")))
    }
    /// A class: a Python class over `_JsObject` (or `_JsError` for `extends Error`). Fields are
    /// initialised in declaration order at the start of `__init__` (after the base's, as JS does
    /// for a derived class), then the constructor body runs.
    /// J105-G1A (row 1): `named` is the binding a function-local class expression is declared to
    /// (`const C = class { ... }`, NamedEvaluation: its name), else the class's own.
    pub(super) fn class_decl<'a>(
        &mut self,
        c: &Class<'a>,
        named: Option<&BindingIdentifier<'a>>,
        out: &mut Vec<String>,
    ) {
        if self.refuse_decorators(c) {
            return;
        }
        let start = out.len();
        self.class_decl_body(c, named, out);
        let lines = out.split_off(start);
        out.extend(hoist_closure_methods(lines));
        let statics = std::mem::take(&mut self.static_lines);
        // J103-U4: a `[[python_args]]` row's docstring, set once the class exists: mypyc gives
        // every non-native class a filler `__doc__` after its body runs, so a docstring in the
        // body would hold only when interpreted.
        if let Some(id) = &c.id
            && let Some(Some(doc)) = self.ctx.python_args.get(id.name.as_str())
            && let Some(py) = self.classes.get(id.name.as_str())
        {
            out.push(String::new());
            out.push(String::new());
            out.push(format!("_js_class_doc({py}, {})", py_str(doc)));
        }
        // J105-SY1 (row 2): the static fields and blocks, after the class exists.
        out.extend(statics);
    }

    /// ADLC B3 (#27), X6: every decorator of a class, in any position (the class, a method, a
    /// getter or setter, a field, an `accessor`, a method or constructor parameter), is refused
    /// before anything of the class is lowered, naming it (`@d`, `@d.e(1)`): none could run.
    /// Answers whether one was found.
    fn refuse_decorators(&mut self, c: &Class<'_>) -> bool {
        let mut found: Vec<Span> = c.decorators.iter().map(|d| d.span).collect();
        for element in &c.body.body {
            match element {
                ClassElement::MethodDefinition(m) => {
                    found.extend(m.decorators.iter().map(|d| d.span));
                    for param in &m.value.params.items {
                        found.extend(param.decorators.iter().map(|d| d.span));
                    }
                    // oxc keeps a rest parameter's decorators on `params.rest`, not in `items`.
                    if let Some(rest) = &m.value.params.rest {
                        found.extend(rest.decorators.iter().map(|d| d.span));
                    }
                }
                ClassElement::PropertyDefinition(p) => {
                    found.extend(p.decorators.iter().map(|d| d.span));
                }
                ClassElement::AccessorProperty(p) => {
                    found.extend(p.decorators.iter().map(|d| d.span));
                }
                ClassElement::StaticBlock(_) | ClassElement::TSIndexSignature(_) => {}
            }
        }
        for span in &found {
            let name = self.text(*span).trim().to_string();
            self.refuse(
                *span,
                format!("decorator {name} (decorators are outside the subset)"),
            );
        }
        !found.is_empty()
    }

    fn class_decl_body<'a>(
        &mut self,
        c: &Class<'a>,
        named: Option<&BindingIdentifier<'a>>,
        out: &mut Vec<String>,
    ) {
        let Some(id) = named.or(c.id.as_ref()) else {
            self.refuse(c.span, "anonymous class");
            return;
        };
        let name = self.classes[id.name.as_str()].clone();
        if !c.decorators.is_empty() {
            self.refuse(c.span, "decorator");
        }
        // J105-MA3: an `abstract` class is an ordinary class at run time (TypeScript alone
        // forbids `new` of it); its abstract members are type-only and emit nothing.
        // J87-3: `extends` an Error class visible here (an adapter `ErrorClass` such as a host's
        // `AppError`, or one declared above) as well as `Error` itself.
        let mut compiled_base: Option<String> = None;
        // J105-SY2: a heritage the compiler does not know as a class (a call, a member, a local
        // holding a class): its Python, checked when the class statement runs.
        let mut dynamic_base: Option<String> = None;
        let mut null_base = false;
        let error_base: Option<String> = match &c.heritage {
            None => None,
            Some(h) => match strip(&h.expression) {
                Expression::Identifier(base) if base.name == "Error" && self.names_global("Error") => {
                    Some("_JsError".to_string())
                }
                // J94-8: not one imported through an import cycle, which is bound only after the
                // body (J90-2's late import), so the class statement would run before it exists.
                Expression::Identifier(base)
                    if self.error_classes.contains(base.name.as_str())
                        && !self.is_scoped(base.name.as_str())
                        && !self
                            .classes
                            .get(base.name.as_str())
                            .is_some_and(|py| self.cyclic_py.contains(py)) =>
                {
                    Some(self.classes[base.name.as_str()].clone())
                }
                // J105-SY2: a class compiled from this program (declared above, or imported
                // outside a cycle), not an Error class: a Python subclass of it. Not one whose
                // chain has an async method (a kept method's dispatch is decided per class).
                Expression::Identifier(base)
                    if !self.is_scoped(base.name.as_str())
                        && self.class_key(base.name.as_str()).is_some_and(|k| {
                            let chain = self.class_chain(&k);
                            self.ctx.class_infos.contains_key(&k)
                                && chain.iter().all(|c| {
                                    self.ctx
                                        .class_infos
                                        .get(c)
                                        .is_some_and(|i| i.async_methods.is_empty())
                                })
                                // The chain ends at a class with no heritage of a name the
                                // program does not compile (`extends Array`, which is refused).
                                && chain.last().and_then(|c| self.ctx.class_infos.get(c)).is_some_and(
                                    |i| i.base.as_deref().is_none_or(|b| b.is_empty()),
                                )
                        })
                        && !self
                            .classes
                            .get(base.name.as_str())
                            .is_some_and(|py| self.cyclic_py.contains(py)) =>
                {
                    compiled_base = Some(self.classes[base.name.as_str()].clone());
                    None
                }
                // J105-SY2: `extends null`: a class whose instances cannot be built (its implicit
                // constructor's `super()` is Node's TypeError); its statics work.
                Expression::NullLiteral(_)
                    if c.body.body.iter().all(|e| {
                        !matches!(e, ClassElement::MethodDefinition(m)
                        if m.kind == MethodDefinitionKind::Constructor)
                    }) =>
                {
                    null_base = true;
                    compiled_base = Some(format!("{name}.__mro__[1]"));
                    None
                }
                // J105-SY2: any other heritage that is not a global name: evaluated once, as the
                // class statement runs, and checked to be a compiled class (V8's TypeError for a
                // value that is no constructor).
                other
                    if !matches!(other, Expression::NullLiteral(_))
                        && !matches!(other, Expression::Identifier(id)
                            if !self.is_scoped(id.name.as_str())
                                && !self.globals.contains_key(id.name.as_str()))
                        && !matches!(other, Expression::Identifier(id)
                            if !self.is_scoped(id.name.as_str())
                                && self.classes.contains_key(id.name.as_str())) =>
                {
                    let saved_pre = std::mem::take(&mut self.pre);
                    let value = self.expr(other);
                    let pre = std::mem::replace(&mut self.pre, saved_pre);
                    if !pre.is_empty() {
                        self.refuse(other.span(), "extends anything but an Error class");
                        return;
                    }
                    let text = self.text(other.span()).to_string();
                    dynamic_base = Some(format!(
                        "_js_cls_heritage({}, {})",
                        value.code,
                        py_str(&text)
                    ));
                    compiled_base = Some(format!("{name}.__mro__[1]"));
                    None
                }
                other => {
                    // J105-SY2: a base imported in an import cycle is read when the class
                    // statement runs: the cycle is ordered as Node evaluates it (`lib.rs` lowers
                    // it again), where the base is read through its module object (Node's
                    // ReferenceError while its module has not initialized it).
                    if let Expression::Identifier(base) = other
                        && !self.ctx.ordered_cycle
                        && self
                            .classes
                            .get(base.name.as_str())
                            .is_some_and(|py| self.cyclic_py.contains(py))
                    {
                        self.cycle_eval_use = true;
                    }
                    self.refuse(other.span(), "extends anything but an Error class");
                    return;
                }
            },
        };
        // J103-U4: a class a `[[python_args]]` row names extends `Error` itself and is built on
        // `_JsPyArgsError`: CPython's `args`, `str()`, `repr()` and pickling for Python callers,
        // JS's `message` and `name` for compiled code.
        let python_args = self.ctx.python_args.get(id.name.as_str()).cloned();
        let error_base = match (&python_args, error_base) {
            (Some(_), Some(b)) if b == "_JsError" => Some("_JsPyArgsError".to_string()),
            (Some(_), other) => {
                self.refuse(
                    id.span,
                    "[[python_args]] class that does not extend Error itself",
                );
                other
            }
            (None, other) => other,
        };
        let is_error = error_base.is_some();
        if is_error {
            self.error_classes.insert(id.name.to_string());
        }
        // J105-SY2: a derived class (of an Error class or of a compiled one): its constructor
        // calls `super(...)` before it reads `this`, and one it lacks forwards its arguments.
        let derived = is_error || compiled_base.is_some();
        let error_base = error_base.or(compiled_base.clone());
        let base = error_base.as_deref().unwrap_or("_JsObject");

        let mut fields: Vec<&PropertyDefinition<'_>> = Vec::new();
        let mut methods: Vec<&MethodDefinition<'_>> = Vec::new();
        let mut statics: Vec<&MethodDefinition<'_>> = Vec::new();
        let mut constructor: Option<&MethodDefinition<'_>> = None;
        // J105-PT1: the constructor's parameter properties.
        let mut param_fields: BTreeSet<String> = BTreeSet::new();
        let mut own: BTreeSet<String> = BTreeSet::new();
        let mut own_methods: BTreeSet<String> = BTreeSet::new();
        let mut own_getters: BTreeSet<String> = BTreeSet::new();
        let mut declared: BTreeSet<String> = BTreeSet::new();
        // J105-SY1 (row 2): the static fields and blocks, in source order, and the setters.
        let mut static_inits: Vec<StaticInit<'_, '_>> = Vec::new();
        let mut static_fields: BTreeSet<String> = BTreeSet::new();
        let mut setters: Vec<&MethodDefinition<'_>> = Vec::new();
        // J105-SY1 (rows 3-4): the class's private names, visible to everything lexically inside
        // it (a nested class too), each an attribute the compiler owns (`private_scope`).
        let scope = self.private_scope(c, id.name.as_str(), &name, error_base.as_deref());
        self.privates.push(scope);
        let mut private_setters: Vec<&MethodDefinition<'_>> = Vec::new();
        let mut iterable = false;
        for element in &c.body.body {
            match element {
                // J105-SY1 (row 3): `#x` / `#x = v` / `static #x = v`: a slot the class's own
                // code alone reaches (`_js_p_<hash>_x`, invisible to every reflective read).
                ClassElement::PropertyDefinition(p)
                    if matches!(p.key, PropertyKey::PrivateIdentifier(_)) =>
                {
                    let Some(attr) = self.element_key(&p.key) else {
                        continue;
                    };
                    if p.declare || !p.decorators.is_empty() {
                        self.refuse(p.span, "static, computed or declared class field");
                    } else if p.r#static {
                        static_inits.push(StaticInit::Field(p, attr));
                    } else {
                        fields.push(p);
                    }
                }
                // J105-SY1 (row 4): `#m() {}`, `get #x()`, `set #x(v)`, `static #m() {}`: a
                // method of the class under a name its own code alone reaches.
                ClassElement::MethodDefinition(m)
                    if matches!(m.key, PropertyKey::PrivateIdentifier(_))
                        && m.value.body.is_some() =>
                {
                    if self.element_key(&m.key).is_none() {
                        continue;
                    }
                    match (m.r#static, m.kind) {
                        (true, MethodDefinitionKind::Method) if !m.value.generator => {
                            statics.push(m)
                        }
                        (false, MethodDefinitionKind::Method | MethodDefinitionKind::Get) => {
                            methods.push(m)
                        }
                        (false, MethodDefinitionKind::Set) => private_setters.push(m),
                        _ => {
                            self.refuse(m.span, "static or computed method");
                        }
                    }
                }
                ClassElement::PropertyDefinition(p)
                    if p.r#type == PropertyDefinitionType::TSAbstractPropertyDefinition => {}
                ClassElement::MethodDefinition(m)
                    if m.r#type == MethodDefinitionType::TSAbstractMethodDefinition => {}
                // J105-SY1 (row 1): an overload signature (a method or constructor with no body)
                // is TypeScript only: erased; the implementation signature is the function.
                ClassElement::MethodDefinition(m)
                    if m.value.body.is_none() && m.decorators.is_empty() => {}
                // J105-SY1 (row 1): a `declare` field emits nothing (no own property until a
                // write makes one), but the member is declared: a member of the attribute bag,
                // `undefined` before its first write, `in` only after it. A static one is erased.
                ClassElement::PropertyDefinition(p)
                    if p.declare && !p.computed && p.decorators.is_empty() =>
                {
                    if p.r#static {
                        continue;
                    }
                    match property_key_name(&p.key) {
                        Some(key) if bag_name_ok(&key, is_error) => {
                            declared.insert(key);
                        }
                        _ => {
                            self.refuse(p.span, "static, computed or declared class field");
                        }
                    }
                }
                ClassElement::PropertyDefinition(p) => {
                    // J105-SY1 (row 2): a computed key the compiler proves (a string literal) is
                    // that name; a static field is a class attribute set after the class exists.
                    let proven_key = !p.computed || matches!(p.key, PropertyKey::StringLiteral(_));
                    if !proven_key || p.declare || !p.decorators.is_empty() {
                        self.refuse(p.span, "static, computed or declared class field");
                        continue;
                    }
                    let Some(key) = self.member_name(&p.key, p.span, is_error) else {
                        continue;
                    };
                    if p.r#static {
                        // J105-SYX (B4): stored under `_js_s_<name>`, apart from the instance
                        // members (and from `mro`, which every Python class has).
                        if !static_fields.insert(key.clone()) {
                            self.refuse(p.span, "static, computed or declared class field");
                            continue;
                        }
                        static_inits.push(StaticInit::Field(p, key));
                        continue;
                    }
                    if param_fields.contains(&key) {
                        self.refuse(p.span, "duplicate class member");
                    }
                    own.insert(key);
                    fields.push(p);
                }
                ClassElement::StaticBlock(b) => static_inits.push(StaticInit::Block(b)),
                // J105-SY1 (row 5): `*[Symbol.iterator]() { ... }`: Python's `__iter__`, a
                // generator, so for-of, spread, `Array.from` and destructuring of an instance
                // iterate what it yields (the class is a `_JsIterable`).
                ClassElement::MethodDefinition(m)
                    if m.computed
                        && self.is_symbol_iterator_key(&m.key)
                        && !m.r#static
                        && m.kind == MethodDefinitionKind::Method
                        && m.value.generator
                        && !m.value.r#async
                        && m.decorators.is_empty() =>
                {
                    if iterable {
                        self.refuse(m.span, "duplicate class member");
                        continue;
                    }
                    iterable = true;
                    methods.push(m);
                }
                ClassElement::MethodDefinition(m) => {
                    let proven_key = !m.computed || matches!(m.key, PropertyKey::StringLiteral(_));
                    if !proven_key || !m.decorators.is_empty() {
                        self.refuse(m.span, "static or computed method");
                        continue;
                    }
                    // J88-2: a static METHOD (not a getter, not a field) is a `@staticmethod`
                    // whose body has no `this`; it is not an own member of an instance.
                    // J105-CM1 (row A): a static GETTER (`static get X() { ... }`, no parameter,
                    // not async) is a `_js_static_accessor`: `C.X` runs its body at each read.
                    // J105-SYX (M1): a static SETTER (one parameter, not async) with it: both are
                    // a `_js_static_accessor` stored under `_js_s_<name>`.
                    if m.r#static {
                        let getter = m.kind == MethodDefinitionKind::Get
                            && !m.value.r#async
                            && m.value.params.items.is_empty()
                            && m.value.params.rest.is_none();
                        let setter = m.kind == MethodDefinitionKind::Set
                            && !m.value.r#async
                            && m.value.params.items.len() == 1
                            && m.value.params.rest.is_none();
                        if !(m.kind == MethodDefinitionKind::Method || getter || setter)
                            || m.value.generator
                            || m.value.body.is_none()
                        {
                            self.refuse(m.span, "static or computed method");
                            continue;
                        }
                        statics.push(m);
                        continue;
                    }
                    // J103-C1: an async method is a plain method; its calls are awaited.
                    // J105-SY1 (row 5): a generator method is a Python generator method, called
                    // only where a generator function may be (`ctx.generator_methods`).
                    // J105-AS2: in package mode an `async *m()` is an async generator method.
                    if m.value.generator
                        && (m.kind != MethodDefinitionKind::Method
                            || (m.value.r#async && !self.ctx.promise_model))
                    {
                        self.refuse(m.span, "generator method");
                        continue;
                    }
                    if m.value.body.is_none() {
                        self.refuse(m.span, "method overload signature");
                        continue;
                    }
                    match m.kind {
                        // J103-U4: an Error subclass's constructor opens with `super(...)`.
                        MethodDefinitionKind::Constructor => {
                            // J105-PT1: a parameter property is a field of the class.
                            for p in m.value.params.items.iter().filter(|p| makes_field(p)) {
                                let BindingPattern::BindingIdentifier(id) = &p.pattern else {
                                    self.refuse(p.span, "destructuring parameter");
                                    continue;
                                };
                                let Some(key) = self.member_named(&id.name, p.span, is_error)
                                else {
                                    continue;
                                };
                                param_fields.insert(key.clone());
                                if !own.insert(key) || declares_function(m, &id.name) {
                                    self.refuse(p.span, "duplicate class member");
                                }
                            }
                            constructor = Some(m);
                        }
                        MethodDefinitionKind::Method | MethodDefinitionKind::Get => {
                            let Some(key) = self.member_name(&m.key, m.span, is_error) else {
                                continue;
                            };
                            if !own.insert(key.clone()) {
                                self.refuse(m.span, "duplicate class member");
                                continue;
                            }
                            if m.kind == MethodDefinitionKind::Method {
                                own_methods.insert(key);
                            } else {
                                own_getters.insert(key);
                            }
                            methods.push(m);
                        }
                        // J105-SY1 (row 2): a setter, with the getter of its name (if any) one
                        // accessor property of the class (`property(fget, fset)`).
                        MethodDefinitionKind::Set => {
                            setters.push(m);
                        }
                    }
                }
                other => {
                    self.refuse(other.span(), "class member");
                }
            }
        }

        // J105-SY1 (row 2): each setter behind the getter of its name (its `@x.setter` needs the property);
        // a setter alone reads `undefined`, as a JS accessor without a getter does.
        let mut setter_only: BTreeSet<String> = BTreeSet::new();
        let mut setter_keys: BTreeSet<String> = BTreeSet::new();
        for m in std::mem::take(&mut setters) {
            let Some(key) = self.member_name(&m.key, m.span, is_error) else {
                continue;
            };
            if !setter_keys.insert(key.clone())
                || (own.contains(&key) && !own_getters.contains(&key))
            {
                self.refuse(m.span, "duplicate class member");
                continue;
            }
            if !own_getters.contains(&key) {
                setter_only.insert(key.clone());
            }
            own.insert(key);
            setters.push(m);
        }
        let mut real_getters = own_getters.clone();
        own_getters.extend(setter_only.iter().cloned());
        // J105-SY1 (row 4): the private accessors: a getter alone writes Node's TypeError, a
        // setter alone reads it (`'#x' was defined without a setter / getter`).
        let mut private_getter_only: BTreeSet<String> = BTreeSet::new();
        for m in methods.iter() {
            if m.kind == MethodDefinitionKind::Get
                && let PropertyKey::PrivateIdentifier(id) = &m.key
            {
                let attr = self.element_key(&m.key).unwrap_or_default();
                real_getters.insert(attr.clone());
                if !private_setters.iter().any(
                    |s| matches!(&s.key, PropertyKey::PrivateIdentifier(k) if k.name == id.name),
                ) {
                    private_getter_only.insert(id.name.to_string());
                }
            }
        }
        let methods =
            accessor_pairs::paired(methods, setters.iter().chain(&private_setters).copied());
        let paired_getters: BTreeSet<String> = methods
            .iter()
            .filter(|m| {
                m.kind == MethodDefinitionKind::Set
                    || matches!(&m.key, PropertyKey::PrivateIdentifier(id)
                        if private_getter_only.contains(id.name.as_str()))
            })
            .filter_map(|m| self.element_key(&m.key))
            .collect();
        let statics = accessor_pairs::paired(statics, std::iter::empty());
        // J105-SYX (B4): a static field is apart from the instance members (`_js_s_<name>`); it
        // still may not share a name with a static method or accessor of the class, nor be
        // `toString` / `valueOf`, which `String(C)` would call.
        let named: HashSet<String> = (statics.iter())
            .filter_map(|m| property_key_name(&m.key))
            .collect();
        for name in static_fields.iter() {
            if named.contains(name) || matches!(name.as_str(), "toString" | "valueOf") {
                self.refuse(c.span, "duplicate class member");
            }
        }
        // Two static members of one name (a getter and a setter pair excepted).
        let mut static_kinds: HashMap<String, Vec<MethodDefinitionKind>> = HashMap::new();
        for m in &statics {
            if let Some(k) = property_key_name(&m.key) {
                static_kinds.entry(k).or_default().push(m.kind);
            }
        }
        for kinds in static_kinds.values() {
            let pair = kinds.len() == 2
                && kinds.contains(&MethodDefinitionKind::Get)
                && kinds.contains(&MethodDefinitionKind::Set);
            if kinds.len() > 1 && !pair {
                self.refuse(c.span, "duplicate class member");
            }
        }
        let static_accessors: BTreeSet<String> = statics
            .iter()
            .filter(|m| m.kind != MethodDefinitionKind::Method)
            .filter_map(|m| property_key_name(&m.key))
            .collect();
        // J105-SYX (B4): only a static METHOD lives under its own name on the class.
        let static_names: BTreeSet<String> = statics
            .iter()
            .filter(|m| m.kind == MethodDefinitionKind::Method)
            .filter_map(|m| property_key_name(&m.key))
            .collect();
        // J105-OC3: but for one an instance member of the chain shares its name with.
        let mut instance: BTreeSet<String> = own.union(&own_methods).cloned().collect();
        instance.extend(declared.iter().cloned());
        instance.extend(setters.iter().filter_map(|m| property_key_name(&m.key)));
        let apart = self.apart_methods(
            id.name.as_str(),
            &static_names,
            &instance,
            c.heritage.is_some(),
        );
        if apart
            .iter()
            .any(|n| matches!(n.as_str(), "toString" | "valueOf"))
        {
            // `String(C)` would call it.
            self.refuse(c.span, "duplicate class member");
        }
        let static_names: BTreeSet<String> = static_names.difference(&apart).cloned().collect();
        // A field is no attribute of the Python class: it hides none.
        let mut attributes: BTreeSet<String> = own_methods.union(&own_getters).cloned().collect();
        attributes.extend(setters.iter().filter_map(|m| property_key_name(&m.key)));
        if self.local_class.is_some()
            && let Some(h) = &c.heritage
            && let Expression::Identifier(b) = strip(&h.expression)
            && self.hides_static(b.name.as_str(), &attributes)
        {
            self.refuse(c.span, "duplicate class member");
        }
        let outer_apart = std::mem::replace(
            &mut self.local_apart,
            self.local_class
                .map(|_| (id.name.to_string(), apart.clone())),
        );
        let mut ctx = ClassCtx::default();
        ctx.members.extend(own.iter().cloned());
        ctx.methods.extend(own_methods.iter().cloned());
        // J105-LMF6 (M2): a call of a builtin's name an accessor declares reads it first.
        // J105-LMF6b: a field may hold a function too, unless its declaration says it is data.
        let may_hold = self.fields_of_functions(id.name.as_str(), false, &own, &own_methods);
        self.note_own_names(Owner::Instance, own_getters.iter().chain(&may_hold));
        let may_hold =
            self.fields_of_functions(id.name.as_str(), true, &static_fields, &static_names);
        self.note_own_names(
            Owner::Class,
            static_accessors.iter().chain(&may_hold).chain(&apart),
        );
        ctx.getters.extend(own_getters.iter().cloned());
        if is_error {
            for member in ["message", "name", "toString"] {
                ctx.members.insert(member.to_string());
            }
            ctx.methods.insert("toString".to_string());
        }
        // J105-CM1 (C05): the members the class's own code assigns (`this.x = ...`) and those a
        // compiled base class assigns or declares, none of them typed (`ClassInfo::assigned`).
        let (inherited, base_callables, base_accessors) = match (&c.heritage, &error_base) {
            (Some(h), Some(_)) => match strip(&h.expression) {
                Expression::Identifier(b) => self.inherited_members(b.name.as_str()),
                _ => Default::default(),
            },
            _ => Default::default(),
        };
        // J105-SYX (M4): a write to an inherited accessor goes through `_js_put` (V8's TypeError
        // for a getter alone), as one to an own getter does.
        ctx.getters
            .extend(base_accessors.iter().filter(|n| !own.contains(*n)).cloned());
        // J105-SY2: a compiled base's methods are callable as `this.m(...)` (Python's MRO finds
        // them as JS's prototype chain does), unless an own member of that name shadows them.
        for name in base_callables.iter().filter(|n| !own.contains(*n)) {
            ctx.methods.insert(name.clone());
            ctx.members.insert(name.clone());
        }
        // J105-AS1 (FM3 leftover s10/s11): in package mode every adoption (an `await`, an async
        // function's `return`, `Promise.resolve`, a handler's return) reads a thenable's own
        // `then` (`_js_then_of`), so an assigned `then` is a member like any other there.
        let then_ok = self.ctx.promise_model;
        let usable = |name: &String| {
            (bag_name_ok(name, is_error) || (then_ok && name == "then"))
                && !static_names.contains(name)
                && !base_callables.contains(name)
                && !(is_error && matches!(name.as_str(), "message" | "name" | "toString"))
        };
        let assigned_here = types::assigned_this_members(self.text(c.span));
        ctx.constructor_assigned = assigned_here.contains("constructor");
        ctx.open_base = dynamic_base.is_some();
        ctx.error = is_error;
        let own_bag: BTreeSet<String> = assigned_here
            .into_iter()
            .filter(|name| usable(name) && !(own.contains(name) && !own_methods.contains(name)))
            .collect();
        for name in &own_bag {
            if own_methods.contains(name) {
                ctx.shadow.insert(name.clone());
            } else {
                ctx.bag.insert(name.clone());
            }
            ctx.members.insert(name.clone());
        }
        for name in inherited.iter().filter(|n| usable(n) && !own.contains(*n)) {
            ctx.bag.insert(name.clone());
            ctx.members.insert(name.clone());
        }
        // J105-SY1 (row 1): the `declare` fields, members of the bag as an assigned member is.
        let mut own_bag = own_bag;
        for name in &declared {
            if own.contains(name) || !usable(name) {
                self.refuse(c.span, "duplicate class member");
                continue;
            }
            ctx.bag.insert(name.clone());
            ctx.members.insert(name.clone());
            own_bag.insert(name.clone());
        }
        let mut own_listed: BTreeSet<String> = own.union(&own_bag).cloned().collect();
        // J105-OC6: `_js_own` tells the run time which `cause` a field defines again, enumerable, after the
        // constructor's own; one only assigned keeps what `super(m, options)` made of it.
        if is_error && !own.contains("cause") {
            own_listed.remove("cause");
        }
        self.note_own_names(Owner::Instance, &own_bag);
        self.strict_spans.push((c.span.start, c.span.end));
        let saved = self.class_ctx.replace(ctx);
        // J105-FM3: no `this` of an enclosing function reaches the class body.
        self.this_frames.push(None);
        // J103-UM4: the class's key, for its kept methods, its held fields and its dispatch.
        let local = self.local_class.is_some();
        let class_key = match self.local_class.take() {
            // J105-G1A (row 1): a function-local class is no module class of its name.
            Some(at) => format!("{}#{}@{at}", self.ctx.path, id.name),
            None => format!("{}#{}", self.ctx.path, id.name),
        };
        // J105-SYX (B3): the names this class's fields must DEFINE (an accessor of that name
        // somewhere in the chain of an instance of it) and its accessors an own property of
        // that name may shadow (a field of that name in such a chain).
        let (define_fields, shadowed_accessors, accessors) = self.chain_clashes(&class_key);
        // J105-PT1: a parameter property `ClassInfo::field_names` does not list: the class of the
        // accessor does not know that an own property may shadow it.
        if param_fields
            .iter()
            .any(|p| accessors.contains(p) && !define_fields.contains(p))
        {
            self.refuse(c.span, "duplicate class member");
        }
        let saved_class = self.cur_class.replace(class_key.clone());
        // J105-MYC1: how an async method names its class: a module's class by its name; one made in a
        // function (another at each call) by `__class__`, which mypyc has not (it refuses such a class).
        let class_owner = if self.scopes.is_empty() && saved_class.is_none() && !local {
            name.clone()
        } else {
            "__class__".to_string()
        };
        // J105-SYX (m2): an enclosing class's `super` is not this class's.
        let outer_super = self.static_super.take();
        let outer_instance_super = self.instance_super.take();
        if derived {
            self.instance_super = Some(name.clone());
        }

        let set = |names: &BTreeSet<String>| -> String {
            if names.is_empty() {
                "frozenset()".to_string()
            } else {
                let items: Vec<String> = names.iter().map(|n| py_str(n)).collect();
                format!("frozenset({{{}}})", items.join(", "))
            }
        };
        // J90-P7: every class crabpot writes is an ordinary Python class under mypyc too (its base,
        // `_JsObject` or an Error, is one, and `_js_object_get` reads its `__dict__`); the three
        // reflective lists are class attributes, so they say so.
        out.push("@_mypyc_attr(native_class=False)".to_string());
        self.fn_sources.push(crate::fnsrc::FnRecord {
            leaf: name.clone(),
            span: c.span,
            kind: crate::fnsrc::FnKind::Class,
            module_level: self.scopes.is_empty() && saved.is_none(),
            length: None,
        });
        // J105-SY2: a heritage known only at run time is evaluated once, here; a null one is
        // no class at all (`_JsObject` stands for it: nothing reaches it).
        let header = if null_base {
            "_JsObject".to_string()
        } else {
            dynamic_base.clone().unwrap_or_else(|| base.to_string())
        };
        let head_at = out.len();
        let head_line = if iterable {
            format!("class {name}({header}, _JsIterable):")
        } else {
            format!("class {name}({header}):")
        };
        if iterable {
            out.push(format!("class {name}({header}, _JsIterable):"));
        } else {
            out.push(format!("class {name}({header}):"));
        }
        out.push(format!(
            "    _js_name: _ClassVar[str] = {}",
            py_str(id.name.as_str())
        ));
        out.push(format!(
            "    _js_own: _ClassVar[frozenset[str]] = {}",
            set(&own_listed)
        ));
        out.push(format!(
            "    _js_own_methods: _ClassVar[frozenset[str]] = {}",
            set(&own_methods)
        ));
        // J105-PMX: `extends null`: its prototype object's own prototype is `null` (object model 5.3).
        if null_base {
            out.push("    _js_null_heritage: _ClassVar[bool] = True".to_string());
        }
        // J105-SY1 (row 2): the static fields, which `_js_get` / `_js_put` answer on the class;
        // known from here on, so the class's own methods read and write them directly.
        for key in paired_getters.iter().filter(|key| !is_py_keyword(key)) {
            out.push(format!("    {key}: _JsAny"));
        }
        // #107: their values are assigned after the class exists. Declare the slots for
        // mypyc without initializing them here (which would change static evaluation order).
        for key in static_fields
            .iter()
            .chain(static_accessors.iter())
            .chain(apart.iter())
            .filter(|key| is_name(key))
        {
            out.push(format!("    _js_s_{key}: _ClassVar[_JsAny]"));
        }
        // J105-SYX (m1): `C.length` is the constructor's parameters before a default or a rest;
        // the runtime reads it off the lowered `__init__`, where a TS-optional `x?` has a default
        // too: `_js_length` says it only when the two differ. J105-G1CXd: every parameter JS may be
        // called without has one in a JavaScript class and in a padded one.
        // A constructor something may call with a required argument missing (`lib.rs`,
        // `short_constructors`; a local class is only ever constructed as a value).
        let padded = local || self.ctx.short_ctors.contains(&class_key);
        if let Some(k) = constructor {
            let items = &k.value.params.items;
            let js = items.iter().take_while(|p| p.initializer.is_none()).count();
            let source = self.js_source();
            let py = items
                .iter()
                .take_while(|p| !padded && !param_defaulted(p, source, false))
                .count();
            if js != py {
                out.push(format!("    _js_length: _ClassVar[int] = {js}"));
            }
        }
        // J105-SYX (B4): with the data static fields a same-module base declares (or inherits),
        // less those the class makes an accessor or a method.
        let mut known_statics = static_fields.clone();
        if let Some(h) = &c.heritage
            && let Expression::Identifier(b) = strip(&h.expression)
            && !self.is_scoped(b.name.as_str())
            && let Some(base_known) = self.class_statics.get(b.name.as_str())
        {
            for k in base_known {
                if !static_accessors.contains(k) && !static_names.contains(k) && !apart.contains(k)
                {
                    known_statics.insert(k.clone());
                }
            }
        }
        if !known_statics.is_empty() {
            self.class_statics
                .insert(id.name.to_string(), known_statics.clone());
        }
        let mut static_methods = static_names.clone();
        if let Some(h) = &c.heritage
            && let Expression::Identifier(b) = strip(&h.expression)
            && !self.is_scoped(b.name.as_str())
            && let Some(base_methods) = self.class_static_methods.get(b.name.as_str())
        {
            for k in base_methods {
                if !static_accessors.contains(k) && !static_fields.contains(k) && !apart.contains(k)
                {
                    static_methods.insert(k.clone());
                }
            }
        }
        // J105-OC3: one kept apart under the name of its `def` (`local_static`).
        static_methods.retain(|k| !k.starts_with("_js_sm_"));
        static_methods.extend(apart.iter().map(|k| apart_def(k)));
        self.class_static_methods
            .insert(id.name.to_string(), static_methods);
        // J103-UX (F1): the held fields, so a read the compiler cannot see (a computed key, a
        // helper's `o[key]`, `Object.values` over the instance) is refused at run time.
        let held: BTreeSet<String> = self
            .ctx
            .held_fields
            .iter()
            .filter(|(_, holders)| holders.contains(&class_key))
            .map(|(field, _)| field.clone())
            .collect();
        if !held.is_empty() {
            out.push(format!(
                "    _js_held: _ClassVar[frozenset[str]] = {}",
                set(&held)
            ));
        }

        // __init__: base, then fields, then the constructor body.
        let brand = self
            .privates
            .last()
            .and_then(|scope| scope.values().find_map(|p| p.brand.clone()));
        if !fields.is_empty() || constructor.is_some() || !is_error || brand.is_some() {
            out.push(String::new());
            let (params, locals, body): (Vec<(String, String)>, HashSet<String>, &[Statement<'_>]) =
                match constructor {
                    Some(ctor) => {
                        let mut names = self.params(&ctor.value.params);
                        if padded {
                            default_all(&mut names);
                        }
                        let mut locals = self.param_locals(&ctor.value.params, &names);
                        let statements: &[Statement<'_>] = ctor
                            .value
                            .body
                            .as_ref()
                            .map_or(&[], |b| b.statements.as_slice());
                        let mut stack = vec![locals.clone()];
                        self.collect_block(statements, &mut stack, &mut locals);
                        (names, locals, statements)
                    }
                    None => (Vec::new(), HashSet::new(), &[]),
                };
            // J103-U4: an Error subclass's constructor: `super(...)` is its first statement, and
            // the only `super` (ES2022 order: the base constructor, then the class's fields, then
            // the rest of the body). `opening` is that statement, `body` the rest.
            // ADLC B3 (#27), R2.18: statements before `super(...)` (the prologue) may compute its
            // arguments or throw (no instance then); they run first. Any that names `this`,
            // `super`, `new.target` or `return`s is refused, as is a second or nested `super`.
            let (prologue, opening, body): (&[Statement<'_>], &[Statement<'_>], &[Statement<'_>]) =
                match constructor {
                    Some(ctor) if derived => {
                        if let Some(at) = body.iter().position(opens_with_super) {
                            let before = &body[..at];
                            let bad = before.iter().any(|st| {
                                let text = self.text(st.span());
                                mentions(text, "this")
                                    || mentions(text, "super")
                                    || mentions(text, "return")
                                    || text.replace(' ', "").contains("new.target")
                            });
                            if bad {
                                self.refuse(
                                ctor.span,
                                "constructor in a class that extends Error whose statements before super(...) name this, super, new.target or return",
                            );
                            }
                            (before, &body[at..=at], &body[at + 1..])
                        } else {
                            self.refuse(
                            ctor.span,
                            "constructor in a class that extends Error whose first statement is not super(...)",
                        );
                            (&[], &[], body)
                        }
                    }
                    _ => (&[], &[], body),
                };
            // J103-U4: a `[[python_args]]` class's constructor passes its parameters to `super`
            // unchanged; Python's `__init__` takes any arguments, as `Exception`'s does.
            let forwards = match (constructor, &python_args) {
                (Some(ctor), Some(_)) => {
                    let ok = prologue.is_empty() && super_forwards(opening, &ctor.value.params);
                    if !ok && !opening.is_empty() {
                        self.refuse(
                            ctor.span,
                            "super(...) in a [[python_args]] class that does not pass the constructor's parameters on unchanged",
                        );
                    }
                    ok
                }
                _ => false,
            };
            // J105-SY3: the lines of a derived constructor's `super(...)` call (`out` indices), for the
            // branch that takes a base constructor's returned object as `this`.
            let mut super_lines: Option<(usize, usize)> = None;
            let mut rebound_fields: Vec<(String, String, bool)> = Vec::new();
            let mut signature = vec!["self".to_string()];
            signature.extend(params.iter().map(|(_, py)| py.clone()));
            // Extra constructor arguments are ignored in JS. G7-1 (J95-X): a parameter spelled `_`
            // (`constructor(_: number, b: number)`) takes the name they are caught in, so they go to
            // `*_js_extra`, as an arrow callback's do; `def __init__(self, _, b, *_)` would not import.
            if params.iter().any(|(_, py)| py.starts_with('*')) {
                // ADLC B3 (#27), R2.14: a rest parameter already catches the extra arguments.
            } else if params
                .iter()
                .any(|(_, py)| py.split('=').next() == Some("_"))
                || self.is_local("_")
            {
                signature.push("*_js_extra".to_string());
            } else {
                signature.push("*_".to_string());
            }
            if null_base {
                out.push("    def __init__(self, *args):".to_string());
                out.push(format!(
                    "        raise _JsTypeError({})",
                    py_str(&format!(
                        "Super constructor null of {} is not a constructor",
                        id.name
                    ))
                ));
            } else if derived && constructor.is_none() {
                out.push("    def __init__(self, *args):".to_string());
                super_lines = Some((out.len(), out.len() + 1));
                out.push(format!("        {base}.__init__(self, *args)"));
            } else if forwards {
                out.push("    def __init__(self, *_js_args):".to_string());
                // J103-UX2 (row d): an instance built by a plain call (no attribute yet; `args`
                // are the call's, as `BaseException.__new__` stored them) of a COMPILED class
                // (listed in `_JS_PY_ARGS_NAMES` with its JS name: this class or a generated
                // subclass), or of a hand-written Python subclass none of whose own classes
                // defines a key written here (`_js_py_args_plain`, read live), takes one frame:
                // `message` and the body's `this.k = <new.target.name or a string>` written
                // straight into `__dict__`, in the order the steps below write them.
                // `_js_user_defines` is false for each key there, a new instance is never
                // frozen, and `Exception.__init__` would store the same `args` again.
                if fields.is_empty()
                    && param_fields.is_empty()
                    && let Some(writes) = python_args_fast_writes(body)
                {
                    let mut keys = vec![py_str("message")];
                    keys.extend(writes.iter().map(|(k, _)| py_str(k)));
                    out.push("        _js_d = self.__dict__".to_string());
                    out.push("        _js_t = type(self)".to_string());
                    out.push("        _js_n = _JS_PY_ARGS_NAMES.get(_js_t)".to_string());
                    out.push("        if _js_n is None:".to_string());
                    out.push(format!(
                        "            _js_n = _js_py_args_plain(_js_t, ({},))",
                        keys.join(", ")
                    ));
                    out.push(
                        "        if _js_n is not None and not _js_d and self.args == _js_args:"
                            .to_string(),
                    );
                    out.push("            if _js_args:".to_string());
                    out.push("                _js_m = _js_args[0]".to_string());
                    // J103-UX3 (B2): `_js_py_args_message` answers `None` for a first argument
                    // whose `String()` would walk it or call into it: no `message` is written
                    // (`_JsPyArgsMessage` makes it at its first read).
                    out.push("                if type(_js_m) is not str:".to_string());
                    out.push("                    _js_m = _js_py_args_message(_js_m)".to_string());
                    out.push("                if _js_m is not None:".to_string());
                    out.push("                    _js_d[\"message\"] = _js_m".to_string());
                    for (key, value) in writes {
                        out.push(format!("            _js_d[{}] = {value}", py_str(&key)));
                    }
                    out.push("            return".to_string());
                }
                out.push(format!("        {base}.__init__(self, *_js_args)"));
            } else {
                out.push(format!("    def __init__({}):", signature.join(", ")));
            }
            let owner = constructor.map_or(c.span.start, |ctor| ctor.span.start);
            let ctor_names: Vec<String> = locals.iter().cloned().collect();
            self.push_scope(locals, owner);
            if let Some(ctor) = constructor {
                self.note_own_binds(&ctor.value.params, ctor.value.span);
            }
            self.rets.push(None);
            let saved_ctor = self.ctor.replace((self.rets.len(), derived));
            let saved_answers = std::mem::replace(
                &mut self.ctor_answers,
                (!derived).then(|| (name.clone(), false)),
            );
            let saved_python_args_ctor =
                std::mem::replace(&mut self.python_args_ctor, python_args.is_some());
            // J103-U4: where a forwarding constructor binds the parameters its body reads.
            let bind_at = out.len();
            // J105-G1F: the body is lowered in parts, and what it binds in place of an enclosing name
            // is in force over each of them, but not over the fields between.
            let first = constructor
                .and_then(|ctor| ctor.value.body.as_ref()?.statements.first())
                .map(|s| s.span().start);
            let renamed = first.and_then(|at| self.block_renames.remove(&at));
            if let Some(ctor) = constructor {
                self.bind_params(&ctor.value.params, &[]);
                let mut unbound = false;
                if !forwards {
                    self.rest_param_line(&ctor.value.params, 2, out);
                    let from = out.len();
                    self.param_defaults(&ctor.value.params, &params, 2, out);
                    // J105-PT105: no `this` before `super(...)` returned: `_js_self`, bound then, which a
                    // function a default makes may read later. Read too early it is Python's NameError,
                    // which `_js_catch` makes V8's ReferenceError.
                    for line in out[from..].iter_mut().filter(|_| derived) {
                        let late = late_self(line);
                        unbound |= late != *line;
                        *line = late;
                    }
                    self.hoist_params(&ctor.value.params, 2, out);
                }
                let undo = renamed.clone().map(|r| self.open_block(r, 2, out));
                if !forwards {
                    self.block(prologue, 2, out);
                    self.super_base = Some(base.to_string());
                    let super_at = out.len();
                    self.block(opening, 2, out);
                    super_lines = Some((super_at, out.len()));
                    self.super_base = None;
                    if unbound {
                        out.push("        _js_self = self".to_string());
                    }
                }
                if let Some(undo) = undo {
                    self.exit_renames(undo);
                }
            }
            // J105-PT105: a base class's fields are set before its parameters are bound: the lines
            // from `bind_at` to here go behind them, where running one could tell.
            let fields_first = !derived
                && constructor.is_some_and(|ctor| {
                    self.params_tell_fields(
                        &ctor.value.params,
                        &fields,
                        !param_fields.is_empty() || brand.is_some(),
                    )
                });
            let bound_to = out.len();
            // J105-SY1 (row 4): the private methods' brand, before the fields, as JS adds it.
            if let Some(brand) = &brand {
                out.push(format!("        self.__dict__[{}] = True", py_str(brand)));
            }
            // J105-PT1: tsc (ES2022) declares the parameter properties before the class's own fields
            // and assigns them after all of these ran: an initializer finds them `undefined`.
            // Where none can look, the assignment alone stands in the declaration's place.
            let assigned: Vec<&FormalParameter<'_>> = constructor
                .map(|ctor| ctor.value.params.items.iter().filter(|p| makes_field(p)))
                .into_iter()
                .flatten()
                .collect();
            let assigned_at = constructor
                .and_then(|ctor| ctor.value.body.as_ref())
                .map_or(c.span, |b| Span::new(b.span.start, b.span.start));
            let unseen = !fields_first
                && param_fields.is_disjoint(&define_fields)
                && fields.iter().all(|f| f.value.as_ref().is_none_or(quiet));
            if unseen {
                self.assign_param_fields(&assigned, assigned_at, out);
            } else {
                for p in &assigned {
                    let BindingPattern::BindingIdentifier(id) = &p.pattern else {
                        continue;
                    };
                    out.push(if define_fields.contains(id.name.as_str()) {
                        format!(
                            "        _js_define_field(self, {}, _JS_UNDEFINED)",
                            py_str(&id.name)
                        )
                    } else {
                        format!("        self.{} = _JS_UNDEFINED", id.name)
                    });
                }
            }
            for field in &fields {
                let key = self
                    .element_key(&field.key)
                    .expect("checked by member_name");
                // ADLC B3 (#27): an arrow (or object method) a field initializer holds is a nested
                // `def` written inside `__init__`, just before the field's assignment: each
                // instance gets its own function, which closes over `self` as a constructor-body
                // arrow does.
                let saved_pre = std::mem::take(&mut self.pre);
                let saved_indent = std::mem::replace(&mut self.cur_indent, 2);
                let names = ctor_names.iter().chain(params.iter().map(|(js, _)| js));
                let tokens = match &field.value {
                    Some(init) => self.field_tokens(init.span(), names),
                    None => Vec::new(),
                };
                let saved_tokens = std::mem::replace(&mut self.field_tokens, tokens);
                let value = match &field.value {
                    Some(init) => self.expr(init).code,
                    // ES2022 class fields: a declared field is an own property holding undefined.
                    None => "_JS_UNDEFINED".to_string(),
                };
                self.cur_indent = saved_indent;
                let pre = std::mem::replace(&mut self.pre, saved_pre);
                // A field initializer does not see the constructor's parameters or locals, but
                // Python's `__init__` scope does: a bare name both declare would read the
                // constructor's, where JS reads the module's.
                if let Some(init) = &field.value {
                    let text = without_strings(&format!("{}\n{value}", pre.join("\n")));
                    let own: Vec<(&String, String)> = ctor_names
                        .iter()
                        .map(|js| (js, self.local_base(js)))
                        .chain(params.iter().map(|(js, py)| (js, py.clone())))
                        .collect();
                    let shadowed = own
                        .iter()
                        .find(|(js, py)| {
                            reads_bare_name(&text, py) && !bound_inside(&self.field_tokens, js)
                        })
                        .map(|(js, _)| js);
                    if let Some(name) = shadowed {
                        let construct = format!(
                            "class field initializer that reads `{name}`, also declared by the constructor"
                        );
                        self.refuse(init.span(), construct);
                    }
                }
                self.field_tokens = saved_tokens;
                // J105-SY3: the field again, for a `this` a base constructor's object return made:
                // only a public field whose initializer names no `this` and needs no lines before it.
                rebound_fields.push((
                    if matches!(field.key, PropertyKey::PrivateIdentifier(_)) {
                        String::new()
                    } else {
                        key.clone()
                    },
                    value.clone(),
                    pre.is_empty() && !mentions(&value, "self"),
                ));
                out.extend(pre);
                // J105-SYX (B3): a field is [[DefineOwnProperty]]: where some class has an
                // accessor of its name, the own dict, so no setter of the chain runs.
                if !matches!(field.key, PropertyKey::PrivateIdentifier(_))
                    && define_fields.contains(&key)
                {
                    out.push(format!(
                        "        _js_define_field(self, {}, {value})",
                        py_str(&key)
                    ));
                } else {
                    out.push(format!("        self.{key} = {value}"));
                }
            }
            if fields_first {
                out[bind_at..].rotate_left(bound_to - bind_at);
            }
            if !unseen {
                self.assign_param_fields(&assigned, assigned_at, out);
            }
            let undo = renamed.clone().map(|r| self.enter_renames(r));
            self.block(body, 2, out);
            if let Some(undo) = undo {
                self.exit_renames(undo);
            }
            if let (Some(at), Some(renamed)) = (first, renamed) {
                self.block_renames.insert(at, renamed);
            }
            // J105-SY3 (driver note after SY2X): a base constructor that returns an object makes it
            // `this` of every class whose `super()` reaches it (`_JsClsAnswer`, raised by
            // `_js_cls_ctor_return`): this class's fields are then defined on that object, and the
            // object travels on to `new` (`_JsClsNew`). A field that needs `this`, a private member,
            // or statements after `super()` would run on an object that is no instance of the class:
            // refused at run time there (`_js_cls_rebound`), never dropped.
            if let Some((from, to)) = super_lines
                && derived
                && !is_error
                && from < to
                && !forwards
                && (!fields.is_empty()
                    || !param_fields.is_empty()
                    || !body.is_empty()
                    || brand.is_some())
            {
                let simple = body.is_empty()
                    && param_fields.is_empty()
                    && brand.is_none()
                    && rebound_fields.iter().all(|(k, _, ok)| *ok && !k.is_empty());
                let pairs = if simple {
                    let items: Vec<String> = rebound_fields
                        .iter()
                        .map(|(k, v, _)| format!("({}, {v})", py_str(k)))
                        .collect();
                    format!(
                        "({}{})",
                        items.join(", "),
                        if items.len() == 1 { "," } else { "" }
                    )
                } else {
                    "None".to_string()
                };
                let mut wrapped = vec!["        try:".to_string()];
                wrapped.extend(out[from..to].iter().map(|line| format!("    {line}")));
                wrapped.push("        except _JsClsAnswer as _js_answer:".to_string());
                wrapped.push(format!(
                    "            _js_cls_rebound(_js_answer.value, {pairs})"
                ));
                wrapped.push("            raise".to_string());
                out.splice(from..to, wrapped);
            }
            if forwards {
                let after = out[bind_at..].join("\n");
                let reads: Vec<String> = params
                    .iter()
                    .enumerate()
                    .filter(|(_, (_, py))| mentions(&after, py))
                    .map(|(at, (_, py))| {
                        format!(
                            "        {py} = _js_args[{at}] if len(_js_args) > {at} else _JS_UNDEFINED"
                        )
                    })
                    .collect();
                out.splice(bind_at..bind_at, reads);
            }
            if fields.is_empty()
                && param_fields.is_empty()
                && body.is_empty()
                && opening.is_empty()
                && !forwards
                && !(derived && constructor.is_none())
            {
                out.push("        pass".to_string());
            }
            self.ctor = saved_ctor;
            // J105-NGX: a base class whose constructor returns a value answers it from `new`.
            if let Some((_, true)) = std::mem::replace(&mut self.ctor_answers, saved_answers) {
                // The header written above (found by its text, should a line have gone in before it).
                let at = out
                    .iter()
                    .rposition(|line| *line == head_line)
                    .unwrap_or(head_at);
                out[at] = format!(
                    "{}, metaclass=_JsClsNew):",
                    &head_line[..head_line.len() - 2]
                );
            }
            self.python_args_ctor = saved_python_args_ctor;
            self.rets.pop();
            self.pop_scope();
        }

        let shadowable: BTreeSet<String> = methods
            .iter()
            .filter(|m| {
                matches!(
                    m.kind,
                    MethodDefinitionKind::Get | MethodDefinitionKind::Set
                ) && !matches!(m.key, PropertyKey::PrivateIdentifier(_))
            })
            .filter_map(|m| property_key_name(&m.key))
            .filter(|k| shadowed_accessors.contains(k))
            .collect();
        let mut property_lines = Vec::new();
        // J105-PT103: a method with a loop may be written twice (`guarded_methods.rs`).
        let mut guarded: Option<super::guarded_methods::Guarded> = None;
        for (m, second) in methods.into_iter().flat_map(|m| [(m, false), (m, true)]) {
            if second && guarded.is_none() {
                continue;
            }
            let written_at = out.len();
            let key = self.element_key(&m.key).expect("checked by member_name");
            let paired_getter = paired_getters.contains(&key);
            let f = &m.value;
            let statements: &[Statement<'_>] =
                f.body.as_ref().map_or(&[], |b| b.statements.as_slice());
            let names = self.params(&f.params);
            let mut locals = self.param_locals(&f.params, &names);
            let mut stack = vec![locals.clone()];
            self.collect_block(statements, &mut stack, &mut locals);
            // The second body's facts are its own (`Key::Var`'s owner).
            self.push_scope(locals, if second { f.span.start } else { m.span.start });
            self.note_own_binds(&f.params, f.span);
            self.rets.push(None);
            let proven = guarded.as_ref().map_or(&[][..], |g| g.params.as_slice());
            self.bind_params(&f.params, proven);
            // J103-UM4: the mode a method row gives it. A kept method is an `async def` whose
            // every `await` is a real one (it runs work at once: a host or a kept function may
            // await it beside other work); a boundary method stays a `def` and crosses into a
            // kept one through `_js_run_sync`.
            let row = (class_key.clone(), key.clone());
            let mode = if m.kind != MethodDefinitionKind::Method || !f.r#async {
                AsyncMode::Erased
            } else if self.ctx.kept_methods.contains(&row) {
                AsyncMode::Kept
            } else if self.ctx.boundary_methods.contains(&row) {
                AsyncMode::Boundary
            } else {
                AsyncMode::Erased
            };
            let saved_fn = self
                .cur_fn
                .replace((format!("{}.{key}", id.name), f.r#async));
            let saved_async = (self.async_fn, self.async_concurrent, self.in_kept_method);
            self.unconsumed.clear();
            if mode != AsyncMode::Erased {
                self.async_fn = Some((mode, self.rets.len(), self.lambda_caps.len(), 0));
            }
            self.async_concurrent = mode == AsyncMode::Kept;
            self.in_kept_method = mode == AsyncMode::Kept;
            // J105-AS1: a package-mode async method: its body a generator read through its class,
            // its name a method answering the promise (`pm_async_wrap`).
            let pm = self.ctx.promise_model && f.r#async && m.kind == MethodDefinitionKind::Method;
            // J105-AS2: an async generator method's body is an async generator's (`pm_agen`).
            let agen = pm && f.generator;
            // J105-FM3 (CMR M2): an async method's `return` adopts a thenable.
            let saved_async_ret = std::mem::replace(
                &mut self.async_ret_depth,
                (f.r#async && !pm).then_some((self.rets.len(), mode == AsyncMode::Kept)),
            );
            let saved_pm = std::mem::replace(
                &mut self.pm_async,
                pm.then_some((self.rets.len(), self.lambda_caps.len())),
            );
            let saved_pm_yields = std::mem::replace(&mut self.pm_yields, 0);
            let saved_agen = std::mem::replace(&mut self.pm_agen, agen.then_some(self.rets.len()));
            if pm {
                self.pm_used = true;
            }
            out.push(String::new());
            if m.kind == MethodDefinitionKind::Get {
                if !names.is_empty() {
                    self.refuse(m.span, "getter with parameters");
                }
                if !paired_getter {
                    out.push("    @property".to_string());
                }
            }
            if m.kind == MethodDefinitionKind::Set && !real_getters.contains(&key) {
                out.push(format!("    def _js_get_{key}(self: _JsAny) -> object:"));
                match &m.key {
                    PropertyKey::PrivateIdentifier(id) => out.push(format!(
                        "        raise _JsTypeError({})",
                        py_str(&format!("'#{}' was defined without a getter", id.name))
                    )),
                    _ => out.push("        return _JS_UNDEFINED".to_string()),
                }
                out.push(String::new());
            }
            // #107: a typed getter's implicit receiver would be the generated class's
            // concrete mypyc type, excluding ordinary Python subclasses of it.
            let mut signature = vec![if m.kind == MethodDefinitionKind::Get {
                "self: _JsAny".to_string()
            } else {
                "self".to_string()
            }];
            // J105-FM2: a JavaScript method takes extra arguments (`extra_params`); a getter or
            // setter is called by a property access, never with any.
            let named = if m.kind == MethodDefinitionKind::Method {
                self.extra_params(&names)
            } else {
                names.clone()
            };
            signature.extend(named.iter().map(|(_, py)| py.clone()));
            // J90-P7: mypyc compiles a property only with a return annotation.
            let returns = if m.kind == MethodDefinitionKind::Get {
                " -> object"
            } else {
                ""
            };
            let (def, py) = if m.kind == MethodDefinitionKind::Set {
                ("def", format!("_js_set_{key}"))
            } else if m.kind == MethodDefinitionKind::Get && paired_getter {
                ("def", format!("_js_get_{key}"))
            } else if mode == AsyncMode::Kept {
                ("async def", self.method_py(&key))
            } else {
                ("def", key.clone())
            };
            out.push(format!(
                "    {def} {py}({}){returns}:",
                signature.join(", ")
            ));
            let method_def_at = out.len() - 1;
            // J105-SY1 (row 5): a generator method's body, as a module `function*`'s (J105-ASX: not
            // an async generator method of package mode, whose body `pm_agen` lowers).
            let saved_generator = std::mem::replace(&mut self.in_generator, f.generator && !agen);
            let saved_yields = std::mem::replace(&mut self.yields, 0);
            let saved_try = std::mem::replace(&mut self.try_depth, 0);
            self.rest_param_line(&f.params, 2, out);
            self.param_defaults(&f.params, &names, 2, out);
            self.hoist_params(&f.params, 2, out);
            let method_body_at = out.len();
            self.block(statements, 2, out);
            if f.generator && !agen {
                if self.yields == 0 {
                    if !ends_in_exit(statements) {
                        out.push("        return".to_string());
                    }
                    out.push("        yield  # a generator method is a generator".to_string());
                }
            } else if !ends_in_exit(statements) {
                out.push("        return _JS_UNDEFINED".to_string());
            }
            if agen && self.pm_yields == 0 {
                out.push("        yield  # an async *method() is a generator".to_string());
            }
            if f.generator && !agen {
                self.gen_check_lambdas(&out[method_def_at..], m.span);
                // GY1: a held call binds its parameters (defaults, patterns) where JS does, at the call.
                let first = method_def_at + 1;
                let named = match &m.key {
                    PropertyKey::PrivateIdentifier(id) => format!("#{}", id.name),
                    key => property_key_name(key).unwrap_or_default(),
                };
                let held = method_body_at > first && self.ctx.held_methods.contains(&named);
                if (held || self.ctx.gen_closes)
                    && !gen_wrap(out, method_def_at, first, method_body_at - first, &py)
                {
                    self.refuse(m.span, "generator method");
                }
                // Python's own loops (a spread, `Array.from`) take the generator object's iterator, which
                // closes it; `_js_gen_raw` takes the object.
                if self.ctx.gen_closes && py == "__iter__" {
                    out[method_def_at] = "    def _js_iter(self):".to_string();
                    out.push(String::new());
                    out.push("    def __iter__(self):".to_string());
                    out.push("        return iter(self._js_iter())".to_string());
                }
            }
            if pm {
                self.pm_check_lambdas(&out[method_def_at..], m.span);
                let wrapper = if agen {
                    pm_agen_wrap(&mut out[method_def_at], &py, Some(&class_owner))
                } else {
                    pm_async_wrap(
                        &mut out[method_def_at],
                        &py,
                        self.pm_yields > 0,
                        Some(&class_owner),
                    )
                };
                out.extend(wrapper);
            }
            self.pm_async = saved_pm;
            self.pm_agen = saved_agen;
            self.pm_yields = saved_pm_yields;
            self.in_generator = saved_generator;
            self.yields = saved_yields;
            self.try_depth = saved_try;
            // J103-UM4: a row is held to what the body does, as a function's is.
            if let Some((_, _, _, 0)) = self.async_fn
                && mode != AsyncMode::Erased
            {
                let construct = if mode == AsyncMode::Kept {
                    "async_kept row for a method that needs no event loop"
                } else {
                    "async_boundary row for a method that awaits no kept function or method"
                };
                self.refuse(m.span, construct);
            }
            if mode == AsyncMode::Kept {
                self.unobserved_at_end();
            }
            // J103-UM5: the public name of a kept public method of an exported class, when its
            // row keeps one: a sync `def` crossing into the private kept body.
            if mode == AsyncMode::Kept && self.ctx.public_kept.get(&row) == Some(&true) {
                let wrapper = sync_wrapper(&out[method_def_at], &py, &key, "    ");
                out.extend(wrapper.into_iter().skip(1));
            }
            (self.async_fn, self.async_concurrent, self.in_kept_method) = saved_async;
            self.async_ret_depth = saved_async_ret;
            self.cur_fn = saved_fn;
            self.rets.pop();
            self.pop_scope();
            guarded = match guarded.take() {
                Some(plan) => {
                    self.join_guarded(plan, written_at, out);
                    None
                }
                None => self.guarded_method(c, m, &names, out, written_at),
            };
            if m.kind == MethodDefinitionKind::Set {
                // #107: mypyc rejects @x.setter on a non-native class. Construct the
                // same property from its two functions, keeping the ordinary Python ABI.
                property_lines.push(format!(
                    "setattr({name}, {}, _js_b_property({name}._js_get_{key}, {name}.{py}))",
                    py_str(&key)
                ));
            }
            if let PropertyKey::PrivateIdentifier(id) = &m.key
                && m.kind == MethodDefinitionKind::Get
                && private_getter_only.contains(id.name.as_str())
            {
                out.push(String::new());
                out.push(format!("    def _js_set_{key}(self, _js_value):"));
                out.push(format!(
                    "        raise _JsTypeError({})",
                    py_str(&format!("'#{}' was defined without a setter", id.name))
                ));
                property_lines.push(format!(
                    "setattr({name}, {}, _js_b_property({name}._js_get_{key}, {name}._js_set_{key}))",
                    py_str(&key)
                ));
            }
        }
        // J105-SYX (B3): an accessor some class's field may shadow with an own property defers
        // to that own property (`_js_shadowable`), as JS's lookup finds it first.
        for key in &shadowable {
            if paired_getters.contains(key) {
                property_lines.push(format!(
                    "setattr({name}, {}, _js_shadowable(getattr({name}, {}), {}))",
                    py_str(key),
                    py_str(key),
                    py_str(key)
                ));
            } else {
                out.push(String::new());
                out.push(format!(
                    "    {key} = _js_shadowable({key}, {})",
                    py_str(key)
                ));
            }
        }
        // Delayed properties were not present for Error.__init_subclass__. Restore its
        // own-property precedence before any static initializer can construct an instance.
        for key in paired_getters
            .iter()
            .filter(|key| matches!(key.as_str(), "message" | "stack" | "cause"))
        {
            if is_error {
                property_lines.push(format!("_js_cls_error_accessor({name}, {})", py_str(key)));
            } else if derived {
                property_lines.push(format!("if _js_b_issubclass({name}, _JsError):"));
                property_lines.push(format!(
                    "    _js_cls_error_accessor({name}, {})",
                    py_str(key)
                ));
            }
        }
        // J88-2: static methods, lowered with no class context (so `this` is refused).
        let instance_ctx = self.class_ctx.take();
        self.instance_super = None;
        // J105-SY2: `super.x` in a static method of a derived class: the base class's `x`.
        let saved_static_super = std::mem::replace(
            &mut self.static_super,
            error_base.clone().filter(|_| derived),
        );
        let saved_method_super = std::mem::replace(
            &mut self.static_method_super,
            error_base
                .clone()
                .filter(|_| derived)
                .map(|_| (name.clone(), false)),
        );
        for m in statics {
            let key = match &m.key {
                PropertyKey::PrivateIdentifier(_) => self.element_key(&m.key),
                _ => self.member_name(&m.key, m.span, is_error),
            };
            let Some(key) = key else {
                continue;
            };
            let f = &m.value;
            let statements: &[Statement<'_>] =
                f.body.as_ref().map_or(&[], |b| b.statements.as_slice());
            let names = self.params(&f.params);
            let mut locals = self.param_locals(&f.params, &names);
            let mut stack = vec![locals.clone()];
            self.collect_block(statements, &mut stack, &mut locals);
            self.push_scope(locals, m.span.start);
            self.note_own_binds(&f.params, f.span);
            self.rets.push(None);
            self.bind_params(&f.params, &[]);
            // J105-AS1: a package-mode static async method: its body a generator read through
            // its class, its name a static method answering the promise (`pm_async_wrap`).
            let pm = self.ctx.promise_model
                && f.r#async
                && !f.generator
                && m.kind == MethodDefinitionKind::Method;
            let saved_pm = std::mem::replace(
                &mut self.pm_async,
                pm.then_some((self.rets.len(), self.lambda_caps.len())),
            );
            // J105-PT3: an erased one returns as an instance's does (`async_answer`, `note_tail_calls`).
            let saved_async_ret = std::mem::replace(
                &mut self.async_ret_depth,
                (f.r#async && !pm).then_some((self.rets.len(), false)),
            );
            let saved_pm_yields = std::mem::replace(&mut self.pm_yields, 0);
            if pm {
                self.pm_used = true;
            }
            // J105-PM2 (object model 6.5): a static method that reads `this` takes its receiver keyword-only, as a
            // function does (FM3); `@_JsObStaticThis` hands `C.m(...)` the class `C` (a subclass, `new this(...)`
            // builds that one). J105-OC8: of an async one (`pm`), the function that answers the promise is that.
            let static_this = self.static_reads_this(m);
            out.push(String::new());
            out.push(if static_this && !pm {
                "    @_JsObStaticThis".to_string()
            } else {
                "    @staticmethod".to_string()
            });
            // J105-SYX (M1): a static getter / setter is `_js_sg_<name>` / `_js_ss_<name>`, the
            // two halves of the `_js_static_accessor` set after the class (`static_lines`).
            let def = match m.kind {
                MethodDefinitionKind::Get => format!("_js_sg_{key}"),
                MethodDefinitionKind::Set => format!("_js_ss_{key}"),
                MethodDefinitionKind::Method if apart.contains(&key) => apart_def(&key),
                _ => key.clone(),
            };
            // J105-FMX (B1): a static method takes JS's arity (`*_js_extra`).
            let named = if m.kind == MethodDefinitionKind::Method {
                self.extra_params(&names)
            } else {
                names.clone()
            };
            self.static_accessor = m.kind != MethodDefinitionKind::Method;
            if let Some((_, takes_this)) = &mut self.static_method_super {
                *takes_this = static_this;
            }
            if static_this {
                self.this_frames.push(Some(false));
            }
            let def_at = out.len();
            let head = format!("    def {def}({}):", join_params(&named));
            out.push(if static_this {
                with_this_param(&head)
            } else {
                head
            });
            self.rest_param_line(&f.params, 2, out);
            self.param_defaults(&f.params, &names, 2, out);
            self.hoist_params(&f.params, 2, out);
            self.block(statements, 2, out);
            if static_this {
                self.this_frames.pop();
            }
            if !ends_in_exit(statements) {
                out.push("        return _JS_UNDEFINED".to_string());
            }
            if pm {
                self.pm_check_lambdas(&out[def_at..], m.span);
                let mut wrapper = pm_async_wrap(
                    &mut out[def_at],
                    &def,
                    self.pm_yields > 0,
                    Some(&class_owner),
                );
                let kind = if static_this {
                    "_JsObStaticThis"
                } else {
                    "staticmethod"
                };
                wrapper.insert(1, format!("    @{kind}"));
                out.extend(wrapper);
            }
            self.async_ret_depth = saved_async_ret;
            self.pm_async = saved_pm;
            self.pm_yields = saved_pm_yields;
            self.rets.pop();
            self.pop_scope();
        }
        for key in &apart {
            out.extend(apart_setter(key));
        }
        self.static_super = saved_static_super;
        self.static_method_super = saved_method_super;
        self.static_accessor = false;
        // J105-SY1 (row 2): the static fields and blocks, in source order, once the class exists
        // (after its body, as JS runs them): `this` is the class. Written after the class
        // statement (`class_decl`).
        let saved_static = self
            .static_this
            .replace((name.clone(), known_statics.clone()));
        let base_py = match &c.heritage {
            Some(h) => match strip(&h.expression) {
                Expression::Identifier(b) if !self.is_scoped(b.name.as_str()) => {
                    self.classes.get(b.name.as_str()).cloned()
                }
                _ => None,
            },
            None => None,
        };
        self.static_super = base_py;
        let mut lines = property_lines;
        for key in &apart {
            let (named, accessor) = apart_lines(&name, key);
            lines.push(named);
            lines.push(static_slot_write(&name, key, &accessor));
        }
        for key in &static_accessors {
            let half = |kind: MethodDefinitionKind, prefix: &str| {
                if static_kinds.get(key).is_some_and(|k| k.contains(&kind)) {
                    format!("{name}.{prefix}{key}")
                } else {
                    "None".to_string()
                }
            };
            let accessor = format!(
                "_js_static_accessor({}, {})",
                half(MethodDefinitionKind::Get, "_js_sg_"),
                half(MethodDefinitionKind::Set, "_js_ss_")
            );
            lines.push(static_slot_write(&name, key, &accessor));
        }
        for init in &static_inits {
            match init {
                StaticInit::Field(p, key) => {
                    let saved_pre = std::mem::take(&mut self.pre);
                    let saved_indent = std::mem::replace(&mut self.cur_indent, 0);
                    // J105-OC1: a module's class runs it as the module runs an initializer, so a function
                    // value in it is a module-level `def` written before the field's line.
                    let at_module = self.module_init || self.scopes.is_empty();
                    let saved_init = std::mem::replace(&mut self.module_init, at_module);
                    let value = match &p.value {
                        Some(init) => self.expr(init).code,
                        None => "_JS_UNDEFINED".to_string(),
                    };
                    self.module_init = saved_init;
                    self.cur_indent = saved_indent;
                    let pre = std::mem::replace(&mut self.pre, saved_pre);
                    lines.extend(pre);
                    if matches!(p.key, PropertyKey::PrivateIdentifier(_)) {
                        lines.push(format!("{name}.{key} = {value}"));
                    } else {
                        lines.push(static_slot_write(&name, key, &value));
                    }
                }
                StaticInit::Block(b) => self.static_block(b, &mut lines),
            }
        }
        self.static_this = saved_static;
        self.static_lines = lines;
        self.local_apart = outer_apart;
        self.static_super = outer_super;
        self.instance_super = outer_instance_super;
        self.privates.pop();
        drop(instance_ctx);
        self.this_frames.pop();
        self.class_ctx = saved;
        self.cur_class = saved_class;
    }

    /// J105-SY1 (row 2): `static { ... }`: the body of a `def _js_static<n>():` called at once,
    /// as a module-level statement is (`module_statement`): its declarations are that function's
    /// locals, and a module `let` it assigns is declared `global` there.
    fn static_block(&mut self, b: &StaticBlock<'_>, out: &mut Vec<String>) {
        let name = format!("_js_static{}", self.top_statements);
        self.top_statements += 1;
        let stmts = b.body.as_slice();
        let mut locals = HashSet::new();
        let mut stack = vec![locals.clone()];
        self.collect_block(stmts, &mut stack, &mut locals);
        self.push_scope(locals, b.span.start);
        self.rets.push(None);
        self.global_writes.push(BTreeSet::new());
        out.push(format!("def {name}():"));
        let def_at = out.len();
        self.block(stmts, 1, out);
        if out.len() == def_at {
            out.push("    pass".to_string());
        }
        let writes = self.global_writes.pop().unwrap_or_default();
        self.let_writes.extend(writes.iter().cloned());
        if !writes.is_empty() {
            let names: Vec<String> = writes.iter().map(|n| self.globals[n].clone()).collect();
            out.insert(def_at, format!("    global {}", names.join(", ")));
        }
        self.rets.pop();
        self.pop_scope();
        out.push(format!("{name}()"));
    }

    /// A class member's name, which is also its Python attribute: a plain identifier that is not a
    /// Python keyword, not one the runtime or Python reserves, and for an Error subclass not one of
    /// the attributes Python's exceptions already carry.
    ///
    /// J105-MA3: a `_`-prefixed member (`_meta`) is its own attribute too. The runtime's own
    /// attributes all start `_js` (any case: `_js_name`, `_js_own`, `_js_frozen`, ...), and the
    /// runtime shows a `_`-prefixed instance attribute to JS only when the class lists it in
    /// `_js_own` (`_js_object_get`, `_js_put`, `_js_own_property_names`, `_js_in`). A `__`-prefix
    /// stays refused: Python mangles `self.__x` inside a class body.
    ///
    /// J105-CMX (CMR m2): the attribute bag's own check (`bag_name_ok`) refuses more: `stack` on an
    /// Error subclass and `then` on any class. A declared field is an own, enumerable property
    /// from construction on in both: JS's class field redefines V8's non-enumerable `stack` as
    /// `undefined` (fixture `cmx/m2_declared_stack_field`). Only an undeclared member, absent until
    /// assigned, differs from JS there. Keep the two lists apart: a bag-only name goes in
    /// `bag_name_ok` alone.
    fn member_name(&mut self, key: &PropertyKey<'_>, span: Span, is_error: bool) -> Option<String> {
        let Some(name) = property_key_name(key) else {
            self.refuse(span, "class member key");
            return None;
        };
        self.member_named(&name, span, is_error)
    }

    /// `member_name` of a name.
    fn member_named(&mut self, name: &str, span: Span, is_error: bool) -> Option<String> {
        // `property_key_name` answers no other; a parameter may be named so.
        if !name.is_ascii() || name.contains('$') {
            self.refuse(span, "class member key");
            return None;
        }
        let name = name.to_string();
        if is_py_keyword(&name) && !name.starts_with("__") {
            // J105-SY3 (q14): kept, spelled through `kwattr` where Python syntax cannot.
            self.kw_members.push((name.clone(), span));
            return Some(name);
        }
        if is_py_keyword(&name)
            || name.starts_with("__")
            || name.to_ascii_lowercase().starts_with("_js")
            || (is_error && matches!(name.as_str(), "args" | "with_traceback" | "add_note"))
        {
            let construct = format!("class member named {name}");
            self.refuse(span, construct);
            return None;
        }
        Some(name)
    }

    /// J105-PT105: whether binding the parameters of a base class's constructor (a default, a pattern) before the
    /// class's `fields` could be told from JS's order, the fields first. Not where one of the two only makes values,
    /// unless a parameter names `this`, which has the fields already in JS (`others`: the class has parameter
    /// properties or private methods, which `this` has by then too).
    fn params_tell_fields(
        &self,
        params: &FormalParameters<'_>,
        fields: &[&PropertyDefinition<'_>],
        others: bool,
    ) -> bool {
        let mut before: Vec<&str> = Vec::new();
        let mut acts = params
            .rest
            .as_ref()
            .is_some_and(|r| !matches!(r.rest.argument, BindingPattern::BindingIdentifier(_)));
        for p in &params.items {
            let BindingPattern::BindingIdentifier(id) = &p.pattern else {
                acts = true;
                break;
            };
            acts |= p.initializer.as_ref().is_some_and(|e| {
                let earlier = matches!(strip(e), Expression::Identifier(read) if before.contains(&read.name.as_str()));
                !earlier && !self.only_makes(e)
            });
            before.push(id.name.as_str());
        }
        let field_acts =
            |f: &&PropertyDefinition<'_>| f.value.as_ref().is_some_and(|e| !self.only_makes(e));
        acts && (fields.iter().any(field_acts)
            || (others || !fields.is_empty()) && mentions(self.text(params.span), "this"))
    }

    /// Evaluating `e` makes a value and does nothing else: it runs no code of the program, reads no binding and
    /// cannot throw. A template that holds an expression may call its `toString`.
    fn only_makes(&self, e: &Expression<'_>) -> bool {
        let unshadowed = Builtins {
            number: false,
            math: false,
        };
        match strip(e) {
            Expression::Identifier(id) => id.name == "undefined",
            Expression::NewExpression(n) => {
                n.arguments.is_empty()
                    && matches!(&n.callee, Expression::Identifier(id)
                        if matches!(id.name.as_str(), "Map" | "Set" | "WeakMap" | "WeakSet") && self.names_global(&id.name))
            }
            e => pure_value(e, unshadowed) && !self.text(e.span()).contains("${"),
        }
    }

    /// J105-PT1: `this.x = x`, the statement tsc writes for each parameter property, in order. It
    /// stands at the brace that opens the body, where no reference of the source can.
    fn assign_param_fields(
        &mut self,
        params: &[&FormalParameter<'_>],
        at: Span,
        out: &mut Vec<String>,
    ) {
        for p in params {
            let BindingPattern::BindingIdentifier(id) = &p.pattern else {
                continue;
            };
            let allocator = Allocator::default();
            let text = format!("this.{0} = {0}", id.name);
            let Ok(Expression::AssignmentExpression(mut a)) =
                Parser::new(&allocator, &text, SourceType::ts()).parse_expression()
            else {
                self.refuse(p.span, "class member key");
                continue;
            };
            a.span = at;
            if let AssignmentTarget::StaticMemberExpression(m) = &mut a.left {
                m.span = at;
                m.property.span = at;
                if let Expression::ThisExpression(this) = &mut m.object {
                    this.span = at;
                }
            }
            if let Expression::Identifier(value) = &mut a.right {
                value.span = at;
            }
            self.assignment(&a, 2, out);
        }
    }

    /// J105-CM1 (C05): what the compiled base class `name` (and its compiled bases) give a
    /// subclass: the members they assign or declare as data, and the names they answer from the
    /// class (methods, getters), which a subclass's assigned member may not shadow.
    fn inherited_members(
        &self,
        name: &str,
    ) -> (BTreeSet<String>, BTreeSet<String>, BTreeSet<String>) {
        let mut members = BTreeSet::new();
        let mut callables = BTreeSet::new();
        let mut accessors = BTreeSet::new();
        let mut key = self.class_key(name);
        let mut depth = 0;
        while let Some(k) = key.take()
            && depth < 64
        {
            depth += 1;
            let Some(info) = self.ctx.class_infos.get(&k) else {
                break;
            };
            members.extend(info.assigned.iter().cloned());
            members.extend(info.fields.iter().cloned());
            // J105-SYX (M4): a base's getter / setter is a declared member (`this.v = x` runs
            // its setter); only its methods are callables.
            for name in info.declared.difference(&info.fields) {
                if info.sync_methods.contains(name) || info.async_methods.contains(name) {
                    callables.insert(name.clone());
                } else {
                    members.insert(name.clone());
                    accessors.insert(name.clone());
                }
            }
            if let Some(base) = info.base.as_deref().filter(|b| !b.is_empty())
                && let Some((module, _)) = k.rsplit_once('#')
            {
                key = Some(format!("{module}#{base}"));
            }
        }
        let members = members.difference(&callables).cloned().collect();
        (members, callables, accessors)
    }

    /// J105-SYX (B3): the base of compiled class `key`, resolved in its module.
    pub(super) fn class_base_key(&self, key: &str) -> Option<String> {
        self.ctx.base_key(key)
    }

    /// J105-SY2: a static method `name` some class on the chain above the class being lowered
    /// declares (a compiled class of this module, as `class_static_methods` lists them).
    pub(super) fn base_static_method(&self, name: &str) -> bool {
        let Some(key) = self.cur_class.as_ref() else {
            return false;
        };
        let chain = self.class_chain(key);
        chain.iter().skip(1).any(|k| {
            k.rsplit_once('#').is_some_and(|(module, class)| {
                module == self.ctx.path
                    && self
                        .class_static_methods
                        .get(class)
                        .is_some_and(|names| names.contains(name))
            })
        })
    }

    /// J105-SY2: the nearest class above the class being lowered (a compiled one) that names
    /// `key` declares it as a getter or a method (not a field, not a setter alone); a name Python
    /// would spell otherwise (a keyword, `_js` / `__` prefixed) is never one.
    pub(super) fn base_member_is_getter_or_method(&self, key: &str) -> bool {
        let Some(cur) = self.cur_class.as_ref() else {
            return false;
        };
        for k in self.class_chain(cur).iter().skip(1) {
            let Some(info) = self.ctx.class_infos.get(k) else {
                return false;
            };
            if info.getter_names.contains(key) || info.sync_methods.contains(key) {
                return !info.fields.contains(key) && !info.field_names.contains(key);
            }
            if info.declared.contains(key) || info.field_names.contains(key) {
                return false;
            }
        }
        false
    }

    /// J105-SY2: some class on the chain from compiled class `key` up declares `method` as a
    /// method (not a getter, a setter or a field).
    pub(super) fn chain_has_method(&self, key: &str, method: &str) -> bool {
        self.class_chain(key).iter().any(|k| {
            self.ctx.class_infos.get(k).is_some_and(|info| {
                info.sync_methods.contains(method) && !info.fields.contains(method)
            })
        })
    }

    /// J105-LMF6b: the names of `members` (of the class itself: `of_class`) of the class `class` of this module that
    /// may hold a function: neither `methods` nor a field declared as data. Data of an `Object.prototype` name counts:
    /// a helper would answer for the inherited method, where any other name raises.
    fn fields_of_functions(
        &self,
        class: &str,
        of_class: bool,
        members: &BTreeSet<String>,
        methods: &BTreeSet<String>,
    ) -> BTreeSet<String> {
        let key = format!("{}#{class}", self.ctx.path);
        let info = self.ctx.class_infos.get(&key);
        let data =
            |name: &String| info.is_some_and(|i| i.uncalled.contains(&(of_class, name.clone())));
        members
            .iter()
            .filter(|name| !methods.contains(*name) && (is_object_proto_name(name) || !data(name)))
            .cloned()
            .collect()
    }

    /// J105-LMF6 (M2): the static member `name` that `class`, a compiled class named here, has or
    /// inherits is no method: an accessor, or a field.
    pub(super) fn static_value(&self, class: &str, name: &str) -> bool {
        self.ctx
            .modules
            .get(&self.ctx.path)
            .and_then(|m| m.class_keys.get(class))
            .and_then(|key| {
                self.class_chain(key)
                    .iter()
                    .find_map(|k| self.ctx.class_infos.get(k)?.statics.get(name).copied())
            })
            .is_some_and(|method| !method)
    }

    /// J105-SYX (B3): the classes on the prototype chain of `key`, itself first.
    fn class_chain(&self, key: &str) -> Vec<String> {
        self.ctx.chain(key)
    }

    /// J105-G1F: `name`, a class of this module, extends a function of the module (or a value that
    /// is no class the compiler knows): the function's own properties are statics it inherits.
    pub(super) fn extends_function(&self, name: &str) -> bool {
        let key = format!("{}#{name}", self.ctx.path);
        let base = self.ctx.class_infos.get(&key);
        base.and_then(|info| info.base.as_deref()).is_some_and(|b| {
            self.globals.contains_key(b)
                && !self.classes.contains_key(b)
                && !self.error_classes.contains(b)
        })
    }

    /// J105-SYX (B3): over every chain an instance of class `key` may have (its own and its
    /// subclasses'), the names of `key`'s fields some class there has an accessor for, and the
    /// names of `key`'s accessors some class there has a field for; and every accessor of theirs.
    fn chain_clashes(&self, key: &str) -> (BTreeSet<String>, BTreeSet<String>, BTreeSet<String>) {
        let Some(own) = self.ctx.class_infos.get(key) else {
            return Default::default();
        };
        let mut fields = BTreeSet::new();
        let mut accessors = BTreeSet::new();
        let members = self.chain_members.get_or_init(|| {
            let mut members: HashMap<String, Vec<String>> = HashMap::new();
            for other in self.ctx.class_infos.keys() {
                for k in self.class_chain(other) {
                    members.entry(k).or_default().push(other.clone());
                }
            }
            members
        });
        // Every class above or below `key`, once.
        let mut near: BTreeSet<String> = BTreeSet::new();
        let below = members.get(key).into_iter().flatten();
        for other in below {
            // What is above `key` is above each of them.
            let mut at = Some(other.clone());
            while let Some(k) = at.filter(|k| near.insert(k.clone())) {
                at = self.ctx.base_key(&k);
            }
        }
        for k in near.iter().filter(|k| *k != key) {
            if let Some(info) = self.ctx.class_infos.get(k) {
                fields.extend(info.field_names.iter().cloned());
                accessors.extend(info.accessor_names.iter().cloned());
            }
        }
        let define = own.field_names.intersection(&accessors).cloned().collect();
        let shadowed = own.accessor_names.intersection(&fields).cloned().collect();
        (define, shadowed, accessors)
    }

    /// `this.<name>` inside a class: the attribute, which the class (or Error) must declare.
    /// Whether `object.name` names a method (J86-R finding 3). On `this` the class decides
    /// exactly; on any other receiver the name does (the dictionary's `builtin-methods` lists and
    /// method rows, every class).
    pub(super) fn is_method_name(&self, object: &Expression<'_>, name: &str) -> bool {
        if self.class_this(object) {
            return self
                .class_ctx
                .as_ref()
                .is_some_and(|class| class.methods.contains(name));
        }
        is_js_method_name(name)
            || is_method_row(name)
            || match &self.ctx.read_methods {
                // J103-U5 (row 4): scoped to the classes that can reach this module by import.
                Some(names) => names.contains(name),
                None => self.ctx.class_methods.contains(name),
            }
    }

    /// J105-FM2b row 1 (FM1 spec 6.1): a member named like a method, read as a value, stays
    /// refused only where the method is certain: on `this` (FM3 owns `this`), on a name proven a
    /// string, an array, a Map, a number or a match array, and on a receiver whose declared type is
    /// compiled classes one of which has `name` as a method (or any member that is not a data
    /// field). A class itself reads through `_js_get` too (a static getter runs; a static method
    /// stops loudly at run time). Any other receiver reads through `_js_get`, which answers a field (an
    /// event's `at`, a token's `end`, a record's `split`, a tag's `test` holding a function) and
    /// stops loudly at run time on a class's or a builtin's method.
    pub(super) fn method_value_refused(&mut self, object: &Expression<'_>, name: &str) -> bool {
        if self.class_this(object) {
            return true;
        }
        // A name proven a string, an array or a Map (a builtin's method value is not compiled).
        if let Expression::Identifier(id) = strip(object)
            && let Some(key) = self.var_key(id.name.as_str())
            && self
                .current(&key)
                .is_some_and(|f| !f.top && (f.str_ || f.list || f.map || f.num || f.match_))
            && (is_js_method_name(name) || is_method_row(name))
        {
            return true;
        }
        self.decl_of(object).classes.is_some_and(|keys| {
            keys.iter().any(|key| {
                self.ctx.class_infos.get(key).is_none_or(|info| {
                    info.sync_methods.contains(name)
                        || info.async_methods.contains(name)
                        || (info.declared.contains(name) && !info.fields.contains(name))
                })
            })
        })
    }

    /// Whether a compiled or adapter class defines `name` as a method.
    pub(super) fn is_class_method_name(&self, name: &str) -> bool {
        self.imported_methods.contains(name)
            || match &self.ctx.read_methods {
                Some(names) => names.contains(name),
                None => self.ctx.class_methods.contains(name),
            }
    }

    pub(super) fn py_of_proven_string(&mut self, e: &Expression<'_>) -> bool {
        if matches!(
            strip(e),
            Expression::StringLiteral(_) | Expression::TemplateLiteral(_)
        ) {
            return true;
        }
        let Expression::Identifier(id) = strip(e) else {
            return false;
        };
        let Some(key) = self.var_key(id.name.as_str()) else {
            return false;
        };
        self.current(&key).is_some_and(|f| !f.top && f.str_)
    }

    /// J105-FM3: `this` that is a compiled class's `self` (in a class body, or an arrow in one),
    /// as opposed to a non-arrow function's own `this` (`_js_this`) or the module's: only this one
    /// takes the class's own paths (`self.x`, declared members, its methods).
    pub(super) fn class_this(&self, e: &Expression<'_>) -> bool {
        matches!(strip(e), Expression::ThisExpression(_)) && self.class_ctx.is_some()
    }

    /// J105-SY1 (rows 3-4): the private names class `c` declares, each with its attribute. A
    /// name outside the ASCII identifiers a member may have, or declared twice (a getter and a
    /// setter pair excepted), is refused.
    fn private_scope(
        &mut self,
        c: &Class<'_>,
        name: &str,
        class_py: &str,
        base: Option<&str>,
    ) -> HashMap<String, Private> {
        let derived = base.is_some_and(|b| b != "_JsError" && b != "_JsPyArgsError");
        let no_builtins = Builtins {
            number: false,
            math: false,
        };
        let checked = derived
            || c.body.body.iter().any(|element| {
                matches!(element, ClassElement::PropertyDefinition(p)
                    if !p.r#static && p.value.as_ref().is_some_and(|e| !pure_value(e, no_builtins)))
            });
        // FNV-1a over the class's module, name and position: stable from run to run.
        let mut hash: u32 = 0x811c_9dc5;
        for byte in format!("{}#{name}@{}", self.ctx.path, c.span.start).bytes() {
            hash ^= u32::from(byte);
            hash = hash.wrapping_mul(0x0100_0193);
        }
        let mut out: HashMap<String, Private> = HashMap::new();
        for element in &c.body.body {
            let (key, span, kind) = match element {
                ClassElement::PropertyDefinition(p) => {
                    let kind = if p.r#static {
                        PrivateKind::StaticField
                    } else {
                        PrivateKind::Field
                    };
                    (&p.key, p.span, kind)
                }
                ClassElement::MethodDefinition(m) if m.value.body.is_some() => {
                    let kind = match (m.r#static, m.kind) {
                        (true, _) => PrivateKind::StaticMethod,
                        (false, MethodDefinitionKind::Method) => PrivateKind::Method,
                        _ => PrivateKind::Accessor,
                    };
                    (&m.key, m.span, kind)
                }
                _ => continue,
            };
            let generator =
                matches!(element, ClassElement::MethodDefinition(m) if m.value.generator);
            let takes = match element {
                ClassElement::MethodDefinition(m) => {
                    let params = &m.value.params;
                    Some((params.items.len(), params.rest.is_some()))
                }
                _ => None,
            };
            let PropertyKey::PrivateIdentifier(id) = key else {
                continue;
            };
            let ok = {
                let mut chars = id.name.chars();
                chars
                    .next()
                    .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
                    && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
            };
            if !ok {
                self.refuse(span, "class member key");
                continue;
            }
            if let Some(seen) = out.get(id.name.as_str()) {
                if !(seen.kind == PrivateKind::Accessor && kind == PrivateKind::Accessor) {
                    self.refuse(span, "duplicate class member");
                }
                continue;
            }
            out.insert(
                id.name.to_string(),
                Private {
                    attr: format!("_js_p_{hash:08x}_{}", id.name),
                    kind,
                    class_py: class_py.to_string(),
                    derived,
                    checked,
                    generator,
                    takes,
                    brand: None,
                },
            );
        }
        let methods = out
            .values()
            .any(|p| matches!(p.kind, PrivateKind::Method | PrivateKind::Accessor));
        if derived && methods {
            for private in out.values_mut() {
                private.brand = Some(format!("_js_p_{hash:08x}_"));
            }
        }
        out
    }

    /// The private name `name` as the code at hand sees it (the innermost class declaring it).
    pub(super) fn private(&self, name: &str) -> Option<Private> {
        self.privates
            .iter()
            .rev()
            .find_map(|scope| scope.get(name))
            .cloned()
    }

    /// A class element's Python name: its attribute for a private name, else its own name.
    fn element_key(&self, key: &PropertyKey<'_>) -> Option<String> {
        match key {
            PropertyKey::PrivateIdentifier(id) => self.private(id.name.as_str()).map(|p| p.attr),
            _ if self.is_symbol_iterator_key(key) => Some("__iter__".to_string()),
            _ => property_key_name(key),
        }
    }

    /// J105-SY1 (row 5): `[Symbol.iterator]`, the builtin `Symbol` (not a local of that name).
    fn is_symbol_iterator_key(&self, key: &PropertyKey<'_>) -> bool {
        matches!(key, PropertyKey::StaticMemberExpression(m)
            if m.property.name == "iterator"
                && matches!(&m.object, Expression::Identifier(s) if s.name == "Symbol")
                && self.names_global("Symbol"))
    }

    /// Whether `object` is `this` in an instance method, constructor or field initializer.
    pub(super) fn instance_this(&self, object: &Expression<'_>) -> bool {
        matches!(strip(object), Expression::ThisExpression(_))
            && self.static_this.is_none()
            && self.class_ctx.is_some()
            && !self.before_super
    }

    /// J105-SY1 (row 3): `o.#x` read as a value. A field of `this` is the attribute itself (a
    /// missing one is `_JsObject.__getattr__`'s brand TypeError); any other receiver is checked
    /// (`_js_private_get`: Node's TypeError for an object whose class did not declare `#x`). A
    /// private method read as a value is refused, as a method read as a value is.
    pub(super) fn private_read(&mut self, p: &PrivateFieldExpression<'_>) -> Py {
        if p.optional {
            return self.refuse(p.span, "optional chaining");
        }
        let name = p.field.name.as_str();
        let Some(private) = self.private(name) else {
            return self.refuse(p.span, "expression");
        };
        let this = self.instance_this(&p.object);
        let attr = &private.attr;
        match private.kind {
            PrivateKind::Method | PrivateKind::StaticMethod => {
                let construct = method_as_value(&format!("#{name}"));
                self.refuse(p.span, construct)
            }
            PrivateKind::Field if this => Py::atom(format!("self.{attr}")),
            PrivateKind::Accessor if this && private.brand.is_none() => {
                Py::atom(format!("self.{attr}"))
            }
            PrivateKind::Accessor => {
                let object = if this {
                    "self".to_string()
                } else {
                    self.expr(&p.object).code
                };
                Py::atom(format!(
                    "_js_private_accessor(getattr, {object}, {}, {}, {})",
                    private.class_py,
                    py_str(attr),
                    private.brand_arg()
                ))
            }
            PrivateKind::Field | PrivateKind::StaticField => {
                let object = self.expr(&p.object);
                Py::atom(format!(
                    "_js_private_get({}, {})",
                    object.code,
                    py_str(attr)
                ))
            }
        }
    }

    /// J105-SY1 (row 3): the write of `value` to `o.#x` (`object` is `o` lowered, `None` for an
    /// instance's `this`). A statement form when `stmt`; else a value (the value written).
    pub(super) fn private_write(
        &self,
        private: &Private,
        object: Option<&str>,
        value: &str,
        stmt: bool,
    ) -> String {
        let attr = &private.attr;
        match (private.kind, object) {
            (PrivateKind::Field, None) if stmt && !private.checked => {
                format!("self.{attr} = {value}")
            }
            (PrivateKind::Accessor, None) if stmt && private.brand.is_none() => {
                format!("self.{attr} = {value}")
            }
            (PrivateKind::Accessor, o) => format!(
                "_js_private_accessor(setattr, {}, {}, {}, {}, {value})",
                o.unwrap_or("self"),
                private.class_py,
                py_str(attr),
                private.brand_arg()
            ),
            (_, o) => format!(
                "_js_private_set({}, {}, {value})",
                o.unwrap_or("self"),
                py_str(attr)
            ),
        }
    }

    /// J105-SY1 (row 3): `o.#x = v`, `o.#x op= v`, `o.#x ??= v` (and `||=`, `&&=`) as a
    /// statement. The receiver is evaluated once (held in a temporary unless it is `this` or a
    /// name).
    pub(super) fn private_assign_stmt(
        &mut self,
        a: &AssignmentExpression<'_>,
        p: &PrivateFieldExpression<'_>,
        indent: usize,
        out: &mut Vec<String>,
    ) {
        let pd = pad(indent);
        let name = p.field.name.as_str();
        let Some(private) = self.private(name) else {
            self.refuse(p.span, "assignment target");
            return;
        };
        if p.optional
            || matches!(
                private.kind,
                PrivateKind::Method | PrivateKind::StaticMethod
            )
        {
            self.refuse(p.span, "assignment target");
            return;
        }
        let object = if self.instance_this(&p.object) {
            None
        } else {
            let o = self.expr(&p.object);
            // J105-LM5e: a getter may rebind the name before the write of a logical form reads it again.
            let rebound = is_logical(a.operator) && self.rebound(&p.object, None);
            if a.operator == AssignmentOperator::Assign || (is_name(&o.code) && !rebound) {
                Some(o.code)
            } else {
                self.tmp += 1;
                let t = format!("_js_t{}", self.tmp);
                out.push(format!("{pd}{t} = {}", o.code));
                Some(t)
            }
        };
        let read = match (&object, private.kind) {
            (None, PrivateKind::Accessor) if private.brand.is_some() => format!(
                "_js_private_accessor(getattr, self, {}, {}, {})",
                private.class_py,
                py_str(&private.attr),
                private.brand_arg()
            ),
            (None, _) => format!("self.{}", private.attr),
            (Some(o), PrivateKind::Accessor) => format!(
                "_js_private_accessor(getattr, {o}, {}, {}, {})",
                private.class_py,
                py_str(&private.attr),
                private.brand_arg()
            ),
            (Some(o), _) => format!("_js_private_get({o}, {})", py_str(&private.attr)),
        };
        if is_logical(a.operator) {
            let current = Py::atom(read.as_str());
            let LogicalRight { value: right, by } = self.logical_right(a, &current, false);
            if let Some(by) = by {
                let write = self.private_write(&private, object.as_deref(), &right.code, false);
                let value = self.logical_by(by, &read, &write, a);
                out.push(format!("{pd}{}", value.code));
                return;
            }
            out.push(format!("{pd}if {}:", self.writes_when(a, &current, &read)));
            let write = self.private_write(&private, object.as_deref(), &right.code, true);
            out.push(format!("{}{write}", pad(indent + 1)));
            return;
        }
        let value = match compound_op(a.operator) {
            None => self.expr(&a.right),
            op => self.assigned_value(op, Py::atom(read), a),
        };
        let write = self.private_write(&private, object.as_deref(), &value.code, true);
        out.push(format!("{pd}{write}"));
    }

    /// J105-SY1 (row 3): an assignment to `o.#x` used as a value: the value written. A compound
    /// or logical form needs a receiver read twice without effect (`this` or a name).
    pub(super) fn private_assign_value(
        &mut self,
        a: &AssignmentExpression<'_>,
        p: &PrivateFieldExpression<'_>,
    ) -> Py {
        const REFUSAL: &str = "assignment inside an expression";
        let Some(private) = self.private(p.field.name.as_str()) else {
            return self.refuse(p.span, "assignment target");
        };
        if p.optional
            || matches!(
                private.kind,
                PrivateKind::Method | PrivateKind::StaticMethod
            )
        {
            return self.refuse(p.span, "assignment target");
        }
        let object = if self.instance_this(&p.object) {
            None
        } else {
            Some(self.expr(&p.object).code)
        };
        if a.operator != AssignmentOperator::Assign
            && (object.as_deref().is_some_and(|o| !is_name(o))
                || private.kind == PrivateKind::Accessor)
        {
            return self.refuse(a.span, REFUSAL);
        }
        let read = match &object {
            None => format!("self.{}", private.attr),
            Some(o) => format!("_js_private_get({o}, {})", py_str(&private.attr)),
        };
        let code = if is_logical(a.operator) {
            let current = Py::atom(read.as_str());
            let LogicalRight { value: right, by } = self.logical_right(a, &current, false);
            let write = self.private_write(&private, object.as_deref(), &right.code, false);
            if let Some(by) = by {
                return self.logical_by(by, &read, &write, a);
            }
            self.kept_or(a, &current, &read, &read, &write)
        } else {
            let value = match compound_op(a.operator) {
                None => self.expr(&a.right),
                Some(op) => {
                    let right = self.expr(&a.right);
                    self.compound(op, Py::atom(read), right, a)
                }
            };
            self.private_write(&private, object.as_deref(), &value.code, false)
        };
        Py {
            code,
            prec: ATOM,
            pure: false,
            ..Py::default()
        }
    }

    /// J105-SY1 (row 3): `o.#x++` / `--o.#x` ...: a statement (`stmt`) writes ToNumeric plus or
    /// minus one back; a value answers the old value (postfix) or the new one (prefix), the
    /// receiver evaluated once (`_js_private_update`).
    pub(super) fn private_update(&mut self, u: &UpdateExpression<'_>, stmt: bool) -> Option<Py> {
        let SimpleAssignmentTarget::PrivateFieldExpression(p) = &u.argument else {
            return None;
        };
        let Some(private) = self.private(p.field.name.as_str()) else {
            return Some(self.refuse(p.span, "assignment target"));
        };
        if p.optional || !matches!(private.kind, PrivateKind::Field | PrivateKind::StaticField) {
            return Some(self.refuse(p.span, "assignment target"));
        }
        let plus = u.operator == UpdateOperator::Increment;
        let attr = &private.attr;
        if stmt && self.instance_this(&p.object) && !private.derived {
            let helper = if plus { "_js_inc" } else { "_js_dec" };
            return Some(Py::atom(format!("self.{attr} = {helper}(self.{attr})")));
        }
        let object = if self.instance_this(&p.object) {
            "self".to_string()
        } else {
            self.expr(&p.object).code
        };
        let delta = if plus { "1" } else { "-1" };
        let prefix = if u.prefix { "True" } else { "False" };
        Some(Py {
            code: format!(
                "_js_private_update({object}, {}, {delta}, {prefix})",
                py_str(attr)
            ),
            prec: ATOM,
            is_num: true,
            pure: false,
            ..Py::default()
        })
    }

    /// J105-SY1 (rows 3-4): `#x in o`: whether `o` carries the class's brand for `#x` (a field's
    /// slot, an instance of the class for a method or accessor); Node's TypeError for a
    /// primitive `o`.
    pub(super) fn private_in(&mut self, p: &PrivateInExpression<'_>) -> Py {
        let name = p.left.name.as_str();
        let Some(private) = self.private(name) else {
            return self.refuse(p.span, "expression");
        };
        let object = self.expr(&p.right);
        let class = match private.kind {
            PrivateKind::Method | PrivateKind::Accessor => private.class_py.clone(),
            _ => "None".to_string(),
        };
        Py {
            is_bool: true,
            ..Py::atom(format!(
                "_js_private_in({}, {}, {class}, {})",
                object.code,
                py_str(&private.attr),
                private.brand_arg()
            ))
        }
    }

    /// J105-SY1 (rows 3-4): `o.#m(...)`: a private method called directly (no dispatch: `this`'s
    /// is the method itself; any other receiver's brand is checked); a private field or accessor
    /// holding a function is read, then called (Node's `o[#f] is not a function` otherwise).
    pub(super) fn private_call(
        &mut self,
        c: &CallExpression<'_>,
        p: &PrivateFieldExpression<'_>,
    ) -> Py {
        let generator_ok = std::mem::take(&mut self.generator_call_ok);
        let as_statement = std::mem::take(&mut self.statement_call);
        if c.optional || p.optional {
            return self.refuse(c.span, "optional chaining");
        }
        let name = p.field.name.as_str();
        let Some(private) = self.private(name) else {
            return self.refuse(c.span, "call of a computed callee");
        };
        // J105-SYX (B2): a private generator method's object, as a public one's (J89-4a).
        if private.generator && !generator_ok && !as_statement {
            self.gen_notes.methods.insert(format!("#{name}"));
            self.generator_call_ok = true;
            let inner = self.private_call(c, p);
            return Py::atom(format!(
                "_js_no_generator({}, {})",
                inner.code,
                py_str(name)
            ));
        }
        let attr = private.attr.clone();
        let this = self.instance_this(&p.object);
        let callee = match private.kind {
            PrivateKind::Method if this && private.brand.is_none() => format!("self.{attr}"),
            PrivateKind::Method => {
                let object = if this {
                    "self".to_string()
                } else {
                    self.expr(&p.object).code
                };
                format!(
                    "_js_private_method({object}, {}, {}, {})",
                    private.class_py,
                    py_str(&attr),
                    private.brand_arg()
                )
            }
            PrivateKind::StaticMethod => {
                let object = self.expr(&p.object);
                if object.code == private.class_py {
                    format!("{}.{attr}", private.class_py)
                } else {
                    format!(
                        "_js_private_static_method({}, {}, {})",
                        object.code,
                        private.class_py,
                        py_str(&attr)
                    )
                }
            }
            _ => {
                let text = format!("{}[#{name}]", self.text(strip(&p.object).span()));
                let text = self.iterated_text(c, text);
                let value = self.private_read(p);
                self.spread_call = true;
                let Some(args) = self.args(&c.arguments, None, false) else {
                    return Py::atom("None");
                };
                let mut all = vec![value.code, py_str(&text)];
                all.extend(args);
                return Py::atom(format!("_js_call_value({})", all.join(", ")));
            }
        };
        self.spread_call = true;
        let Some(args) = self.args(&c.arguments, None, false) else {
            return Py::atom("None");
        };
        // J105-PT104: how many it takes is known here, so a spread call pads and cuts for itself.
        let spread = args.iter().position(|a| a.starts_with('*'));
        let Some(((takes, rest), first)) = private.takes.zip(spread) else {
            return Py::atom(format!("{callee}({})", args.join(", ")));
        };
        let items = args[first].strip_prefix("*_js_spread_args(");
        let (given, items, least) = match items.and_then(|a| a.strip_suffix(')')) {
            Some(items) if first + 1 == args.len() && first <= takes => {
                (&args[..first], items.to_string(), takes - first)
            }
            _ => (
                &args[..0],
                format!("[{}], None, True", args.join(", ")),
                takes,
            ),
        };
        let most = if rest {
            String::new()
        } else {
            format!(", {least}")
        };
        let fitted = format!("*_js_spread_fit({items}, {least}{most})");
        let given: Vec<String> = given.iter().chain([&fitted]).cloned().collect();
        Py::atom(format!("{callee}({})", given.join(", ")))
    }

    /// J105-SY1 (row 2): the class (its Python name and static fields) a member read names:
    /// `this` in a static initializer, or a class this module declares with static fields.
    pub(super) fn static_receiver(
        &self,
        object: &Expression<'_>,
        key: &str,
    ) -> Option<(String, bool)> {
        match strip(object) {
            Expression::ThisExpression(_) => {
                let (py, known) = self.static_this.as_ref()?;
                Some((py.clone(), known.contains(key)))
            }
            // J105-SYX (B4, M1): any class the module knows (its static fields known or not):
            // what is no known static field reads through `_js_get`, which answers a static
            // accessor, refuses a static method as a value and answers `undefined` for a name
            // only instances have.
            Expression::Identifier(id) if !self.is_scoped(id.name.as_str()) => {
                let py = self.classes.get(id.name.as_str())?;
                let known = self
                    .class_statics
                    .get(id.name.as_str())
                    .is_some_and(|known| known.contains(key));
                Some((py.clone(), known))
            }
            _ => None,
        }
    }

    pub(super) fn this_member(&mut self, name: &str, span: Span) -> Py {
        let declared = self
            .class_ctx
            .as_ref()
            .map(|class| class.members.contains(name));
        match declared {
            None => self.refuse(span, "this outside a class"),
            // J105-SY2: `this.constructor` of a class instance: the class that built it (what its
            // prototype's `constructor` answers; a class may not declare a field of that name).
            Some(false)
                if name == "constructor"
                    && self
                        .class_ctx
                        .as_ref()
                        .is_some_and(|class| !class.constructor_assigned) =>
            {
                Py::atom("type(self)")
            }
            Some(false)
                if bag_name_ok(name, false)
                    && self.class_ctx.as_ref().is_some_and(|class| class.open_base) =>
            {
                Py::atom(format!("_js_get(self, {})", py_str(name)))
            }
            // J105-OC9: the run time knows whether the constructor's options had a cause.
            Some(false)
                if name == "cause" && self.class_ctx.as_ref().is_some_and(|class| class.error) =>
            {
                Py::atom("_js_object_get(self, \"cause\")")
            }
            Some(false) => {
                let construct = format!("this.{name} for a member the class does not declare");
                self.refuse(span, construct)
            }
            Some(true) => Py::atom(format!("self.{name}")),
        }
    }

    /// The Python class of the compiled class `e` names (not a local's, nor a builtin's alias).
    pub(super) fn compiled_class(&self, e: &Expression<'_>) -> Option<String> {
        let Expression::Identifier(id) = strip(e) else {
            return None;
        };
        let name = id.name.as_str();
        if self.scopes.iter().any(|s| s.contains(name)) || self.builtin_alias(id).is_some() {
            return None;
        }
        self.classes.get(name).cloned()
    }

    /// `throw new X(...)` with X a built-in Error or a class whose bases end at the global `Error`: raised as
    /// itself. Any other class makes no Python exception (J105-GF1); a name `Error` of the program is no proof.
    pub(super) fn is_error_construction(&self, e: &Expression<'_>) -> bool {
        let Expression::NewExpression(n) = strip(e) else {
            return false;
        };
        let Expression::Identifier(id) = strip(&n.callee) else {
            return false;
        };
        if self.compiled_class(&n.callee).is_none() {
            return self
                .instanceof_builtin(id)
                .is_some_and(|name| name.ends_with("Error") && tests_a_class(&name));
        }
        let name = id.name.as_str();
        let Some(key) = self.class_key(name) else {
            return false;
        };
        let last = self.class_chain(&key).pop().unwrap_or(key);
        // No facts of it: an adapter's class.
        let Some(info) = self.ctx.class_infos.get(&last) else {
            return self.error_classes.contains(name);
        };
        let global = match last.rsplit_once('#') {
            Some((module, _)) if module != self.ctx.path => (self.ctx.modules.get(module))
                .is_none_or(|m| {
                    !m.names.contains_key("Error") && !m.fn_decls.contains_key("Error")
                }),
            _ => self.names_global("Error"),
        };
        info.base.as_deref() == Some("Error") && global
    }
}

/// J105-PT105: the Python line `line` with `_js_self` for each name `self` outside a string's text; what an f-string
/// holds between braces is code.
fn late_self(line: &str) -> String {
    let word = |c: char| c.is_alphanumeric() || c == '_';
    let chars: Vec<char> = line.chars().collect();
    // What each open part is: a string (its quote, whether an f-string) or the code in an f-string's braces (None).
    let mut open: Vec<Option<(char, bool)>> = Vec::new();
    let mut braces: Vec<usize> = Vec::new();
    let (mut out, mut at) = (String::new(), 0);
    while at < chars.len() {
        let c = chars[at];
        let before = at.checked_sub(1).map(|i| chars[i]);
        let twice = chars.get(at + 1) == Some(&c);
        match open.last().copied().flatten() {
            Some((_, formatted)) if c == '\\' || formatted && twice && (c == '{' || c == '}') => {
                out.push(c);
                at += 1;
                out.extend(chars.get(at));
            }
            Some((quote, _)) if c == quote => {
                open.pop();
                out.push(c);
            }
            Some((_, true)) if c == '{' => {
                open.push(None);
                braces.push(0);
                out.push(c);
            }
            Some(_) => out.push(c),
            None if chars[at..].starts_with(&['s', 'e', 'l', 'f'])
                && !chars.get(at + 4).copied().is_some_and(word)
                && !before.is_some_and(|b| word(b) || b == '.') =>
            {
                out.push_str("_js_self");
                at += 3;
            }
            None => {
                match (c, braces.last_mut()) {
                    ('"' | '\'', _) => open.push(Some((c, before == Some('f')))),
                    ('{', Some(depth)) => *depth += 1,
                    ('}', Some(0)) => {
                        braces.pop();
                        open.pop();
                    }
                    ('}', Some(depth)) => *depth -= 1,
                    _ => {}
                }
                out.push(c);
            }
        }
        at += 1;
    }
    out
}

/// J105-PT1: tsc makes a constructor parameter with a modifier a field of the class.
fn makes_field(p: &FormalParameter<'_>) -> bool {
    p.accessibility.is_some() || p.readonly || p.r#override
}

/// The body of `m` declares a function `name`, which tsc's `this.name = name` would read.
fn declares_function(m: &MethodDefinition<'_>, name: &str) -> bool {
    let body = m.value.body.iter().flat_map(|b| &b.statements);
    body.into_iter().any(|s| {
        matches!(s, Statement::FunctionDeclaration(f)
            if f.id.as_ref().is_some_and(|id| id.name == name))
    })
}

/// Evaluating `e` runs no code that could look at the instance.
fn quiet(e: &Expression<'_>) -> bool {
    let e = strip(e);
    e.is_literal()
        || matches!(
            e,
            Expression::ArrowFunctionExpression(_) | Expression::FunctionExpression(_)
        )
        || matches!(e, Expression::ArrayExpression(a) if a.elements.is_empty())
        || matches!(e, Expression::ObjectExpression(o) if o.properties.is_empty())
}

/// J105-LM5c: the core row of `x instanceof <name>` tests a runtime class: the runtime makes every instance
/// of the builtin `name` itself.
fn tests_a_class(name: &str) -> bool {
    dictionary::core()
        .rows_of("op:instanceof")
        .any(|row| row.guard.right() == Some(name) && row.tested_class().is_some())
}

/// A relative import specifier resolved against the importing module's path, `.js` read as the
/// `.ts` it is compiled from (`src/memory/pyyaml.ts`). None for a bare specifier.
/// J90-2: the compiled modules of the call `program` imports a value from (a type-only import
/// binds nothing at run time and is no edge of an import cycle).
/// J105-G1CXe: each value that is no class `program` imports from a compiled module of the call, by its name
/// here (`ns.name` for a namespace's): the module that declares it, through any chain of
/// re-exports, and its name there.
pub fn imported_values(
    program: &Program<'_>,
    path: &str,
    modules: &HashMap<String, ModuleExports>,
    packages: &[Package],
) -> HashMap<String, (String, String)> {
    let mut out = HashMap::new();
    for stmt in &program.body {
        let Statement::ImportDeclaration(i) = stmt else {
            continue;
        };
        let (Some(spec), Some(specifiers)) = (i.source.value.as_str(), &i.specifiers) else {
            continue;
        };
        let known = |m: &str| modules.contains_key(m);
        let Some(target) = resolve_module(path, spec, packages, &known) else {
            continue;
        };
        let Some(exports) = modules.get(&target) else {
            continue;
        };
        let mut value = |imported: &str, local: String| {
            if exports.names.get(imported).is_some_and(|(_, class)| !class) {
                let (at, name) = origin_of(modules, &target, imported);
                let declared = modules
                    .get(&at)
                    .map_or(name.as_str(), |m| m.declared(&name));
                let declared = declared.to_string();
                out.insert(local, (at, declared));
            }
        };
        for specifier in specifiers {
            let local = specifier.local().name.as_str();
            match specifier {
                ImportDeclarationSpecifier::ImportSpecifier(s) => {
                    value(s.imported.name().as_str(), local.to_string());
                }
                ImportDeclarationSpecifier::ImportDefaultSpecifier(_) => {
                    value("default", local.to_string());
                }
                ImportDeclarationSpecifier::ImportNamespaceSpecifier(_) => {
                    for name in exports.names.keys() {
                        value(name, format!("{local}.{name}"));
                    }
                }
            }
        }
    }
    out
}

/// J103-U5: each name `program` binds to a class, by key (`<module>#<Class>`): its own top-level
/// classes, and the names it imports (value or type) that a compiled module of the call exports
/// as a class or that a class adapter row declares.
pub fn class_keys(
    program: &Program<'_>,
    path: &str,
    modules: &HashMap<String, ModuleExports>,
    packages: &[Package],
    adapters: &AdapterTable,
) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for stmt in &program.body {
        if let Statement::ImportDeclaration(i) = stmt {
            let (Some(spec), Some(specifiers)) = (i.source.value.as_str(), &i.specifiers) else {
                continue;
            };
            let Some(target) = resolve_module(path, spec, packages, &|m| modules.contains_key(m))
            else {
                continue;
            };
            // J105-DX4 (K2a patch `lower.rs` hunk 2): a facade's class is the class of the module
            // it stands for.
            let target = adapters
                .facade(&target)
                .map_or(target.clone(), str::to_string);
            // A class's key is of the module that declares it, through any chain of re-exports (ADLC B3, #27).
            let mut note = |imported: &str, local: String| {
                let is_class = match modules.get(&target) {
                    Some(m) => m.names.get(imported).is_some_and(|(_, c)| *c),
                    None => adapters.import(&target, imported).is_some_and(|a| {
                        matches!(
                            a.kind,
                            AdapterKind::Class(_) | AdapterKind::ImportedClass(_)
                        )
                    }),
                };
                if is_class {
                    let (at, name) = origin_of(modules, &target, imported);
                    let declared = modules
                        .get(&at)
                        .map_or(name.as_str(), |m| m.declared(&name))
                        .to_string();
                    out.insert(local, format!("{at}#{declared}"));
                }
            };
            for specifier in specifiers {
                match specifier {
                    ImportDeclarationSpecifier::ImportSpecifier(s) => {
                        note(&s.imported.name(), s.local.name.to_string());
                    }
                    // ADLC B3 (#27): a default import is the class the module declares under its name.
                    ImportDeclarationSpecifier::ImportDefaultSpecifier(d) => {
                        note("default", d.local.name.to_string());
                    }
                    // J105-LMF6b: `ns.C`, by the name its import is lowered under (`import_compiled`).
                    ImportDeclarationSpecifier::ImportNamespaceSpecifier(ns) => {
                        for name in modules
                            .get(&target)
                            .into_iter()
                            .flat_map(|m| m.names.keys())
                        {
                            note(name, format!("{}${name}", ns.local.name));
                        }
                    }
                }
            }
            continue;
        }
        let decl = match stmt {
            Statement::ExportDeclaration(e) => Some(&e.declaration),
            _ => stmt.as_declaration(),
        };
        if let Some(Declaration::ClassDeclaration(c)) = decl
            && let Some(id) = &c.id
        {
            out.insert(id.name.to_string(), format!("{path}#{}", id.name));
        }
    }
    out
}

/// J105-G1CXd: per top-level class of a module: how many leading arguments its own constructor's
/// `def` needs (`None`: it has no constructor of its own), and the name it extends.
pub fn constructors(
    program: &Program<'_>,
    path: &str,
) -> BTreeMap<String, (Option<usize>, Option<String>)> {
    let js = js_path(path);
    let mut out = BTreeMap::new();
    for stmt in &program.body {
        let decl = match stmt {
            Statement::ExportDeclaration(e) => Some(&e.declaration),
            _ => stmt.as_declaration(),
        };
        let Some(Declaration::ClassDeclaration(c)) = decl else {
            continue;
        };
        let Some(id) = &c.id else { continue };
        let own = c.body.body.iter().find_map(|element| match element {
            ClassElement::MethodDefinition(m)
                if m.kind == MethodDefinitionKind::Constructor && m.value.body.is_some() =>
            {
                Some(required_params(&m.value.params, js))
            }
            _ => None,
        });
        let base = c
            .heritage
            .as_ref()
            .and_then(|h| match strip(&h.expression) {
                Expression::Identifier(id) => Some(id.name.to_string()),
                _ => None,
            });
        out.insert(id.name.to_string(), (own, base));
    }
    out
}

/// J103-UM4: a builtin (an array's, a string's, a Map's, ...) declares a method `name`, so a call
/// `x.name(...)` on a receiver the compiler cannot type may be the builtin's.
pub fn is_builtin_method(name: &str) -> bool {
    is_js_method_name(name) || is_method_row(name)
}

/// J103-UM4: a method of a top-level class of a module, for the method rows of `[[async_kept]]` /
/// `[[async_boundary]]` (`lib.rs`, `check_async_rows`).
pub struct TopMethod {
    pub span: Span,
    pub is_async: bool,
    /// A plain instance method (not static, not a getter, setter or constructor).
    pub instance: bool,
    /// Declared `private` (or `protected`): TypeScript lets only the class itself call it.
    pub private: bool,
    /// Its class is `export class`, or named in an `export { ... }` list.
    pub class_exported: bool,
    /// J103-UM5: its class is exported only through an `export { ... }` list.
    pub class_listed: bool,
}

/// J103-UM4: the methods of the module's top-level classes, by `Class.method`.
pub fn top_methods(program: &Program<'_>) -> HashMap<String, TopMethod> {
    let mut listed: HashSet<String> = HashSet::new();
    for stmt in &program.body {
        if let Statement::ExportNamedDeclaration(e) = stmt {
            for specifier in &e.specifiers {
                listed.insert(specifier.local.name().to_string());
            }
        }
    }
    let mut out = HashMap::new();
    for stmt in &program.body {
        let (decl, exported) = match stmt {
            Statement::ExportDeclaration(e) => (Some(&e.declaration), true),
            _ => (stmt.as_declaration(), false),
        };
        let Some(Declaration::ClassDeclaration(c)) = decl else {
            continue;
        };
        let Some(id) = &c.id else { continue };
        let class_exported = exported || listed.contains(id.name.as_str());
        for element in &c.body.body {
            let ClassElement::MethodDefinition(m) = element else {
                continue;
            };
            let Some(name) = property_key_name(&m.key) else {
                continue;
            };
            out.insert(
                format!("{}.{name}", id.name),
                TopMethod {
                    span: m.span,
                    is_async: m.value.r#async,
                    instance: !m.r#static && m.kind == MethodDefinitionKind::Method,
                    private: m
                        .accessibility
                        .is_some_and(|a| a != TSAccessibility::Public),
                    class_exported,
                    class_listed: !exported && class_exported,
                },
            );
        }
    }
    out
}

/// J105-SY1 (row 5): the names of the generator methods (`*m() {}`, not static, not private,
/// not computed) of the classes `program` declares at its top level.
pub fn generator_methods(program: &Program<'_>) -> HashSet<String> {
    let mut out = HashSet::new();
    for stmt in &program.body {
        let decl = match stmt {
            Statement::ExportDeclaration(e) => Some(&e.declaration),
            Statement::ExportDefaultDeclaration(e) => {
                if let ExportDefaultDeclarationKind::ClassDeclaration(c) = &e.declaration {
                    collect_generator_methods(c, &mut out);
                }
                None
            }
            _ => stmt.as_declaration(),
        };
        if let Some(Declaration::ClassDeclaration(c)) = decl {
            collect_generator_methods(c, &mut out);
        }
    }
    out
}

fn collect_generator_methods(c: &Class<'_>, out: &mut HashSet<String>) {
    for element in &c.body.body {
        // J105-SYX (B2): a string-literal computed key (`*['walk']()`) names one too.
        if let ClassElement::MethodDefinition(m) = element
            && m.value.generator
            && !m.r#static
            && (!m.computed || matches!(m.key, PropertyKey::StringLiteral(_)))
            && let Some(name) = property_key_name(&m.key)
        {
            out.insert(name);
        }
    }
}

/// J105-SYX (B4): the class attribute a static field `key` of class `class` lives in.
pub(super) fn static_slot_read(class: &str, key: &str) -> String {
    format!(
        "getattr({class}, {}, _JS_UNDEFINED)",
        py_str(&format!("_js_s_{key}"))
    )
}

/// J105-SYX (B4): the statement writing `value` to the static field `key` of class `class`.
pub(super) fn static_slot_write(class: &str, key: &str, value: &str) -> String {
    if is_name(key) {
        format!("{class}._js_s_{key} = {value}")
    } else {
        format!(
            "setattr({class}, {}, {value})",
            py_str(&format!("_js_s_{key}"))
        )
    }
}

/// J105-SY1 (row 2): a static element run once the class exists, in source order.
enum StaticInit<'b, 'a> {
    /// `static x = v` (or `static x;`), with its name.
    Field(&'b PropertyDefinition<'a>, String),
    /// `static { ... }`.
    Block(&'b StaticBlock<'a>),
}

/// J103-UX2 (row d): a `[[python_args]]` constructor body after `super(...)` that only writes
/// `this.k = new.target.name` or `this.k = '<string>'`: each (key, Python value), `new.target.name`
/// being the compiled class's own JS name (`_js_n`, read from `_JS_PY_ARGS_NAMES`; the fast path
/// runs only for a compiled class). `None` for any other body.
fn python_args_fast_writes(body: &[Statement<'_>]) -> Option<Vec<(String, String)>> {
    let mut writes = Vec::new();
    for stmt in body {
        let Statement::ExpressionStatement(e) = stmt else {
            return None;
        };
        let Expression::AssignmentExpression(a) = strip(&e.expression) else {
            return None;
        };
        if a.operator != AssignmentOperator::Assign {
            return None;
        }
        let AssignmentTarget::StaticMemberExpression(target) = &a.left else {
            return None;
        };
        if !matches!(strip(&target.object), Expression::ThisExpression(_)) {
            return None;
        }
        let key = target.property.name.to_string();
        if key == "message" || writes.iter().any(|(k, _)| *k == key) {
            return None;
        }
        let value = match strip(&a.right) {
            Expression::StaticMemberExpression(m)
                if matches!(strip(&m.object), Expression::NewTarget(_))
                    && m.property.name == "name" =>
            {
                "_js_n".to_string()
            }
            Expression::StringLiteral(l) => py_str(l.value.as_str()?),
            _ => return None,
        };
        writes.push((key, value));
    }
    Some(writes)
}

#[cfg(test)]
mod late_self_tests {
    use super::late_self;

    #[test]
    fn renames_the_name_and_no_text() {
        for (line, late) in [
            ("b = self.x", "b = _js_self.x"),
            (
                r#"b = "self" + myself + o.self"#,
                r#"b = "self" + myself + o.self"#,
            ),
            (
                r#"b = f"self {self.x} self""#,
                r#"b = f"self {_js_self.x} self""#,
            ),
            (
                r#"b = f"{{self}} {f({'self': self})} self""#,
                r#"b = f"{{self}} {f({'self': _js_self})} self""#,
            ),
            (r#"b = "a\"self", self"#, r#"b = "a\"self", _js_self"#),
            ("return super(D, self).m()", "return super(D, _js_self).m()"),
        ] {
            assert_eq!(late_self(line), late);
        }
    }
}

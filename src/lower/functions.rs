//! functions: signatures, parameters, bodies, closures, `this` and `arguments` (split out of `src/lower.rs` by J105-LS; no logic changed).

use super::held::held_name;
use super::*;

/// What a non-arrow function hides of the `this` around it (`enter_this_fn`): the class context, whether
/// `super()` is still to run, and a static initializer's `this` and `super`.
type SavedThis = (
    Option<ClassCtx>,
    bool,
    Option<(String, BTreeSet<String>)>,
    Option<String>,
);

impl<'s> Lowerer<'s> {
    // ---------------------------------------------------------------- functions

    /// J87: record a module function's signature; one whose parameters carry a provable annotation
    /// gets a typed body (and, when wrapped, a guarded entry under its own name).
    pub(super) fn add_sig(
        &mut self,
        name: &str,
        exported: bool,
        params: &FormalParameters<'_>,
        returns: Option<&TSTypeAnnotation<'_>>,
    ) {
        let py = self.globals[name].clone();
        let facts: Vec<Option<Fact>> = params
            .items
            .iter()
            .map(|p| {
                if p.optional
                    || p.initializer.is_some()
                    || !matches!(p.pattern, BindingPattern::BindingIdentifier(_))
                {
                    return None;
                }
                p.type_annotation
                    .as_ref()
                    .and_then(|a| self.types.param_fact(&a.type_annotation))
            })
            .collect();
        let js = self.js_source();
        let required = required_params(params, js);
        let sig = Sig {
            typed_py: format!("_{}__typed", py.trim_start_matches('_')),
            py,
            exported,
            params: facts,
            required,
            extra_ok: params.rest.is_some() || js,
            rest: params.rest.is_some(),
            declared_number: returns
                .is_some_and(|t| matches!(t.type_annotation, TSType::TSNumberKeyword(_))),
            arguments: false,
            this: false,
        };
        if sig.typed() && exported {
            self.observed.wrapped.insert(name.to_string());
        }
        self.sigs.insert(name.to_string(), sig);
    }

    /// Reserve typed implementation names only after all source-level module
    /// bindings are claimed. Preserve the ordinary spelling when available;
    /// two distinct functions may share that spelling (f and _f), so give the
    /// later implementation a deterministic private name instead of refusing.
    pub(super) fn allocate_typed_names(&mut self) {
        let mut names: Vec<String> = self
            .sigs
            .keys()
            .filter(|name| self.is_wrapped(name))
            .cloned()
            .collect();
        // Public wrappers keep their usual internal spelling where possible.
        names.sort_by(|a, b| {
            self.sigs[b]
                .exported
                .cmp(&self.sigs[a].exported)
                .then_with(|| a.cmp(b))
        });
        for name in names {
            let sig = self.sigs.get_mut(&name).expect("recorded signature");
            let owner = format!("{name} (its typed body)");
            if self.owners.contains_key(&py_key(&sig.typed_py)) {
                let base = format!("_js_typed_body_{}_impl", sig.py);
                let mut candidate = base.clone();
                let mut suffix = 0;
                while self.owners.contains_key(&py_key(&candidate)) {
                    suffix += 1;
                    candidate = format!("{base}_{suffix}");
                }
                sig.typed_py = candidate;
            }
            self.owners.insert(py_key(&sig.typed_py), owner);
        }
    }

    /// J105-FX1 row 5: `f64_out` where the value leaves a body a Python caller may run: every body
    /// but a typed one (a typed twin, or the one typed body of a function only proven compiled
    /// calls reach), whose callers read its proven float as such, so the fast arithmetic around a
    /// call of it (`s += half(i)` in a loop) stays native.
    ///
    /// J105-FX3 (the wide wrap, owner ruling 2026-12-22): `e`'s value `value` int-when-exact too
    /// when it may be an integral float (`maybe_float_out`: an unproven `_js_add`, `Math.max`), or
    /// it is a read of a binding some assignment binds to such a value or a proven float
    /// (`Assume::maybe_float`) that this read does not prove something else (an int, a string,
    /// ...): `r if type(r) is not float else _js_double_out(r)`. A native float sum (`s += 0.5`,
    /// `_js_add(a, b)` of two floats) may be integral (`1.0`) where Node answers `1`. In a typed
    /// body as well (only FX1's proven-float rule is not), so a typed twin and its guarded entry
    /// stay line for line the same where they were (J90-P2's collapse).
    ///
    /// J105-TF2: FX1's typed exemption holds for a typed body's own `return` only (`typed_ret`,
    /// `own_typed_ret`). An element, a property or `Map` value, a pushed item or a closure's answer
    /// in a typed body reaches whoever reads the container as it stands (the guarded entry hands
    /// the container back unwrapped): `[s - 1]` was `[1.0]` where Node answers `[1]`.
    pub(super) fn f64_out(&self, e: &Expression<'_>, value: Py) -> Py {
        self.f64_out_at(e, value, false)
    }

    /// J105-TF2: `f64_out`, `typed_ret` true at a typed body's own `return` (`own_typed_ret`).
    pub(super) fn f64_out_at(&self, e: &Expression<'_>, value: Py, typed_ret: bool) -> Py {
        let value = if typed_ret { value } else { f64_out(value) };
        if value.is_f64 || value.code.starts_with("_js_double_out(") && balanced_call(&value.code) {
            return value;
        }
        if let Expression::Identifier(id) = strip(e)
            && let Some(name) = held_name(&value.code)
            && !value.top
            && may_float(&value)
            && self
                .var_key(id.name.as_str())
                .is_some_and(|k| self.assume.maybe_float.contains(&k))
        {
            // The conditional it writes holds the name's value by itself.
            let code = name.to_string();
            return name_out(Py { code, ..value });
        }
        // J105-FX4: an assignment's value (`[(t = s)]`), the value its target, a binding that may
        // hold a float, is bound to.
        if let Expression::AssignmentExpression(a) = strip(e)
            && let AssignmentTarget::AssignmentTargetIdentifier(id) = &a.left
            && !value.top
            && may_float(&value)
            && self
                .var_key(id.name.as_str())
                .is_some_and(|k| self.assume.maybe_float.contains(&k))
        {
            return Py {
                is_num: value.is_num,
                is_double: value.is_double,
                is_finite: value.is_finite,
                no_null: value.no_null,
                no_undef: value.no_undef,
                pure: value.pure,
                canon: true,
                ..Py::atom(format!("_js_double_out({})", value.code))
            };
        }
        maybe_float_out(value)
    }

    /// J105-FX2 row 3: `f64_out` of a returned value, and a direct call of a typed twin that
    /// answers a number not proven an int (`return _parse__typed(value)` in a body a Python caller
    /// runs) handed back int-when-exact the way the guarded entry hands it back (row 2): the twin's
    /// native product (`n * _y`) is `31557600000.0` where the number model answers an int.
    ///
    /// J105-TF2: `typed_ret` is `own_typed_ret` at the `return` (false at a `yield`).
    pub(super) fn ret_out(&self, e: &Expression<'_>, value: Py, typed_ret: bool) -> Py {
        if self.typed || value.is_f64 || !self.twin_float_calls.contains(&value.code) {
            return self.f64_out_at(e, value, typed_ret);
        }
        Py {
            canon: true,
            ..Py::new(
                format!(
                    "_js_ret if type(_js_ret := {}) is not float else _js_double_out(_js_ret)",
                    value.code
                ),
                TERNARY,
            )
        }
    }

    /// J105-TF2: a `return` here is the typed body's own (not a closure's or a method's inside it):
    /// its answer goes to the guarded entry (which hands a float back int-when-exact) or to a
    /// typed caller, which reads a proven float as such.
    pub(super) fn own_typed_ret(&self) -> bool {
        self.typed && matches!(self.rets.last(), Some(Some(Key::Ret { typed: true, .. })))
    }

    /// J105-FM2: the module is JavaScript (`.js`, `.mjs`, `.cjs`): no type checker held its calls
    /// to its functions' parameter counts.
    pub(super) fn js_source(&self) -> bool {
        js_path(&self.ctx.path)
    }

    /// J105-FM2 (CM1's arity finding): a JavaScript function's parameters and `*_js_extra`, which
    /// takes the arguments JS passes beyond the declared ones (a rest parameter already does).
    pub(super) fn extra_params(&self, names: &[(String, String)]) -> Vec<(String, String)> {
        let mut names = names.to_vec();
        if self.js_source() && !names.iter().any(|(_, py)| py.starts_with('*')) {
            names.push((String::new(), "*_js_extra".to_string()));
        }
        names
    }

    pub(super) fn is_wrapped(&self, name: &str) -> bool {
        self.sigs
            .get(name)
            .is_some_and(|sig| sig.typed() && (sig.exported || self.assume.wrapped.contains(name)))
    }

    /// A module function: one body, or (J87) a typed body whose parameters hold what their
    /// annotations say, plus, when anything may call it with an unproven argument, a guarded entry
    /// under the function's own name that checks the arguments and runs the typed body or the
    /// untyped one (SUBSET.md, Types).
    pub(super) fn module_function(
        &mut self,
        src: &str,
        source: FnSource<'_, '_>,
        out: &mut Vec<String>,
    ) {
        // J103-UM2: the function whose observations and hints its body gives.
        let async_fn = matches!(source, FnSource::Decl(f) if f.r#async);
        let saved_fn = self.cur_fn.replace((src.to_string(), async_fn));
        self.unconsumed.clear();
        self.module_function_inner(src, source, out);
        self.cur_fn = saved_fn;
    }

    fn module_function_inner(
        &mut self,
        src: &str,
        source: FnSource<'_, '_>,
        out: &mut Vec<String>,
    ) {
        let sig = self.sigs[src].clone();
        // J103-UM1: the mode its row gives it (`ModuleCtx::kept_fns`, `boundary_fns`).
        let async_fn = matches!(source, FnSource::Decl(f) if f.r#async);
        let mode = if async_fn && self.ctx.kept_fns.contains(src) {
            AsyncMode::Kept
        } else if async_fn && self.ctx.boundary_fns.contains(src) {
            AsyncMode::Boundary
        } else {
            AsyncMode::Erased
        };
        self.next_mode = mode;
        let ret = |typed: bool| Key::Ret {
            name: src.to_string(),
            typed,
        };
        self.note_fn_source(&sig.py, &source, true);
        if !sig.typed() {
            self.typed = false;
            let def_at = out.len();
            self.function_body(&sig.py, source, &[], None, ret(false), out);
            // J103-UM5: an exported kept function runs work at once (another module's kept body
            // or a host may await it beside other work, as a kept method), and its public name,
            // when its row keeps one, is a sync `def` crossing into the kept body.
            if mode == AsyncMode::Kept
                && let Some(&wrapper) = self.ctx.kept_public.get(src)
            {
                self.observed.concurrent.insert(src.to_string());
                if wrapper {
                    let public = py_name(src, true, false);
                    out.extend(sync_wrapper(&out[def_at], &sig.py, &public, ""));
                }
            }
            return;
        }
        let wrapped = self.is_wrapped(src);
        let typed_name = if wrapped {
            sig.typed_py.clone()
        } else {
            sig.py.clone()
        };
        self.typed = true;
        let typed_at = out.len();
        self.function_body(&typed_name, source, &sig.params, None, ret(true), out);
        if wrapped {
            self.typed = false;
            let guard = (sig.typed_py.as_str(), sig.params.as_slice());
            let mut untyped = Vec::new();
            self.next_mode = mode;
            self.function_body(&sig.py, source, &[], Some(guard), ret(false), &mut untyped);
            // J90-P2: when the guarded entry's own body is the typed body line for line (the
            // annotations proved nothing the lowering used), one body serves both names: the
            // entry without its guard, and the typed name bound to it.
            let guard_at = untyped
                .iter()
                .position(|l| l.starts_with("    if ") && l.ends_with(':'))
                .filter(|&k| {
                    // J105-FX2 row 2: the guard's call may be wrapped (`_js_double_out`).
                    untyped.get(k + 1).is_some_and(|l| {
                        l.starts_with(&format!("        return {}(", sig.typed_py))
                            || l.starts_with(&format!(
                                "        return _js_double_out({}(",
                                sig.typed_py
                            ))
                            || l.starts_with(&format!(
                                "        return _js_ret if type(_js_ret := {}(",
                                sig.typed_py
                            ))
                    })
                });
            // J90-P3: line for line up to the compiler's own temporaries (`_js_caught3` in one
            // body, `_js_caught9` in the other): each is local to its body, so renaming them
            // consistently changes nothing the body does.
            let same = guard_at.is_some_and(|k| {
                let typed = &out[typed_at..];
                let head = |l: &str, name: &str| {
                    l.strip_prefix(&format!("def {name}(")).map(str::to_string)
                };
                // J105-CFX2: a for-of wrapped in `_js_for_of` (its operand not proven to iterate)
                // compares as the raw line on both sides, so a body the typed one differs from
                // only there is still one body.
                let raw = &self.for_of_raw;
                let a: Vec<&String> = typed[1..k]
                    .iter()
                    .chain(&typed[k..])
                    .map(|l| raw.get(l).unwrap_or(l))
                    .collect();
                let b: Vec<&String> = untyped[1..k]
                    .iter()
                    .chain(&untyped[k + 2..])
                    .map(|l| raw.get(l).unwrap_or(l))
                    .collect();
                typed.len() + 2 == untyped.len()
                    && head(&typed[0], &sig.typed_py).is_some()
                    && head(&typed[0], &sig.typed_py) == head(&untyped[0], &sig.py)
                    && canonical_temps(&a) == canonical_temps(&b)
            });
            if let Some(k) = guard_at.filter(|_| same) {
                out.truncate(typed_at);
                untyped.drain(k..k + 2);
                out.extend(untyped);
                out.push(String::new());
                out.push(String::new());
                out.push(format!("{} = {}", sig.typed_py, sig.py));
            } else {
                out.push(String::new());
                out.push(String::new());
                out.extend(untyped);
            }
        }
        self.typed = false;
    }

    /// ADLC DR (#48, DR20.4a): a module-level function value (a declaration or a function-valued
    /// `const`) the sidecar may give the source text of. Its Python name is its qualname.
    fn note_fn_source(&mut self, py: &str, source: &FnSource<'_, '_>, module_level: bool) {
        let (span, kind, params) = match source {
            FnSource::Decl(f) => (f.span, crate::fnsrc::FnKind::Function, &f.params),
            FnSource::Arrow(a) => (a.span, crate::fnsrc::FnKind::Arrow, &a.params),
        };
        self.fn_sources.push(crate::fnsrc::FnRecord {
            leaf: py.to_string(),
            span,
            kind,
            module_level,
            length: Some(js_length(params)),
        });
    }

    fn function_body(
        &mut self,
        name: &str,
        source: FnSource<'_, '_>,
        facts: &[Option<Fact>],
        guard: Option<(&str, &[Option<Fact>])>,
        ret: Key,
        out: &mut Vec<String>,
    ) {
        let (params, owner, statements) = match source {
            FnSource::Decl(f) => {
                // J89-4a: a module `function*` lowers to a Python generator function.
                // J103-C1: an `async function` lowers to a plain `def` (its `await`s erased).
                // J105-AS2: in package mode an `async function*` is an async generator.
                if f.r#async && f.generator && !(self.ctx.promise_model && !self.in_kept()) {
                    self.refuse(f.span, "async generator function");
                }
                let body = f.body.as_ref().map(|b| b.statements.as_slice());
                (&f.params, f.span.start, body)
            }
            FnSource::Arrow(a) => {
                // J105-AS2: in package mode an async arrow is an async function value (below).
                if a.r#async && !self.ctx.promise_model {
                    self.refuse(a.span, ASYNC_ARROW_REFUSAL);
                }
                let body = match &a.body {
                    ArrowFunctionBody::FunctionBody(b) => Some(b.statements.as_slice()),
                    _ => None,
                };
                (&a.params, a.span.start, body)
            }
        };
        let mut names = self.params(params);
        // J105-FM4 (driver note 3, MOR f14): an arrow is a value a caller the type checker does not
        // see may call with fewer arguments (`pick as unknown as () => string`): every parameter
        // reads `undefined` when its argument is missing, as JS's do (it was Python's TypeError).
        if matches!(source, FnSource::Arrow(_)) {
            default_all(&mut names);
        }
        // J105-FMX (FM4 leftover 1; driver ruling `def-arity-head`): so is a module function
        // declaration read as a value (`const g: any = two; g(1)`): its entry and typed body read
        // `undefined` for a missing argument and drop one it does not declare (`*_js_extra`), as
        // JS's do. A function only ever called directly keeps its parameters as written.
        let value_fn = matches!(source, FnSource::Decl(_))
            && self.cur_fn.as_ref().is_some_and(|(f, _)| {
                (self.assume.fn_values.contains(f)
                    || self
                        .ctx
                        .value_fns
                        .contains(&(self.ctx.path.clone(), f.clone())))
                    && self
                        .sigs
                        .get(f)
                        .is_some_and(|sig| sig.py == name || sig.typed_py == name)
            });
        if value_fn {
            default_all(&mut names);
        }
        let mut locals = self.param_locals(params, &names);
        if let Some(statements) = statements {
            let mut stack = vec![locals.clone()];
            self.collect_block(statements, &mut stack, &mut locals);
        }
        let agen = matches!(source, FnSource::Decl(f) if f.r#async && f.generator)
            && self.ctx.promise_model
            && !self.in_kept();
        let generator = matches!(source, FnSource::Decl(f) if f.generator) && !agen;
        let saved_generator = std::mem::replace(&mut self.in_generator, generator);
        let saved_yields = std::mem::replace(&mut self.yields, 0);
        let saved_try = std::mem::replace(&mut self.try_depth, 0);
        if generator {
            // Its call answers a generator object, of which nothing is proven.
            self.observed.observe(ret.clone(), Fact::default());
        }
        self.push_scope(locals, owner);
        self.rets.push(Some(ret.clone()));
        self.bind_params(params, facts);
        // J103-UM1: a kept function is an `async def`; a boundary stays a `def`.
        let mode = std::mem::take(&mut self.next_mode);
        let saved_async_fn = self.async_fn;
        let saved_concurrent = self.async_concurrent;
        if mode != AsyncMode::Erased {
            self.async_fn = Some((mode, self.rets.len(), self.lambda_caps.len(), 0));
        }
        // J103-UM2: a kept function the fixpoint found running work at once (`Assume::concurrent`).
        self.async_concurrent = mode == AsyncMode::Kept
            && self
                .cur_fn
                .as_ref()
                .is_some_and(|(f, _)| self.assume.concurrent.contains(f));
        let def = if mode == AsyncMode::Kept {
            "async def"
        } else {
            "def"
        };
        // J105-FM2b (FM1 spec 5.5): a declaration that reads `arguments` takes them all.
        let takes_args = matches!(source, FnSource::Decl(f)
            if !f.r#async && !f.generator && own_arguments(&self.code_text(f.span)));
        let saved_arguments = std::mem::replace(&mut self.arguments_fn, takes_args);
        let saved_argval = std::mem::replace(&mut self.arguments_value, false);
        // J105-FM3 (FM1 spec 3): a declaration's own `this`.
        let saved_this = matches!(source, FnSource::Decl(_)).then(|| self.enter_this_fn());
        // J105-AS1: a package-mode async function: its body is a generator (`await` is `yield`),
        // its name a function answering the promise (`pm_async_wrap`).
        // J105-AS2: so is a module-level async arrow.
        let pm = self.ctx.promise_model
            && match source {
                FnSource::Decl(f) => f.r#async && (!f.generator || agen),
                FnSource::Arrow(a) => a.r#async,
            };
        let saved_agen = std::mem::replace(&mut self.pm_agen, agen.then_some(self.rets.len()));
        // J105-FM3 (CMR M2): an async function's `return` adopts a thenable (in package mode
        // the promise's own resolve function does).
        let saved_async_ret = std::mem::replace(
            &mut self.async_ret_depth,
            matches!(source, FnSource::Decl(f) if f.r#async && !pm)
                .then_some((self.rets.len(), mode == AsyncMode::Kept)),
        );
        let saved_pm = std::mem::replace(
            &mut self.pm_async,
            pm.then_some((self.rets.len(), self.lambda_caps.len())),
        );
        let saved_pm_yields = std::mem::replace(&mut self.pm_yields, 0);
        if pm {
            // Its call answers a promise, of which nothing is proven.
            self.observed.observe(ret.clone(), Fact::default());
            self.pm_used = true;
        }
        let head_at = out.len();
        if takes_args {
            out.push(format!("{def} {name}(*_js_args):"));
        } else {
            let mut names = self.extra_params(&names);
            if value_fn && !names.iter().any(|(_, py)| py.starts_with('*')) {
                names.push((String::new(), "*_js_extra".to_string()));
            }
            out.push(format!("{def} {name}({}):", join_params(&names)));
        }
        let def_at = out.len();
        if takes_args {
            out.extend(arguments_unpack(&names, 1));
        }
        let argobj_at = out.len();
        self.global_writes.push(BTreeSet::new());
        if let Some((typed, admitted)) = guard {
            let bare: Vec<&str> = names
                .iter()
                .map(|(_, py)| py.split('=').next().unwrap_or(py))
                .collect();
            let tests: Vec<String> = admitted
                .iter()
                .zip(&bare)
                .filter_map(|(fact, name)| fact.as_ref().map(|f| types::guard_test(f, name)))
                .collect();
            out.push(format!("    if {}:", tests.join(" and ")));
            // J105-FX1 row 5: the typed body answers its proven float as it is; the guarded
            // entry, which a Python caller runs, hands it back int-when-exact (`f64_out`).
            // J105-FX2 row 2: so for any number the typed body may answer as a float: an
            // accumulator (`let s = 0; ... s += a[i] * b[i]; return s`) is an int or a float,
            // proven neither, and its native sum leaked as `6666166675000.0`. A proven number not
            // proven an int, or an answer proven nothing in a function declared `: number` (the
            // accumulator `_js_add` sums), is handed back int-when-exact; an int, and an answer
            // of any other declared type, as it is. Once per call of the entry; the typed body's
            // loops are unchanged.
            let declared_number = match &source {
                FnSource::Decl(f) => f.return_type.as_deref(),
                FnSource::Arrow(a) => a.return_type.as_deref(),
            }
            .is_some_and(|t| matches!(t.type_annotation, TSType::TSNumberKeyword(_)));
            let twin = match &ret {
                Key::Ret { name, .. } => self.lookup(&Key::Ret {
                    name: name.clone(),
                    typed: true,
                }),
                _ => None,
            };
            let twin_f64 = twin.as_ref().is_some_and(|f| f.f64);
            // J105-TF2: an answer proven `canon` on every return (an accumulator of `_js_num`
            // sums, a count) is an int wherever it is integral: no hand-back.
            let twin_maybe_f64 = twin.as_ref().is_some_and(|f| {
                !f.top
                    && !f.int_
                    && !f.is_canon()
                    && (f.num || declared_number && !f.str_ && !f.bool_ && !f.list)
            });
            if twin_f64 {
                out.push(format!(
                    "        return _js_double_out({typed}({}))",
                    bare.join(", ")
                ));
            } else if twin_maybe_f64 {
                // An int (the common answer) costs one `type` test, not a call.
                out.push(format!(
                    "        return _js_ret if type(_js_ret := {typed}({})) is not float else _js_double_out(_js_ret)",
                    bare.join(", ")
                ));
            } else {
                out.push(format!("        return {typed}({})", bare.join(", ")));
            }
        }
        // J105-G1X (G1R B2): a sloppy declaration's mapped arguments.
        let mapped = match source {
            FnSource::Decl(f) if takes_args => {
                self.mapped_params(f.span, &f.params, f.body.as_deref(), &names)
            }
            _ => None,
        };
        let saved_mapped = std::mem::replace(&mut self.arguments_mapped, mapped);
        let mut gen_at = out.len();
        self.rest_param_line(params, 1, out);
        self.param_defaults(params, &names, 1, out);
        self.hoist_params(params, 1, out);
        let prologue = out.len() - gen_at;
        match (source, statements) {
            (_, Some(statements)) => {
                self.block(statements, 1, out);
                if agen {
                    if !ends_in_exit(statements) {
                        out.push("    return _JS_UNDEFINED".to_string());
                    }
                    // An `async function*` body is a generator even with no `yield` or `await`.
                    if self.pm_yields == 0 {
                        out.push("    yield  # an async function* is a generator".to_string());
                    }
                } else if generator {
                    // J89-4a: a body with no `yield` is still a generator, as `function*` is.
                    if self.yields == 0 {
                        if !ends_in_exit(statements) {
                            out.push("    return".to_string());
                        }
                        out.push("    yield  # a function* is a generator".to_string());
                    }
                } else if !ends_in_exit(statements) {
                    // J86: a body that can run off its end returns `undefined`, as JS does
                    // (Python: `None`).
                    out.push("    return _JS_UNDEFINED".to_string());
                }
                if types::completes(statements) {
                    self.observed.observe(ret, Fact::default());
                }
            }
            (FnSource::Arrow(a), None) => {
                let expr = a
                    .body
                    .as_expression()
                    .expect("an arrow body is a block or an expression");
                let mark = self.pre.len();
                let own = self.own_typed_ret();
                self.exit_wrap = true;
                self.exit_typed = own;
                let value = self.expr(expr);
                let value = self.ret_out(expr, value, own);
                out.extend(self.take_pre(mark, 1));
                out.push(format!("    return {}", value.code));
                self.observed.observe(ret, value.fact());
            }
            (FnSource::Decl(_), None) => {}
        }
        let writes = self.global_writes.pop().unwrap_or_default();
        self.let_writes.extend(writes.iter().cloned());
        if !writes.is_empty() {
            let names: Vec<String> = writes.iter().map(|n| self.globals[n].clone()).collect();
            out.insert(def_at, format!("    global {}", names.join(", ")));
            gen_at += 1;
        }
        // J103-UM1: a row is held to what the body does: a kept function awaits a kept function
        // (UM2: or runs work at once), a boundary crosses into one.
        if mode != AsyncMode::Erased
            && let (Some((_, _, _, 0)), FnSource::Decl(f)) = (self.async_fn, source)
        {
            match mode {
                AsyncMode::Kept => {
                    self.refuse(
                        f.span,
                        "async_kept row for a function that needs no event loop",
                    );
                }
                AsyncMode::Boundary => {
                    self.refuse(
                        f.span,
                        "async_boundary row for a function that awaits no kept function",
                    );
                }
                AsyncMode::Erased => {}
            }
        }
        // J103-UM2: a promise held in a const and never observed.
        if mode == AsyncMode::Kept {
            self.unobserved_at_end();
        }
        self.async_fn = saved_async_fn;
        self.async_concurrent = saved_concurrent;
        self.rets.pop();
        self.pop_scope();
        self.in_generator = saved_generator;
        self.yields = saved_yields;
        self.try_depth = saved_try;
        self.arguments_fn = saved_arguments;
        self.arguments_mapped = saved_mapped;
        if std::mem::replace(&mut self.arguments_value, saved_argval) && takes_args {
            out.insert(
                argobj_at,
                "    _js_argobj = _js_ob_arguments(_js_args)".to_string(),
            );
        }
        self.async_ret_depth = saved_async_ret;
        // J105-FM3 (FM1 spec 2.1): a declaration that reads its own `this` takes it keyword-only
        // (it has one body, untyped: `Sig::this`).
        let mut reads_this = false;
        self.new_target_read = false;
        if saved_this.is_some_and(|saved| self.leave_this_fn(saved)) {
            // `Sig::this` gave it one untyped body; a typed one would not hand `this` on.
            if self.typed || guard.is_some() {
                let span = match source {
                    FnSource::Decl(f) => f.span,
                    FnSource::Arrow(a) => a.span,
                };
                self.refuse(span, "this outside a class");
            }
            out[head_at] = with_this_param(&out[head_at]);
            out.push(format!("_js_this_fn({name})"));
            reads_this = true;
        }
        // J105-PMX (PMR B1): one that reads `new.target` takes it keyword-only.
        let reads_nt = std::mem::take(&mut self.new_target_read);
        if reads_nt {
            out[head_at] = with_keyword_param(&out[head_at], "_js_new_target=_JS_UNDEFINED");
            out.push(format!("_js_ob_new_target_fn({name})"));
        }
        // J105-EV3: a `function*` declaration read as a value answers its generator object, as an expression's does:
        // code that holds it may leave a loop early and iterate it again.
        // GY1: so is every one of a unit whose loops close their generators (`closing_walk`).
        if generator {
            let span = params.span;
            self.gen_check_lambdas(&out[head_at..], span);
        }
        if generator && (value_fn || self.ctx.gen_closes) {
            let marks = out.split_off(out.len() - usize::from(reads_this) - usize::from(reads_nt));
            if !gen_wrap(out, head_at, gen_at, prologue, name) {
                gen_wrap(out, head_at, gen_at, 0, name);
            }
            out.extend(marks);
        }
        // J105-PM1 (object model 6.1): a declaration `new` may construct: one that reads its own
        // `this`, or one the module uses as a constructor.
        if let FnSource::Decl(f) = source
            && !f.r#async
            && !f.generator
            && (reads_this
                || reads_nt
                || f.id.as_ref().is_some_and(|id| {
                    named_ctor(
                        &self.code_text(Span::new(0, self.src.len() as u32)),
                        id.name.as_str(),
                    )
                }))
        {
            out.push(format!("_js_ob_ctor_fn({name})"));
        }
        if pm {
            let at = if out.last().is_some_and(|l| l.starts_with("_js_this_fn(")) {
                out.len() - 1
            } else {
                out.len()
            };
            let yields = self.pm_yields > 0;
            let span = match source {
                FnSource::Decl(f) => f.span,
                FnSource::Arrow(a) => a.span,
            };
            self.pm_check_lambdas(&out[head_at..at], span);
            let wrapper = if agen {
                pm_agen_wrap(&mut out[head_at], name, None)
            } else {
                pm_async_wrap(&mut out[head_at], name, yields, None)
            };
            out.splice(at..at, wrapper);
        }
        self.pm_async = saved_pm;
        self.pm_yields = saved_pm_yields;
        self.pm_agen = saved_agen;
    }

    /// J87: bind each parameter to what the body may assume of it: its annotation's fact in the
    /// typed body, nothing anywhere else.
    pub(super) fn bind_params(&mut self, params: &FormalParameters<'_>, facts: &[Option<Fact>]) {
        // J105-RF1: a parameter is bound to whatever a caller passes (`reflect.rs`, rule P.3).
        for p in &params.items {
            let mut ids = Vec::new();
            binding_ids(&p.pattern, &mut ids);
            for (_, name) in ids {
                self.reflect_binds.other(&name);
            }
        }
        if let Some(rest) = &params.rest {
            let mut ids = Vec::new();
            binding_ids(&rest.rest.argument, &mut ids);
            for (_, name) in ids {
                self.reflect_binds.other(&name);
            }
        }
        let host = self.ctx.promise_model && self.rets.len() == 1;
        for (i, p) in params.items.iter().enumerate() {
            if let BindingPattern::BindingIdentifier(id) = &p.pattern {
                let fact = facts.get(i).cloned().flatten().unwrap_or_default();
                self.bind_decl(id.name.as_str(), fact);
                self.declare_annotation(id, p.type_annotation.as_deref());
                if host
                    && may_answer_promise(p.type_annotation.as_deref())
                    && let Some(key) = self.var_key(id.name.as_str())
                {
                    self.host_params.insert(key);
                }
            }
        }
        // ADLC B3 (#27), R2.14: a rest parameter is always a list (`rest_param_line`).
        if let Some(rest) = &params.rest
            && let BindingPattern::BindingIdentifier(id) = &rest.rest.argument
        {
            let fact = Fact {
                list: true,
                ..Fact::default()
            };
            self.bind_decl(id.name.as_str(), fact);
            self.declare_annotation(id, rest.type_annotation.as_deref());
        }
    }

    /// J87: the hoisted UTF-16 views of the parameters, at the top of a body.
    pub(super) fn hoist_params(
        &mut self,
        params: &FormalParameters<'_>,
        indent: usize,
        out: &mut Vec<String>,
    ) {
        for p in &params.items {
            if let BindingPattern::BindingIdentifier(id) = &p.pattern {
                self.hoist_line(id, indent, out);
            }
        }
    }

    /// J87: a `return` of `fact` from the innermost body that records its returns.
    pub(super) fn observe_return(&mut self, fact: Fact) {
        // J103-U3: a `return` of the nested `def` itself (not of a function nested in it).
        let depth = self.rets.len();
        if let Some((at, slot)) = self.ret_facts.last_mut()
            && *at == depth
        {
            *slot = Some(match slot.take() {
                Some(seen) => seen.meet(&fact),
                None => fact.clone(),
            });
        }
        if let Some(Some(key)) = self.rets.last().cloned() {
            self.observed.observe(key, fact);
        }
    }

    /// `if p is _JS_UNDEFINED: p = <default>` for each defaulted parameter, in order: JS applies a
    /// default when the argument is missing or `undefined`, evaluated at call time (J86).
    pub(super) fn param_defaults(
        &mut self,
        params: &FormalParameters<'_>,
        names: &[(String, String)],
        indent: usize,
        out: &mut Vec<String>,
    ) {
        // J105-LM7c: the parameters' UTF-16 views are written after the defaults (`hoist_params`:
        // a default may replace the value), so no default, nor a function one makes, reads one.
        let outer = self.viewless.len();
        for p in &params.items {
            if let BindingPattern::BindingIdentifier(id) = &p.pattern
                && let Some(binding) = self.binding_at(id.name.as_str(), id.span.start)
            {
                self.viewless.push(binding);
            }
        }
        let early = self.enter_early_params(params);
        self.param_default_lines(params, names, indent, out);
        if early {
            self.leave_early_params(indent, out);
        }
        self.viewless.truncate(outer);
    }

    fn param_default_lines(
        &mut self,
        params: &FormalParameters<'_>,
        names: &[(String, String)],
        indent: usize,
        out: &mut Vec<String>,
    ) {
        for (i, p) in params.items.iter().enumerate() {
            match &p.pattern {
                BindingPattern::BindingIdentifier(id) => {
                    let Some(init) = &p.initializer else {
                        self.bind_early_param(id.name.as_str(), indent, out);
                        continue;
                    };
                    // ADLC B3 (#27), R2.13: beside a pattern parameter, a default is held to the
                    // same scope rules (`param_default_hazard`).
                    if params.items.iter().any(|q| {
                        matches!(
                            q.pattern,
                            BindingPattern::ObjectPattern(_) | BindingPattern::ArrayPattern(_)
                        )
                    }) && let Some(span) = self.param_default_hazard(params, i)
                    {
                        self.refuse(
                            span,
                            "parameter default that reads a later binding or a body local",
                        );
                        continue;
                    }
                    // J105-LMX3: one that holds the mark holds it until its own default has run.
                    let held = self.held_param(id.name.as_str());
                    let name = held.unwrap_or_else(|| self.local_py(id.name.as_str()));
                    let (value, defs) = self.default_value(init, indent + 1);
                    let (before, under) = self.mark_early_params(id.name.as_str(), indent);
                    out.extend(before);
                    out.push(format!("{}if {name} is _JS_UNDEFINED:", pad(indent)));
                    out.extend(under);
                    out.extend(defs);
                    out.push(format!("{}{name} = {}", pad(indent + 1), value.code));
                    self.bind_early_param(id.name.as_str(), indent, out);
                }
                pattern => {
                    // ADLC B3 (#27), R2.13: params bind left to right, each default evaluated at
                    // call time, only for `undefined`; then the pattern unpacks the temporary.
                    let Some((_, spelled)) = names.get(i) else {
                        continue;
                    };
                    let temp = spelled.split('=').next().unwrap_or(spelled).to_string();
                    let first = out.len();
                    if let Some(span) = self.param_default_hazard(params, i) {
                        self.refuse(
                            span,
                            "parameter default that reads a later binding or a body local",
                        );
                        continue;
                    }
                    if let Some(init) = &p.initializer {
                        let (value, defs) = self.default_value(init, indent + 1);
                        out.push(format!("{}if {temp} is _JS_UNDEFINED:", pad(indent)));
                        out.extend(defs);
                        out.push(format!("{}{temp} = {}", pad(indent + 1), value.code));
                    }
                    // V8 words a nullish array parameter differently after an object pattern one:
                    // not modelled, so a run-time refusal there.
                    let flag = match pattern {
                        BindingPattern::ObjectPattern(_) => p.initializer.is_some(),
                        _ => params.items[..i]
                            .iter()
                            .any(|q| matches!(q.pattern, BindingPattern::ObjectPattern(_))),
                    };
                    self.param_pattern(pattern, PatternSource::Param(&temp, flag), indent, out);
                    let (before, _) = self.mark_early_params("", indent);
                    out.splice(first..first, before);
                }
            }
        }
        // J105-GY5: a rest that is a pattern takes the array of the extra arguments apart.
        if let Some(rest) = &params.rest
            && !matches!(rest.rest.argument, BindingPattern::BindingIdentifier(_))
            && let Some((_, spelled)) = names.get(params.items.len())
        {
            let temp = spelled.trim_start_matches('*');
            out.push(format!("{}{temp} = list({temp})", pad(indent)));
            let source = PatternSource::Nested(temp, Nest::Kind);
            self.param_pattern(&rest.rest.argument, source, indent, out);
        }
    }

    /// The lines that take a pattern's source apart (a parameter's temporary).
    pub(super) fn param_pattern(
        &mut self,
        pattern: &BindingPattern<'_>,
        source: PatternSource<'_, '_>,
        indent: usize,
        out: &mut Vec<String>,
    ) {
        // J105-MA2 (#51): an arrow a property default holds is a `def` before the pattern's lines
        // (no statement drains `pre` here).
        let saved_pre = std::mem::take(&mut self.pre);
        let saved_indent = std::mem::replace(&mut self.cur_indent, indent);
        let start = out.len();
        let saved_ids = std::mem::take(&mut self.pattern_ids);
        binding_ids(pattern, &mut self.pattern_ids);
        match pattern {
            BindingPattern::ObjectPattern(o) => {
                self.object_pattern_decl(o, source, o.span, indent, out)
            }
            BindingPattern::ArrayPattern(a) => {
                self.array_pattern_decl(a, source, a.span, indent, out)
            }
            _ => {}
        }
        self.pattern_ids = saved_ids;
        self.cur_indent = saved_indent;
        let pre = std::mem::replace(&mut self.pre, saved_pre);
        out.splice(start..start, pre);
    }

    /// J105-MA2 (#51): a parameter default lowered at `indent` (inside its `if p is
    /// _JS_UNDEFINED:`), with the `def`s it hoists (an arrow default is a nested `def` there, so it
    /// is made only when the argument is missing and closes over the parameters before it). No
    /// statement drains `pre` for a parameter, so the lines are returned to be emitted.
    fn default_value(&mut self, init: &Expression<'_>, indent: usize) -> (Py, Vec<String>) {
        let saved_pre = std::mem::take(&mut self.pre);
        let saved_indent = std::mem::replace(&mut self.cur_indent, indent);
        let value = self.expr(init);
        self.cur_indent = saved_indent;
        let defs = std::mem::replace(&mut self.pre, saved_pre);
        (value, defs)
    }

    /// ADLC B3 (#27), R2.13: the span of a default of pattern parameter `at` that JS reads in
    /// parameter scope but Python would read as another local: a binding a later parameter (or a
    /// later property of the same pattern) makes (a ReferenceError in JS), or a body local (the
    /// outer name in JS). A name `EarlyParams` watches is none.
    fn param_default_hazard(&self, params: &FormalParameters<'_>, at: usize) -> Option<Span> {
        let mut bound: Vec<Vec<String>> = Vec::new();
        for p in &params.items {
            let mut names = Vec::new();
            binding_names(&p.pattern, &mut names);
            bound.push(names);
        }
        if let Some(rest) = &params.rest
            && !matches!(rest.rest.argument, BindingPattern::BindingIdentifier(_))
        {
            let mut names = Vec::new();
            binding_names(&rest.rest.argument, &mut names);
            bound.push(names);
        }
        let mut param_names: HashSet<&str> = HashSet::new();
        for names in &bound {
            param_names.extend(names.iter().map(String::as_str));
        }
        let body_only: Vec<&String> = self
            .scopes
            .last()
            .into_iter()
            .flatten()
            .filter(|n| !param_names.contains(n.as_str()))
            .collect();
        let p = &params.items[at];
        let check = |default: &Expression<'_>, later: Vec<&String>| -> Option<Span> {
            let text = self.text(default.span());
            let reads = |n: &String| reads_ident(text, n);
            // J105-LMX3: a later parameter with a name of its own holds the mark until it is bound (`EarlyParams`).
            let mut later = later.into_iter().filter(|n| !self.early_param(n, params));
            (later.any(reads) || body_only.iter().copied().any(reads)).then(|| default.span())
        };
        let after: Vec<&String> = bound[at + 1..].iter().flatten().collect();
        if let Some(init) = &p.initializer {
            let own: Vec<&String> = bound[at].iter().chain(after.iter().copied()).collect();
            // J105-LMX3: one that holds the mark throws Node's ReferenceError at run time.
            let mut unmarked = own.iter().filter(|n| !self.early_param(n, params));
            if unmarked.any(|n| self.reads_early(params, at, init, n))
                || check(init, Vec::new()).is_some()
            {
                return Some(init.span());
            }
        }
        if let BindingPattern::ObjectPattern(o) = &p.pattern {
            for (k, property) in o.properties.iter().enumerate() {
                let BindingPattern::AssignmentPattern(d) = &property.value else {
                    continue;
                };
                let mut later: Vec<String> = Vec::new();
                for rest in &o.properties[k..] {
                    binding_names(&rest.value, &mut later);
                }
                if let Some(rest) = &o.rest {
                    binding_names(&rest.argument, &mut later);
                }
                let later: Vec<&String> = later.iter().chain(after.iter().copied()).collect();
                if let Some(span) = check(&d.right, later) {
                    return Some(span);
                }
            }
        }
        None
    }

    /// J105-G1F: the source of everything a parameter list evaluates: its defaults, those inside its
    /// patterns, and their computed keys.
    fn default_texts(&self, params: &FormalParameters<'_>) -> String {
        let mut spans = Vec::new();
        for p in &params.items {
            spans.extend(p.initializer.as_ref().map(|init| init.span()));
            pattern_reads(&p.pattern, &mut spans);
        }
        if let Some(rest) = &params.rest {
            pattern_reads(&rest.rest.argument, &mut spans);
        }
        let texts: Vec<&str> = spans.into_iter().map(|span| self.text(span)).collect();
        texts.join(";\n")
    }

    /// J105-G1F: a parameter default of the function being collected reads `name`.
    pub(super) fn default_reads(&self, name: &str) -> bool {
        !self.collect_defaults.is_empty() && reads_ident(&self.collect_defaults, name)
    }

    /// ADLC B3 (#27), R2.13: the locals of a parameter list: the named parameters and every name a
    /// pattern parameter binds.
    pub(super) fn param_locals(
        &mut self,
        params: &FormalParameters<'_>,
        names: &[(String, String)],
    ) -> HashSet<String> {
        let mut locals: HashSet<String> = names
            .iter()
            .filter(|(src, _)| !src.is_empty())
            .map(|(src, _)| src.clone())
            .collect();
        for p in &params.items {
            if matches!(
                p.pattern,
                BindingPattern::ObjectPattern(_) | BindingPattern::ArrayPattern(_)
            ) {
                let mut stack = vec![locals.clone()];
                self.declare_pattern(&p.pattern, false, &mut stack, &mut locals);
            }
        }
        if let Some(rest) = &params.rest
            && !matches!(rest.rest.argument, BindingPattern::BindingIdentifier(_))
        {
            let mut stack = vec![locals.clone()];
            self.declare_pattern(&rest.rest.argument, false, &mut stack, &mut locals);
        }
        self.collect_defaults = self.default_texts(params);
        locals
    }

    /// Parameter list: `(source name, python spelling)`. An optional parameter defaults to
    /// `undefined`, which is what JS passes for a missing argument.
    pub(super) fn params(&mut self, params: &FormalParameters<'_>) -> Vec<(String, String)> {
        let mut names = Vec::new();
        // J105-FM2 (FM1 spec 5.2, probe p03): a parameter after the first default has one too
        // (`function b(x, y = 1, z)` was Python that does not parse); and (CM1's arity finding)
        // one JS may be called without (`param_defaulted`) reads `undefined` when it is missing.
        let js = self.js_source();
        let mut after_default = false;
        for p in &params.items {
            let defaulted = param_defaulted(p, js, after_default);
            after_default |= p.initializer.is_some();
            let BindingPattern::BindingIdentifier(id) = &p.pattern else {
                // ADLC B3 (#27), R2.13: an object or array pattern is a positional temporary the
                // body's first lines unpack (`param_defaults`), a default (`= {}`) applied to it
                // first. Any other form stays refused.
                if !matches!(
                    p.pattern,
                    BindingPattern::ObjectPattern(_) | BindingPattern::ArrayPattern(_)
                ) {
                    self.refuse(p.span, "destructuring parameter");
                }
                let temp = format!("_js_arg{}", self.tmp);
                self.tmp += 1;
                let spelled = if defaulted {
                    format!("{temp}=_JS_UNDEFINED")
                } else {
                    temp
                };
                names.push((String::new(), spelled));
                continue;
            };
            let py = self.claim_local(id.name.as_str(), id.span);
            let spelled = if defaulted {
                format!("{py}=_JS_UNDEFINED")
            } else {
                py
            };
            names.push((id.name.to_string(), spelled));
        }
        // ADLC B3 (#27), R2.14: `...name` is Python's `*_js_rest`; the body's first line makes it a
        // list (`rest_param_line`). J105-GY5: a pattern (`...[a, b]`) takes a temporary apart, after the
        // parameters before it (`param_default_lines`).
        if let Some(rest) = &params.rest {
            match &rest.rest.argument {
                BindingPattern::BindingIdentifier(id) => {
                    self.claim_local(id.name.as_str(), id.span);
                    names.push((id.name.to_string(), "*_js_rest".to_string()));
                }
                _ => {
                    names.push((String::new(), format!("*_js_arg{}", self.tmp)));
                    self.tmp += 1;
                }
            }
        }
        names
    }

    /// ADLC B3 (#27), R2.14: `name = list(_js_rest)`, the first line of a body whose last parameter is
    /// `...name`: Python hands the extra arguments over as a tuple, JS as a fresh mutable array.
    /// J105-MYC1: under another name, as mypyc holds a rest parameter to its tuple type.
    pub(super) fn rest_param_line(
        &self,
        params: &FormalParameters<'_>,
        indent: usize,
        out: &mut Vec<String>,
    ) {
        if let Some(rest) = &params.rest
            && let BindingPattern::BindingIdentifier(id) = &rest.rest.argument
        {
            let py = self.local_py(id.name.as_str());
            out.push(format!("{}{py} = list(_js_rest)", pad(indent)));
        }
    }

    /// J105-FM2b (FM1 spec 5.5): `e` is the identifier `arguments`, not a binding of the source.
    pub(super) fn is_arguments(&self, e: &Expression<'_>) -> bool {
        matches!(strip(e), Expression::Identifier(id) if id.name == "arguments")
            && !self.is_scoped("arguments")
            && !self.globals.contains_key("arguments")
    }

    /// J105-FM2b (FM1 spec 5.5): `Array.from(arguments)` and
    /// `Array.prototype.slice.call(arguments, ...)`, a new array of them.
    pub(super) fn arguments_call(&mut self, c: &CallExpression<'_>) -> Option<Py> {
        let first = c.arguments.first()?.as_expression()?;
        if !self.is_arguments(first) || !self.names_global("Array") {
            return None;
        }
        let Expression::StaticMemberExpression(m) = strip(&c.callee) else {
            return None;
        };
        let array = |e: &Expression<'_>| matches!(strip(e), Expression::Identifier(id) if id.name == "Array");
        let from = m.property.name == "from"
            && array(&m.object)
            && c.arguments.len() == 1
            && rows::core_only("Array.from");
        let slice = m.property.name == "call"
            && c.arguments.len() <= 3
            && matches!(strip(&m.object), Expression::StaticMemberExpression(s)
                if s.property.name == "slice"
                    && matches!(strip(&s.object), Expression::StaticMemberExpression(p)
                        if p.property.name == "prototype" && array(&p.object)));
        if !(from || slice) || c.arguments.iter().any(|a| a.as_expression().is_none()) {
            return None;
        }
        if !self.arguments_fn {
            return Some(self.refuse(first.span(), "arguments read as a value"));
        }
        let all = format!("list({})", self.args_now());
        let mut codes = vec![all.clone()];
        for a in &c.arguments[1..] {
            let e = a.as_expression().expect("checked above");
            codes.push(self.expr(e).code);
        }
        let code = if from {
            all
        } else {
            format!("_js_m_slice({})", codes.join(", "))
        };
        Some(Py {
            is_list: true,
            ..Py::atom(code)
        })
    }

    /// J105-FM3 (FM1 spec 3.2): `f.call(...)`, `f.apply(...)`, `f.bind(...)`: the runtime's
    /// `_js_fn_call` / `_js_fn_apply` / `_js_fn_bind`, given V8's text of the callee (a value that
    /// is no function reads its own `call`, as a member call does).
    pub(super) fn function_method(
        &mut self,
        c: &CallExpression<'_>,
        m: &StaticMemberExpression<'_>,
        method: &str,
    ) -> Py {
        // J105-FM3 (FM1 spec 7.3): `Object.prototype.toString.call(v)` (date-fns' `isDate`).
        if method == "call"
            && c.arguments.len() == 1
            && !matches!(c.arguments[0], Argument::SpreadElement(_))
            && matches!(strip(&m.object), Expression::StaticMemberExpression(t)
                if t.property.name == "toString" && self.is_object_prototype(&t.object))
        {
            let value = self.expr(c.arguments[0].as_expression().expect("not a spread"));
            return returned(Ret::Str, format!("_js_object_tag({})", value.code));
        }
        // J105-G1B (row 1): `[].slice.call(arguments)`, a new list of the function's arguments.
        if let Some(py) = self.array_slice_of_arguments(c, m) {
            return py;
        }
        // A function literal is a function: the text is never printed. J105-G1B (row 1): so is a
        // method of `Array.prototype` read through it, an alias of it or `[]` (`builtin_values.rs`).
        let literal = matches!(
            strip(&m.object),
            Expression::ArrowFunctionExpression(_) | Expression::FunctionExpression(_)
        ) || matches!(strip(&m.object), Expression::StaticMemberExpression(inner)
            if self.array_proto_method_read(inner));
        let text = callee_text(&c.callee).or_else(|| callee_text_opt(&c.callee));
        let Some(text) = text.or_else(|| literal.then(String::new)) else {
            return self.refuse(
                c.span,
                "a call whose callee V8 words differently in `is not a function`",
            );
        };
        // J105-FMX (gate: minimist `argv._.push.apply(argv._, xs)`): `o.k.call(...)` /
        // `o.k.apply(...)` whose callee is the general read `_js_get(o, "k")` reads it with
        // `_js_member_fn` instead (the same arguments), which answers a builtin method of a
        // builtin value (`_JsProtoMethod`) where the read alone stops.
        let mut receiver = self.expr(&m.object);
        if matches!(method, "call" | "apply")
            && let Expression::StaticMemberExpression(inner) = strip(&m.object)
            && !inner.optional
            && receiver.code.starts_with("_js_get(")
            && receiver
                .code
                .ends_with(&format!(", {})", py_str(inner.property.name.as_str())))
        {
            receiver = Py::atom(format!(
                "_js_member_fn({}",
                &receiver.code["_js_get(".len()..]
            ));
        }
        // J105-FM3 (FM1 spec 5.5): `f.apply(t, arguments)`, a function's own arguments: a new
        // list of them, as `Array.from(arguments)` is.
        if method == "apply"
            && c.arguments.len() == 2
            && c.arguments[1]
                .as_expression()
                .is_some_and(|e| self.is_arguments(e))
            && self.arguments_fn
            && let Some(this) = c.arguments[0].as_expression()
        {
            let this = self.expr(this);
            return Py::atom(format!(
                "_js_fn_apply({}, {}, {}, list({}))",
                receiver.code,
                py_str(&text),
                this.code,
                self.args_now()
            ));
        }
        self.spread_call = true;
        let Some(args) = self.args(&c.arguments, None, false) else {
            return Py::atom("None");
        };
        let codes = args.iter().map(String::as_str);
        let receiver = match literal {
            true => receiver,
            false => self.receiver_first((&m.object, method), receiver, codes),
        };
        // J105-LM7c: an object that declares its own `call`, `apply` or `bind`.
        if !literal
            && let Some(called) = self.object_method_call(
                (&c.callee, &c.arguments),
                method,
                &receiver,
                (None, false),
                (&args, None),
                |object, args| {
                    let mut all = vec![object.to_string(), py_str(&text)];
                    all.extend_from_slice(args);
                    format!("_js_fn_{method}({})", all.join(", "))
                },
            )
        {
            return Py::atom(called);
        }
        let mut all = vec![receiver.code, py_str(&text)];
        all.extend(args);
        Py::atom(format!("_js_fn_{method}({})", all.join(", ")))
    }

    /// J105-FM3 (FM1 spec 3.6, 6.3): `k.m` read as a value, `k` proven an instance of compiled
    /// classes each of which has `m` as a sync method that is not kept: the method value
    /// (`_js_method_of`), with the property of `this` every candidate's body reads first (its
    /// Python literal; `""` when no candidate names `this`; else `None`) and their `length`
    /// (`None` when they differ). `None` where the read stays refused.
    pub(super) fn method_value_of(&self, object: &Expression<'_>, name: &str) -> Option<String> {
        if self.class_this(object) {
            return None;
        }
        let keys = self.decl_of(object).classes?;
        self.method_value_in(&keys, name)
    }

    /// J105-OC6: whether the class being lowered has `name`, its own or a compiled base's, as a sync
    /// method that is not kept (`this.name` is then a method value).
    pub(super) fn own_sync_method(&self, name: &str) -> bool {
        self.cur_class.as_ref().is_some_and(|key| {
            self.method_value_in(&BTreeSet::from([key.clone()]), name)
                .is_some()
        })
    }

    fn method_value_in(&self, keys: &BTreeSet<String>, name: &str) -> Option<String> {
        if keys.is_empty() {
            return None;
        }
        let mut firsts = BTreeSet::new();
        let mut lengths = BTreeSet::new();
        for key in keys {
            let mut at = Some(key.clone());
            let mut depth = 0;
            let mut found = false;
            while let Some(k) = at.take()
                && depth < 64
            {
                depth += 1;
                let info = self.ctx.class_infos.get(&k)?;
                if info.sync_methods.contains(name) {
                    if self
                        .ctx
                        .kept_methods
                        .contains(&(k.clone(), name.to_string()))
                    {
                        return None;
                    }
                    firsts.insert(if info.this_free.contains(name) {
                        Some(String::new())
                    } else {
                        info.this_first.get(name).cloned()
                    });
                    lengths.insert(info.lengths.get(name).copied());
                    found = true;
                    break;
                }
                if info.declared.contains(name) || info.async_methods.contains(name) {
                    return None;
                }
                if let Some(base) = info.base.as_deref().filter(|b| !b.is_empty())
                    && let Some((module, _)) = k.rsplit_once('#')
                {
                    at = Some(format!("{module}#{base}"));
                }
            }
            if !found {
                return None;
            }
        }
        let first = match firsts.into_iter().collect::<Vec<_>>().as_slice() {
            [Some(first)] => py_str(first),
            _ => "None".to_string(),
        };
        let length = match lengths.into_iter().collect::<Vec<_>>().as_slice() {
            [Some(length)] => length.to_string(),
            _ => "None".to_string(),
        };
        Some(format!("{first}, {length}"))
    }

    /// J105-FM3: whether `e` is `Object.prototype` (the global `Object`).
    /// J105-RF2: `Function.prototype`, `Function` the host global.
    pub(super) fn is_function_prototype(&self, e: &Expression<'_>) -> bool {
        matches!(strip(e), Expression::StaticMemberExpression(p)
            if p.property.name == "prototype"
                && matches!(strip(&p.object), Expression::Identifier(id)
                    if id.name == "Function" && self.is_host_global("Function")))
    }

    pub(super) fn is_object_prototype(&self, e: &Expression<'_>) -> bool {
        matches!(strip(e), Expression::StaticMemberExpression(p)
            if p.property.name == "prototype"
                && matches!(strip(&p.object), Expression::Identifier(id)
                    if id.name == "Object" && self.names_global("Object")))
    }

    /// J105-FM3: the body of a non-arrow function begins: its `this` is its own, whatever class
    /// encloses it. Answers what `leave_this_fn` restores.
    fn enter_this_fn(&mut self) -> SavedThis {
        self.this_frames.push(Some(false));
        self.new_target_frames.push((self.this_frames.len(), false));
        (
            self.class_ctx.take(),
            std::mem::replace(&mut self.before_super, false),
            // J105-OC1: nor is it the class whose static initializer the function stands in.
            self.static_this.take(),
            self.static_super.take(),
        )
    }

    /// J105-FM3: the body of a non-arrow function ends: whether it read its own `this`.
    fn leave_this_fn(&mut self, saved: SavedThis) -> bool {
        (
            self.class_ctx,
            self.before_super,
            self.static_this,
            self.static_super,
        ) = saved;
        self.new_target_read = self.new_target_frames.pop().is_some_and(|(_, read)| read);
        self.this_frames.pop().flatten().unwrap_or(false)
    }

    /// J105-FM3 (FM1 spec 4.3): `this` at a module's top level (or in an arrow there): `undefined`
    /// in an ES module; in a CommonJS module of the dynamic form, the object `module.exports` and
    /// `exports` start as (`exports`' binding, where nothing assigns `exports` or
    /// `module.exports`). Anything else keeps its refusal.
    pub(super) fn module_this(&mut self, span: Span) -> Py {
        match &self.ctx.esm.cjs {
            None => Py::atom("_JS_UNDEFINED"),
            Some(c)
                if c.dynamic
                    && !cjs_exports_rebound(
                        &self.code_text(Span::new(0, self.src.len() as u32)),
                    ) =>
            {
                self.resolve("exports", span)
            }
            Some(_) => self.refuse(span, "this outside a class"),
        }
    }

    // ---------------------------------------------------------------- J86: closures

    /// J88-2: an arrow used as a value: a loose nested `def` emitted before the statement.
    pub(super) fn hoisted_arrow(&mut self, a: &ArrowFunctionExpression<'_>) -> Py {
        // J103-UM2: an async arrow is a value only where `callback` takes it.
        // J103-UM3: or where a registration adapter takes a host callback.
        if a.r#async && self.callback_slots.contains(&a.span) {
            return self.host_callback(a);
        }
        if a.r#async && self.wrong_slots.contains(&a.span) {
            return self.refuse(a.span, HOST_CALLBACK_SLOT_REFUSAL);
        }
        // J105-AS2: in package mode an async arrow is a function value (`nested_def_closure`).
        if a.r#async && !(self.ctx.promise_model && !self.in_kept()) {
            let construct = if self.in_kept() {
                KEPT_ASYNC_ARROW_REFUSAL.to_string()
            } else {
                self.keep_hint(ASYNC_ARROW_REFUSAL)
            };
            return self.refuse(a.span, construct);
        }
        // ADLC B3 (#27): a module-level initializer's arrow is a module-level `def` emitted before
        // the binding (`module_init`).
        if !self.def_stands() {
            return self.refuse(a.span, "arrow function outside a callback argument");
        }
        let name = format!("_js_fn{}", self.tmp);
        self.tmp += 1;
        let mut lines = Vec::new();
        let indent = self.cur_indent;
        let returns = self.nested_def_with(&name, a, indent, &mut lines, true);
        self.pre.extend(lines);
        // J103-U3: what its calls return, for the `.map` it is the callback of.
        Py {
            returns: returns.map(Box::new),
            ..Py::atom(name)
        }
    }

    /// J105-FM2 (FM1 spec 8.1): a nested function declaration (`nested_fn_ok`) as the `def` of its
    /// own name, a local of the enclosing function, as a loose arrow value's is.
    pub(super) fn nested_fn_decl(
        &mut self,
        f: &Function<'_>,
        indent: usize,
        out: &mut Vec<String>,
    ) {
        let (Some(id), Some(body)) = (&f.id, f.body.as_ref()) else {
            return;
        };
        let py = self.local_py(id.name.as_str());
        let closure = Closure {
            span: f.span,
            is_async: false,
            params: &f.params,
            body: ClosureBody::Block(body),
        };
        self.fn_sources.push(crate::fnsrc::FnRecord {
            leaf: py.clone(),
            span: f.span,
            kind: crate::fnsrc::FnKind::Function,
            module_level: false,
            length: Some(js_length(&f.params)),
        });
        let saved_pre = std::mem::take(&mut self.pre);
        let saved_indent = std::mem::replace(&mut self.cur_indent, indent);
        let mut lines = Vec::new();
        self.next_arguments = Some(own_arguments(&self.code_text(f.span)));
        self.next_this_fn = true;
        // J105-AS1: a package-mode async declaration answers a promise (`pm_async_wrap`).
        self.next_pm_async = f.r#async;
        self.next_pm_agen = f.r#async && f.generator && self.ctx.promise_model;
        self.next_gen = f.generator && !f.r#async;
        self.next_ctor = (!f.generator).then(|| id.name.to_string());
        self.nested_def_closure(&py, &closure, indent, &mut lines, true);
        self.cur_indent = saved_indent;
        let pre = std::mem::replace(&mut self.pre, saved_pre);
        out.extend(pre);
        out.extend(lines);
        self.bind(id.name.as_str(), Fact::default());
    }

    /// J105-FM2: the `def` a named function expression's own name reads, where `name` is that
    /// name and no binding inside the function shadows it.
    pub(super) fn self_name(&self, name: &str) -> Option<String> {
        let (_, py, own) = self.self_names.iter().rev().find(|(n, _, _)| n == name)?;
        let inner = self.scopes.iter().rposition(|s| s.contains(name));
        inner.is_none_or(|at| at < *own).then(|| py.clone())
    }

    /// J105-FM2 (FM1 spec sections 1, 8): a function expression that reads no `this`, `super`,
    /// `arguments` or `new.target` is, as a value, the nested `def` an arrow used as a value is
    /// (`hoisted_arrow`): every parameter defaults to `undefined` and extra arguments are taken by
    /// `*_js_extra`. A named one's name is bound inside it to the function itself (`self_name`).
    /// One that reads `this` is FM3's; a `function*` answers its generator object (`gen_wrap`).
    pub(super) fn function_value(&mut self, f: &Function<'_>) -> Py {
        let Some(body) = f.body.as_ref() else {
            return self.refuse(f.span, "function expression");
        };
        // J105-FM3: a TypeScript `this` parameter is a type only.
        // J105-ASX: in package mode an `async function` or `async function*` expression is an
        // async function value (`pm_async_wrap`) or an async generator function value.
        if f.r#async && !self.ctx.promise_model {
            return self.refuse(f.span, "function expression");
        }
        let text = self.code_text(f.span);
        // J105-FM3: one that reads `this` takes it (`_js_this`); `super`, and `arguments` it does
        // not own (or beside `this`), stay refused.
        if word_count(&text, "super") > 0
            || word_count(&text, "arguments") > 0 && !arguments_attributed(&text)
        {
            return self.refuse(f.span, "function expression");
        }
        if !self.def_stands() {
            return self.refuse(f.span, "function expression");
        }
        let name = format!("_js_fn{}", self.tmp);
        self.tmp += 1;
        // A `def` made again on each iteration is rebound each time: its own name read inside it
        // at call time would read a later iteration's function.
        if let Some(id) = &f.id
            && self.breaks.contains(&BreakTarget::Loop)
            && self
                .places(f.span, std::iter::once(&id.name.to_string()))
                .len()
                > 1
        {
            self.refuse_loop_def(f.span, "it reads its own name");
            return Py::atom(name);
        }
        let closure = Closure {
            span: f.span,
            is_async: false,
            params: &f.params,
            body: ClosureBody::Block(body),
        };
        self.fn_sources.push(crate::fnsrc::FnRecord {
            leaf: name.clone(),
            span: f.span,
            kind: crate::fnsrc::FnKind::Function,
            // J105-FM2b: a module initializer's function value is a module-level `def`.
            module_level: self.scopes.is_empty(),
            length: Some(js_length(&f.params)),
        });
        let named = f.id.is_some();
        // J105-LM5c: the binding its own name shadows (a local, a module's function, class or constant)
        // is hidden in its body, as a `catch` binding's is (`try_catch`).
        let mut hidden = None;
        if let Some(id) = &f.id {
            if self.is_local(id.name.as_str()) {
                hidden = Some(self.hide_name(id.name.as_str()));
            }
            self.self_names
                .push((id.name.to_string(), name.clone(), self.scopes.len()));
        }
        let mut lines = Vec::new();
        let indent = self.cur_indent;
        self.next_arguments = Some(own_arguments(&text));
        self.next_this_fn = true;
        self.next_pm_async = f.r#async;
        self.next_pm_agen = f.r#async && f.generator;
        self.next_gen = f.generator && !f.r#async;
        self.next_ctor = (!self.next_gen).then(|| {
            f.id.as_ref()
                .map(|id| id.name.to_string())
                .unwrap_or_default()
        });
        let returns = self.nested_def_closure(&name, &closure, indent, &mut lines, true);
        if named {
            self.self_names.pop();
        }
        if let Some(hidden) = hidden {
            self.unhide_name(hidden);
        }
        self.pre.extend(lines);
        Py {
            returns: returns.map(Box::new),
            ..Py::atom(name)
        }
    }

    /// ADLC B3 (#27), R2.7: an object-literal method shorthand (checked by `object`) as the nested
    /// `def` an arrow used as a value is.
    pub(super) fn hoisted_method(&mut self, f: &Function<'_>) -> Py {
        if !self.def_stands() {
            return self.refuse(
                f.span,
                "object method inside a callback or outside a function",
            );
        }
        let body = f.body.as_ref().expect("checked by `object`");
        let closure = Closure {
            span: f.span,
            is_async: false,
            params: &f.params,
            body: ClosureBody::Block(body),
        };
        let name = format!("_js_fn{}", self.tmp);
        self.tmp += 1;
        // J105-FM2b: its face (`name` from its key, `length`) for the sidecar.
        self.fn_sources.push(crate::fnsrc::FnRecord {
            leaf: name.clone(),
            span: f.span,
            kind: crate::fnsrc::FnKind::Function,
            module_level: self.scopes.is_empty(),
            length: Some(js_length(&f.params)),
        });
        let mut lines = Vec::new();
        let indent = self.cur_indent;
        self.next_arguments = Some(false);
        self.next_this_fn = true;
        // J105-AS2: a package-mode async method answers a promise (`pm_async_wrap`).
        self.next_pm_async = f.r#async;
        // J105-ASX: an `async *m()` answers its async generator object.
        self.next_pm_agen = f.r#async && f.generator && self.ctx.promise_model;
        let returns = self.nested_def_closure(&name, &closure, indent, &mut lines, true);
        self.pre.extend(lines);
        Py {
            returns: returns.map(Box::new),
            ..Py::atom(name)
        }
    }

    /// `const f = (...) => ...` inside a function: a nested `def`, which closes over the enclosing
    /// function's locals as the arrow does; one it assigns is declared `nonlocal`. Refused inside
    /// a loop, where JS gives each iteration its own binding and Python would share one.
    pub(super) fn nested_def(
        &mut self,
        name: &str,
        a: &ArrowFunctionExpression<'_>,
        indent: usize,
        out: &mut Vec<String>,
    ) {
        self.nested_def_with(name, a, indent, out, false);
    }

    /// `loose` (J88-2, an arrow used as a value): every parameter defaults to `undefined`.
    /// All arrows swallow extra arguments, including those bound to a local `const`.
    pub(super) fn nested_def_with(
        &mut self,
        name: &str,
        a: &ArrowFunctionExpression<'_>,
        indent: usize,
        out: &mut Vec<String>,
        loose: bool,
    ) -> Option<Fact> {
        let body = match &a.body {
            ArrowFunctionBody::FunctionBody(body) => ClosureBody::Block(body),
            other => ClosureBody::Expr(
                other
                    .as_expression()
                    .expect("an arrow body is a block or an expression"),
            ),
        };
        let closure = Closure {
            span: a.span,
            is_async: a.r#async,
            params: &a.params,
            body,
        };
        self.fn_sources.push(crate::fnsrc::FnRecord {
            leaf: name.to_string(),
            span: a.span,
            kind: crate::fnsrc::FnKind::Arrow,
            // J105-FM2b: a module initializer's arrow value is a module-level `def`.
            module_level: self.scopes.is_empty(),
            length: Some(js_length(&a.params)),
        });
        self.nested_def_closure(name, &closure, indent, out, loose)
    }

    /// ADLC B3 (#27), R2.7: the shared body of `nested_def_with` (an arrow) and an object-literal
    /// method shorthand, which lowers as the arrow `name: (params) => { body }` would.
    fn nested_def_closure(
        &mut self,
        name: &str,
        a: &Closure<'_, '_>,
        indent: usize,
        out: &mut Vec<String>,
        loose: bool,
    ) -> Option<Fact> {
        // J103-UM2: an async arrow is an `async def` only in a kept function.
        // J103-UM3: or as a host callback, or held in a const for one.
        let host = std::mem::take(&mut self.host_async);
        let sync = std::mem::take(&mut self.sync_slot);
        let own_args = self.next_arguments.take();
        let this_fn = std::mem::take(&mut self.next_this_fn);
        let pm = std::mem::take(&mut self.next_pm_async);
        let agen = std::mem::take(&mut self.next_pm_agen);
        let gen_fn = std::mem::take(&mut self.next_gen);
        let ctor = self.next_ctor.take();
        let saved_arguments = self.arguments_fn;
        let saved_argval = self.arguments_value;
        if let Some(own) = own_args {
            self.arguments_fn = own;
            self.arguments_value = false;
        }
        // J105-AS2: in package mode an async arrow is an async function value: a generator body
        // behind the function answering its promise, as a nested async declaration is.
        let pm_arrow = a.is_async && self.ctx.promise_model && !self.in_kept() && !host;
        let pm = pm || pm_arrow;
        let is_async = a.is_async && !pm_arrow;
        if is_async && !self.in_kept() && !host {
            self.arguments_fn = saved_arguments;
            let construct = self.keep_hint(ASYNC_ARROW_REFUSAL);
            self.refuse(a.span, construct);
            return None;
        }
        // J105-SC1: or in the head of a `for (let ...;;)` (its init, test or update), where a
        // function reading the head's binding is refused (`loop_binds`).
        let in_loop = self.breaks.contains(&BreakTarget::Loop)
            || self
                .loops
                .iter()
                .any(|l| l.decls.values().flatten().any(|d| d.head));
        let mut names = self.params(a.params);
        // J105-FM4 (driver note 3, MOR f14): every arrow, as a module-level one (`default_all`);
        // `loose` (J88-2) arrows had it already.
        let _ = loose;
        default_all(&mut names);
        // J105-G1X (G1R B2): a non-arrow function's own mapped arguments; an arrow reads its
        // enclosing function's.
        let saved_mapped = self.arguments_mapped.clone();
        if let Some(own) = own_args {
            let body = match &a.body {
                ClosureBody::Block(body) => Some(*body),
                ClosureBody::Expr(_) => None,
            };
            self.arguments_mapped = if own {
                self.mapped_params(a.span, a.params, body, &names)
            } else {
                None
            };
        }
        let mut locals = self.param_locals(a.params, &names);
        if let ClosureBody::Block(body) = &a.body {
            let mut stack = vec![locals.clone()];
            // J105-SCX (SCR B1): what the enclosing functions bind here, a parameter of this
            // function excepted (it hides the enclosing binding over the whole function).
            // A block-only binding out of reach where the function is made is none of them
            // (`scope_of`): the function cannot name it.
            let mut outer: HashSet<String> = self
                .scopes
                .iter()
                .flatten()
                .filter(|n| self.scope_of(n, a.span.start).is_some())
                .cloned()
                .collect();
            outer.extend(self.renames.iter().map(|(n, _)| n.clone()));
            outer.extend(self.catch_params.iter().map(|(n, _)| n.clone()));
            for local in &locals {
                outer.remove(local);
            }
            let saved = (
                std::mem::replace(&mut self.collect_outer, outer),
                self.collect_fn.replace(a.span),
            );
            self.collect_block(&body.statements, &mut stack, &mut locals);
            (self.collect_outer, self.collect_fn) = saved;
        }
        self.push_scope(locals, a.span.start);
        let body = match &a.body {
            ClosureBody::Block(b) => b.span,
            ClosureBody::Expr(e) => e.span(),
        };
        self.note_field_binds(a.params, a.span, body);
        let saved_this = this_fn.then(|| self.enter_this_fn());
        // J105-OC1: the lambdas around the `def` are not around its body.
        let saved_lambdas = (
            std::mem::take(&mut self.in_callback),
            std::mem::take(&mut self.chain_lambdas),
        );
        self.def_frames.push(DefFrame {
            scope: self.scopes.len() - 1,
            catches: self.catch_params.len(),
            reads: BTreeSet::new(),
            assigns: BTreeSet::new(),
            catch_read: false,
            start: a.span.start,
            binds: BTreeSet::new(),
            kept: BTreeSet::new(),
            kept_catch: false,
        });
        // ADLC B3 (#27), R2.9: its own loops are its own.
        let saved_loops = std::mem::take(&mut self.loops);
        self.rets.push(None);
        self.ret_facts.push((self.rets.len(), None));
        let saved_pm = std::mem::replace(
            &mut self.pm_async,
            pm.then_some((self.rets.len(), self.lambda_caps.len())),
        );
        let saved_pm_yields = std::mem::replace(&mut self.pm_yields, 0);
        let saved_agen = std::mem::replace(&mut self.pm_agen, agen.then_some(self.rets.len()));
        if pm {
            self.pm_used = true;
        }
        // J103-UM2: an async arrow's body is a kept body that runs work at once, with its own
        // promise locals.
        let saved_async = (self.async_fn, self.async_concurrent);
        let saved_unconsumed = std::mem::take(&mut self.unconsumed);
        if is_async {
            self.async_fn = Some((AsyncMode::Kept, self.rets.len(), self.lambda_caps.len(), 0));
            self.async_concurrent = true;
        }
        self.bind_params(a.params, &[]);
        self.defs.push((self.scopes.len() - 1, BTreeSet::new()));
        self.def_globals.push(BTreeSet::new());
        let saved_breaks = std::mem::take(&mut self.breaks);
        let saved_generator = std::mem::replace(&mut self.in_generator, gen_fn);
        let saved_yields = std::mem::replace(&mut self.yields, 0);
        let saved_try = std::mem::replace(&mut self.try_depth, 0);
        let mut body_out = Vec::new();
        self.rest_param_line(a.params, indent + 1, &mut body_out);
        self.param_defaults(a.params, &names, indent + 1, &mut body_out);
        self.hoist_params(a.params, indent + 1, &mut body_out);
        let mut prologue = body_out.len();
        match &a.body {
            ClosureBody::Block(body) => {
                self.block(&body.statements, indent + 1, &mut body_out);
                if !ends_in_exit(&body.statements) {
                    body_out.push(format!("{}return _JS_UNDEFINED", pad(indent + 1)));
                    self.observe_return(Fact {
                        is_undef: true,
                        ..Fact::default()
                    });
                }
            }
            ClosureBody::Expr(expr) => {
                // A `def` the expression needs (a callback with a pattern parameter, an arrow
                // value) is written inside this one, where the names it reads are bound.
                let mark = self.pre.len();
                let own = self.own_typed_ret();
                self.exit_wrap = true;
                self.exit_typed = own;
                let value = self.expr(expr);
                let value = self.ret_out(expr, value, own);
                body_out.extend(self.take_pre(mark, indent + 1));
                self.observe_return(value.fact());
                body_out.push(format!("{}return {}", pad(indent + 1), value.code));
            }
        }
        if is_async {
            self.unobserved_at_end();
        }
        let pm_yields = std::mem::replace(&mut self.pm_yields, saved_pm_yields);
        self.pm_async = saved_pm;
        self.pm_agen = saved_agen;
        if agen && pm_yields == 0 {
            body_out.push(format!(
                "{}yield  # an async function* is a generator",
                pad(indent + 1)
            ));
        }
        if gen_fn && self.yields == 0 {
            body_out.push(format!(
                "{}yield  # a function* is a generator",
                pad(indent + 1)
            ));
        }
        self.yields = saved_yields;
        self.try_depth = saved_try;
        self.unconsumed = saved_unconsumed;
        (self.async_fn, self.async_concurrent) = saved_async;
        // J103-U3: the meet of its returns (a body that only throws returns nothing: no fact).
        let (_, returns) = self.ret_facts.pop().expect("pushed above");
        self.breaks = saved_breaks;
        self.in_generator = saved_generator;
        let (_, nonlocals) = self.defs.pop().expect("pushed above");
        let globals = self.def_globals.pop().expect("pushed with defs");
        self.new_target_read = false;
        (self.in_callback, self.chain_lambdas) = saved_lambdas;
        let reads_this = saved_this.is_some_and(|saved| self.leave_this_fn(saved));
        let reads_nt = std::mem::take(&mut self.new_target_read);
        self.rets.pop();
        self.pop_scope();
        self.loops = saved_loops;
        let frame = self.def_frames.pop().expect("pushed above");
        self.note_kept(&frame, sync);
        // J105-FM2 (FM1 spec 8.2): a callback a builtin method runs before it returns and does
        // not keep (`sync_slot`) runs inside the iteration that made it, where the iteration's
        // binding and the function's one Python local hold the same value: one that reads or
        // assigns what a kept closure could not (`loop_def_hazard`) closes over the local itself.
        // J105-GF4: but a function it makes may outlive the iteration, so what that one reads or assigns
        // is bound here as if the callback were kept: the inner function closes over the callback's parameter.
        let mut binds = if !in_loop {
            Vec::new()
        } else if sync && self.loop_def_hazard(a.span, &frame) {
            let both =
                |names: &BTreeSet<String>| names.intersection(&frame.kept).cloned().collect();
            let kept = DefFrame {
                reads: both(&frame.reads),
                assigns: both(&frame.assigns),
                catch_read: frame.kept_catch,
                kept: BTreeSet::new(),
                binds: BTreeSet::new(),
                ..frame
            };
            self.callback_writes(a.span.start, &frame.assigns);
            self.loop_binds(a.span, &kept)
        } else {
            self.loop_binds(a.span, &frame)
        };
        // J105-CP1: the block `const`s it binds (`check_block_capture`), once each.
        for py in &frame.binds {
            let bind = format!("{py}={py}");
            if !binds.contains(&bind) {
                binds.push(bind);
            }
        }
        let params = join_params(&names);
        let takes_args = own_args == Some(true);
        self.arguments_fn = saved_arguments;
        self.arguments_mapped = saved_mapped;
        // J105-PM2: a non-arrow function's own arguments object; an arrow's read is its
        // enclosing function's (the flag goes on up).
        let argobj =
            own_args.is_some() && std::mem::replace(&mut self.arguments_value, saved_argval);
        // Use the reserved prefix so a source parameter named `_` cannot collide. ADLC B3 (#27),
        // R2.14: a rest parameter (`*name`) is the catch-all itself; the loop bindings follow it
        // as keyword-only parameters, as they follow `*_js_extra`.
        // J105-FM2b: a function that reads `arguments` takes them all as `*_js_args`, and binds
        // its parameters from the tuple first (`arguments_unpack`).
        let mut signature = if takes_args {
            let mut lines = arguments_unpack(&names, indent + 1);
            if argobj {
                lines.push(format!(
                    "{}_js_argobj = _js_ob_arguments(_js_args)",
                    pad(indent + 1)
                ));
            }
            prologue += lines.len();
            body_out.splice(0..0, lines);
            "*_js_args".to_string()
        } else if names.iter().any(|(_, py)| py.starts_with('*')) {
            params
        } else if params.is_empty() {
            "*_js_extra".to_string()
        } else {
            format!("{params}, *_js_extra")
        };
        // ADLC B3 (#27), R2.9: after `*_js_extra`, keyword-only, so no argument reaches them.
        for bind in &binds {
            signature.push_str(", ");
            signature.push_str(bind);
        }
        // J105-FM3 (FM1 spec 2.1): a function that reads its own `this` takes it keyword-only.
        if reads_this {
            signature.push_str(", _js_this=_JS_UNDEFINED");
        }
        // J105-PMX (PMR B1): and `new.target`, keyword-only too.
        if reads_nt {
            signature.push_str(", _js_new_target=_JS_UNDEFINED");
        }
        let def = if is_async { "async def" } else { "def" };
        let def_at = out.len();
        out.push(format!("{}{def} {name}({signature}):", pad(indent)));
        if !nonlocals.is_empty() {
            // J105-SCX (SCR M2): a per-iteration cell is bound (`loop_binds`), never `nonlocal`.
            let names: Vec<String> = nonlocals
                .iter()
                .map(|n| self.local_py(n))
                .filter(|py| !py.ends_with("[0]"))
                .collect();
            if !names.is_empty() {
                out.push(format!("{}nonlocal {}", pad(indent + 1), names.join(", ")));
            }
        }
        if !globals.is_empty() {
            let names: Vec<String> = globals.iter().map(|n| self.globals[n].clone()).collect();
            out.push(format!("{}global {}", pad(indent + 1), names.join(", ")));
        }
        let body_at = out.len();
        out.extend(body_out);
        if gen_fn {
            self.gen_check_lambdas(&out[def_at..], a.span);
        }
        if gen_fn && !gen_wrap(out, def_at, body_at, prologue, name) {
            self.refuse(a.span, "function expression");
        }
        if pm {
            self.pm_check_lambdas(&out[def_at..], a.span);
            let wrapper = if agen {
                pm_agen_wrap(&mut out[def_at], name, None)
            } else {
                pm_async_wrap(&mut out[def_at], name, pm_yields > 0, None)
            };
            out.extend(wrapper.into_iter().skip(1));
        }
        if reads_this {
            out.push(format!("{}_js_this_fn({name})", pad(indent)));
        }
        if reads_nt {
            out.push(format!("{}_js_ob_new_target_fn({name})", pad(indent)));
        }
        // J105-PM1 (object model 6.1): a function declaration or expression `new` may construct.
        if let Some(js) = ctor
            && !a.is_async
            && (reads_this
                || reads_nt
                || !js.is_empty()
                    && named_ctor(&self.code_text(Span::new(0, self.src.len() as u32)), &js))
        {
            out.push(format!("{}_js_ob_ctor_fn({name})", pad(indent)));
        }
        if pm || gen_fn {
            // Its call answers a promise or a generator object, of which nothing is proven.
            return Some(Fact::default());
        }
        returns.filter(|f| !f.top)
    }

    /// ADLC B3 (#27), R2.9: a function defined inside a loop is refused with its reason.
    pub(super) fn refuse_loop_def(&mut self, span: Span, why: &str) {
        let construct = format!("function defined inside a loop: {why}");
        self.refuse(span, construct);
    }

    /// ADLC B3 (#27), R2.9: the keyword-only defaults (`id=id`) a function defined inside a loop
    /// binds, one per loop-scoped binding it reads. A Python `def` closes over a variable, shared
    /// by every iteration; JS closes over the iteration's own binding, which a `const` (or a `let`
    /// nothing assigns) holds unchanged from its declaration to the end of the iteration, so the
    /// value at `def` time is the value the closure reads. What cannot be that is refused.
    pub(super) fn loop_binds(&mut self, span: Span, frame: &DefFrame) -> Vec<String> {
        let mut binds = Vec::new();
        // J105-SCX (SCR M2, e17): a catch binding is never assigned (that is refused), so the
        // value it holds when the function is made is the one the function reads: bound.
        if frame.catch_read {
            let caught: Vec<String> = self.catch_params
                [..frame.catches.min(self.catch_params.len())]
                .iter()
                .map(|(_, py)| py.clone())
                .collect();
            // J105-SCX (SCR m4): one the catch block assigns may change after the function is
            // made (a round found it written, `Assume::catch_writes`).
            if caught
                .iter()
                .any(|py| self.assume.catch_writes.contains(py))
            {
                self.refuse_loop_def(span, "it reads a catch binding the catch block assigns");
            }
            for py in caught {
                let bind = format!("{py}={py}");
                if !binds.contains(&bind) {
                    binds.push(bind);
                }
            }
        }
        // J105-GF4: the loops around the function, for a write a callback makes (`callback_writes`).
        let around: Vec<(u32, u32)> = self.loops.iter().map(|l| l.span).collect();
        // J105-GF5: a write in an earlier part of the statement runs after the `def` has bound its copy.
        let before = (self.pre_from.min(span.start), span.start);
        // ADLC B3 (#27) X6: a binding the function only writes is as shared as one it reads.
        for name in frame.reads.union(&frame.assigns) {
            // J105-MA2 (CPR F1): the declaration the function's reads reach (they all reach the
            // same one: the function starts inside every block that holds it).
            let Some(decl) = self
                .loops
                .iter()
                .find_map(|l| {
                    l.decls
                        .get(name.as_str())
                        .and_then(|d| LoopDecl::resolve(d, span.start))
                })
                .cloned()
            else {
                continue;
            };
            // J105-SCX (SCR M2): a declaration with a per-iteration cell: the function binds it.
            // Only made after the declaration is complete (a function in a `for` head, or made
            // before the declaration, keeps its refusal below).
            let py = self.local_base(name);
            // J105-GF4: nor is a cell there for a function in the loop's test, written before the loop.
            let in_head = decl.head
                && self.loops.iter().any(|l| {
                    let holds = |(s, e): (u32, u32)| s <= span.start && span.start < e;
                    l.span.0 < decl.end
                        && decl.end <= l.span.1
                        && !l.body.is_some_and(holds)
                        && l.decls
                            .get(name.as_str())
                            .is_some_and(|d| d.iter().any(|d| d.end == decl.end && d.depth == 1))
                });
            if self.cell_py.contains(&py) && decl.end <= span.start && !in_head {
                binds.push(format!("{py}={py}"));
                continue;
            }
            if frame.assigns.contains(name) {
                self.ask_cell(name, decl.end);
                self.refuse_loop_def(span, &format!("it assigns `{name}`, declared in the loop"));
            } else if decl.head {
                // J105-SC1: JS gives each iteration its own copy of the head binding, made before
                // the update runs: a function defined in the body reads that copy, which holds the
                // value it has when the function is made unless the body assigns it afterwards
                // (checked when the loop is done). One defined in the head stays refused.
                let in_body = self.loops.iter().position(|l| {
                    l.body.is_some_and(|(s, e)| {
                        s <= span.start
                            && span.start < e
                            && l.span.0 < decl.end
                            && decl.end <= l.span.1
                    }) && l.decls.get(name.as_str()).is_some_and(|d| {
                        d.iter()
                            .any(|d| d.end == decl.end && d.head && d.depth == 1)
                    })
                });
                match in_body {
                    Some(at) => {
                        let mut inner: Vec<(u32, u32)> =
                            self.loops[at + 1..].iter().map(|l| l.span).collect();
                        inner.push(before);
                        self.loops[at]
                            .head_captures
                            .push((name.clone(), decl.end, span, inner));
                        let py = self.local_py(name);
                        binds.push(format!("{py}={py}"));
                        continue;
                    }
                    None => {
                        let why = format!("it reads `{name}`, a binding of a `for (;;)` head");
                        self.refuse_loop_def(span, &why);
                    }
                }
            } else if decl.end > span.start {
                let why = format!("it reads `{name}` before its declaration is complete");
                self.refuse_loop_def(span, &why);
            }
            for l in &mut self.loops {
                if l.decls
                    .get(name.as_str())
                    .is_some_and(|d| d.iter().any(|d| d.end == decl.end))
                {
                    let mut inner = around.clone();
                    inner.retain(|(s, _)| decl.end <= *s);
                    inner.push(before);
                    l.captures.push((name.clone(), decl.end, span, inner));
                }
            }
            let py = self.local_py(name);
            binds.push(format!("{py}={py}"));
        }
        binds
    }

    /// J105-GF4: `frame`'s function was made in the function being lowered: what it reads and assigns may be read
    /// after that one returns, or, where a builtin calls it at once (`sync`), only what its own kept functions do.
    pub(super) fn note_kept(&mut self, frame: &DefFrame, sync: bool) {
        if let Some(outer) = self.def_frames.last_mut() {
            outer.kept.extend(frame.kept.iter().cloned());
            outer.kept_catch |= frame.kept_catch;
            if !sync {
                outer
                    .kept
                    .extend(frame.reads.union(&frame.assigns).cloned());
                outer.kept_catch |= frame.catch_read;
            }
        }
    }

    /// J105-GF4: a callback a builtin calls at once, made at `at`, assigns `names`: a function of the iteration
    /// that has bound a copy of one of them before would not see it (checked when the loop is done).
    fn callback_writes(&mut self, at: u32, names: &BTreeSet<String>) {
        for l in &mut self.loops {
            for name in names {
                if let Some(decl) = l.decls.get(name).and_then(|d| LoopDecl::resolve(d, at)) {
                    let write = (name.clone(), decl.end, at);
                    if decl.head {
                        l.assigned_at.push(write);
                    } else {
                        l.callback_at.push(write);
                    }
                }
            }
        }
    }

    /// J105-FM2: whether `loop_binds` would refuse the function made at `span` (read without
    /// refusing anything).
    fn loop_def_hazard(&self, span: Span, frame: &DefFrame) -> bool {
        if frame.catch_read {
            return true;
        }
        frame.reads.union(&frame.assigns).any(|name| {
            self.loops
                .iter()
                .find_map(|l| {
                    l.decls
                        .get(name.as_str())
                        .and_then(|d| LoopDecl::resolve(d, span.start))
                })
                .is_some_and(|decl| {
                    frame.assigns.contains(name) || decl.head || decl.end > span.start
                })
        })
    }
}

pub fn generator_names(program: &Program<'_>) -> HashSet<String> {
    let mut out = HashSet::new();
    for stmt in &program.body {
        let decl = match stmt {
            Statement::ExportDeclaration(e) => Some(&e.declaration),
            _ => stmt.as_declaration(),
        };
        if let Some(Declaration::FunctionDeclaration(f)) = decl
            && f.generator
            && let Some(id) = &f.id
        {
            out.insert(id.name.to_string());
        }
    }
    out
}

/// J103-UM1: a top-level function declaration of a module, for the `[[async_kept]]` /
/// `[[async_boundary]]` row checks (`lib.rs`, `check_async_rows`).
pub struct TopFunction {
    pub span: Span,
    pub is_async: bool,
    /// `export function`, or named in an `export { ... }` list.
    pub exported: bool,
    /// J103-UM5: exported only through an `export { ... }` list.
    pub listed: bool,
}

/// J103-UM1: the module's top-level function declarations, by source name.
pub fn top_functions(program: &Program<'_>) -> HashMap<String, TopFunction> {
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
        if let Some(Declaration::FunctionDeclaration(f)) = decl
            && f.body.is_some()
            && let Some(id) = &f.id
        {
            out.insert(
                id.name.to_string(),
                TopFunction {
                    span: f.span,
                    is_async: f.r#async,
                    exported: exported || listed.contains(id.name.as_str()),
                    listed: !exported && listed.contains(id.name.as_str()),
                },
            );
        }
    }
    out
}

/// J105-FM2b (FM1 spec 5.5): the lines that bind a `*_js_args` function's parameters from the
/// tuple, in order: a missing one is `undefined`, a rest parameter the tuple's tail (its existing
/// `r = list(_js_rest)` line follows). The default and destructuring lines follow them, as after a header.
fn arguments_unpack(names: &[(String, String)], indent: usize) -> Vec<String> {
    names
        .iter()
        .enumerate()
        .map(|(i, (_, py))| match py.strip_prefix('*') {
            Some(rest) => format!("{}{rest} = _js_args[{i}:]", pad(indent)),
            None => {
                let bare = py.split('=').next().unwrap_or(py);
                format!(
                    "{}{bare} = _js_args[{i}] if len(_js_args) > {i} else _JS_UNDEFINED",
                    pad(indent)
                )
            }
        })
        .collect()
}

/// J105-FM2b (FM1 spec 5.5): a non-arrow function whose every `arguments` is its own: its text
/// names `arguments` and holds no other non-arrow function (its own `function` keyword aside) or
/// class, whose `arguments` would be theirs. An arrow in it reads its `arguments`. J105-FM3: it
/// may read its `this` (`_js_this`, keyword-only after `*_js_args`).
pub(super) fn own_arguments(text: &str) -> bool {
    (word_count(text, "arguments") > 0
        && word_count(text, "function") <= 1
        && word_count(text, "class") == 0
        && word_count(text, "super") == 0)
        // J105-G1B (row 2): or, read as tokens, it reads `arguments` outside every nested function
        // (a `'function'` string, a nested `function` with reads of its own).
        || fn_arguments::own_reads(text).is_some_and(|n| n > 0)
}

/// J105-G1B (row 2): every `arguments` read in `text` (a function's source) is known to be its own
/// or a nested function's, which lowers it in its own body (`fn_arguments::own_reads`).
fn arguments_attributed(text: &str) -> bool {
    own_arguments(text) || fn_arguments::own_reads(text).is_some()
}

/// J105-FM2b (FM1 spec 2.2, 5.2): a function's JS `length`: its parameters before the first one with a
/// default (a destructured one counts, the rest parameter does not; TypeScript's `x?` is an
/// ordinary one, and a `this` parameter is not one).
fn js_length(params: &FormalParameters<'_>) -> u32 {
    params
        .items
        .iter()
        .take_while(|p| p.initializer.is_none())
        .count() as u32
}

pub(super) fn method_as_value(name: &str) -> String {
    format!("method .{name} read as a value (a method may only be called directly)")
}

/// J105-FM2 (FM1 spec 8.1): a nested function declaration FM2 hoists: a plain (not async, not
/// generator) function with a body that names no `this`, `super`, `arguments` or `new.target`.
/// J105-PM2 (object model 6.1): a nested function declaration's text may read `this` (the `def`
/// takes `_js_this`, as a module-level one does since FM3); `super` stays refused, and `arguments`
/// only where the function owns it (`own_arguments`).
pub(super) fn nested_receiver_ok(text: &str) -> bool {
    if !names_receiver_fm2(text) {
        return true;
    }
    word_count(text, "super") == 0
        && (word_count(text, "arguments") == 0 || arguments_attributed(text))
}

/// J105-PM2 (NamedEvaluation): the name `x = <here>` / `const x = <here>` gives the expression
/// that starts right after `before`: the identifier before a plain `=` (not `==`, `=>`, a compound
/// or a member target). `None` for any other position.
pub(super) fn assigned_name(before: &str) -> Option<String> {
    let t = before.trim_end();
    let rest = t.strip_suffix('=')?;
    if rest.ends_with([
        '=', '!', '<', '>', '+', '-', '*', '/', '%', '&', '|', '^', '?',
    ]) {
        return None;
    }
    let rest = rest.trim_end();
    let ident = |c: char| c.is_alphanumeric() || c == '_' || c == '$';
    let start = rest.rfind(|c: char| !ident(c)).map_or(0, |i| {
        i + rest[i..].chars().next().map_or(1, char::len_utf8)
    });
    let name = &rest[start..];
    if name.is_empty() || name.starts_with(|c: char| c.is_ascii_digit()) {
        return None;
    }
    let lead = rest[..start].trim_end();
    if lead.ends_with(['.', '#', ')', ']']) {
        return None;
    }
    Some(name.to_string())
}

pub(super) fn nested_fn_ok(f: &Function<'_>) -> bool {
    f.id.is_some() && !f.r#async && f.body.is_some()
}

pub(super) fn js_path(path: &str) -> bool {
    path.ends_with(".js") || path.ends_with(".mjs") || path.ends_with(".cjs")
}

/// The spans of the defaults and computed keys inside a parameter's pattern.
fn pattern_reads(pattern: &BindingPattern<'_>, out: &mut Vec<Span>) {
    match pattern {
        BindingPattern::BindingIdentifier(_) => {}
        BindingPattern::AssignmentPattern(a) => {
            out.push(a.right.span());
            pattern_reads(&a.left, out);
        }
        BindingPattern::ArrayPattern(a) => {
            for element in a.elements.iter().flatten() {
                pattern_reads(element, out);
            }
            if let Some(rest) = &a.rest {
                pattern_reads(&rest.argument, out);
            }
        }
        BindingPattern::ObjectPattern(o) => {
            for property in &o.properties {
                if property.computed {
                    out.push(property.key.span());
                }
                pattern_reads(&property.value, out);
            }
            if let Some(rest) = &o.rest {
                pattern_reads(&rest.argument, out);
            }
        }
    }
}

/// How many leading parameters a `def` of `params` cannot be called without (`param_defaulted`).
pub(super) fn required_params(params: &FormalParameters<'_>, js: bool) -> usize {
    let mut after_default = false;
    let mut required = 0;
    for (i, p) in params.items.iter().enumerate() {
        if !param_defaulted(p, js, after_default) {
            required = i + 1;
        }
        after_default |= p.initializer.is_some();
    }
    required
}

/// J105-FM2: whether parameter `p` is spelled with `=_JS_UNDEFINED`: JS passes `undefined` for a
/// missing argument, so every parameter may be missing. A JavaScript source (`js`, no type
/// checker) and an unannotated TypeScript parameter get the default; an annotated TypeScript one
/// keeps today's spelling (its callers are checked to pass it; a direct call that does not pads
/// the call, `module_call`), as do the optional (`x?`), defaulted and after-a-default ones, which
/// always had it.
pub(super) fn param_defaulted(p: &FormalParameter<'_>, js: bool, after_default: bool) -> bool {
    p.optional || p.initializer.is_some() || after_default || js || p.type_annotation.is_none()
}

/// J105-FM4 (driver note 3): every parameter spelled with `=_JS_UNDEFINED` (a rest parameter is
/// already the catch-all): JS passes `undefined` for each missing argument.
pub(super) fn default_all(names: &mut [(String, String)]) {
    for (_, py) in names.iter_mut() {
        if !py.ends_with("=_JS_UNDEFINED") && !py.starts_with('*') && !py.contains('=') {
            py.push_str("=_JS_UNDEFINED");
        }
    }
}

pub(super) fn join_params(names: &[(String, String)]) -> String {
    names
        .iter()
        .map(|(_, py)| py.as_str())
        .collect::<Vec<_>>()
        .join(", ")
}

/// J103-U4: the `this` a member chain (`this.a.b`, `this.m()`, `this[k]`) starts from.
pub(super) fn this_root(e: &Expression<'_>) -> Option<Span> {
    match strip(e) {
        Expression::ThisExpression(t) => Some(t.span),
        Expression::StaticMemberExpression(m) => this_root(&m.object),
        Expression::ComputedMemberExpression(m) => this_root(&m.object),
        Expression::CallExpression(c) => this_root(&c.callee),
        _ => None,
    }
}

/// J103-U4: whether `s` is a `super(...)` call statement (an Error subclass's constructor opens
/// with one).
pub(super) fn opens_with_super(s: &Statement<'_>) -> bool {
    matches!(s, Statement::ExpressionStatement(e)
        if matches!(strip(&e.expression), Expression::CallExpression(c)
            if matches!(c.callee, Expression::Super(_))))
}

/// J103-U4: whether `opening` (a constructor's `super(...)` statement) passes the constructor's
/// parameters on unchanged: plain names, no default, no rest, in order, all of them.
pub(super) fn super_forwards(opening: &[Statement<'_>], params: &FormalParameters<'_>) -> bool {
    let Some(Statement::ExpressionStatement(e)) = opening.first() else {
        return false;
    };
    let Expression::CallExpression(c) = strip(&e.expression) else {
        return false;
    };
    if params.rest.is_some() || params.items.len() != c.arguments.len() {
        return false;
    }
    params.items.iter().zip(&c.arguments).all(|(p, a)| {
        let BindingPattern::BindingIdentifier(name) = &p.pattern else {
            return false;
        };
        p.initializer.is_none()
            && matches!(a.as_expression().map(strip), Some(Expression::Identifier(id)) if id.name == name.name)
    })
}

/// J90-P7 (#316 G4): mypyc 2.4.1 cannot compile a method of a non-native class whose body holds a
/// nested function or lambda that captures a variable (an internal error, mypyc/mypyc#1205; fixed
/// by python/mypy#22237, not in a release). Every class crabpot writes is non-native under mypyc, so a
/// method holding a `def` or a `lambda` is written as a module-level function
/// `_js_method_<Class>_<name>` right after the class, and the method forwards to it with the same
/// parameters: the same body, the same `self`, run in the same order. crabpot emits no `super()`
/// (whose `__class__` cell would not survive the move), and refuses a TypeScript name with a
/// `_js_` prefix, so the new name cannot meet one from the source. A class written inside a
/// function (indented) is left as it is.
pub(super) fn hoist_closure_methods(lines: Vec<String>) -> Vec<String> {
    let Some(at) = lines.iter().position(|l| l.starts_with("class ")) else {
        return lines;
    };
    let class = lines[at]["class ".len()..]
        .split(['(', ':'])
        .next()
        .unwrap_or("")
        .to_string();
    // Split the class body into member chunks: each starts at a `    def` (with the decorator line
    // before it, when there is one).
    // J103-UM4: a kept method is an `async def` member.
    let is_def = |l: &str| l.starts_with("    def ") || l.starts_with("    async def ");
    let mut head: Vec<String> = lines[..=at].to_vec();
    let mut chunks: Vec<Vec<String>> = Vec::new();
    let mut i = at + 1;
    while i < lines.len() {
        let line = &lines[i];
        let starts = is_def(line)
            || (line.starts_with("    @") && lines.get(i + 1).is_some_and(|n| is_def(n)));
        if starts {
            let mut chunk = vec![line.clone()];
            if line.starts_with("    @") {
                i += 1;
                chunk.push(lines[i].clone());
            }
            i += 1;
            while i < lines.len() && (lines[i].is_empty() || lines[i].starts_with("        ")) {
                chunk.push(lines[i].clone());
                i += 1;
            }
            chunks.push(chunk);
        } else if chunks.is_empty() {
            head.push(line.clone());
            i += 1;
        } else {
            // Anything else after the first member: keep the class as written.
            return lines;
        }
    }
    let nested = |chunk: &[String]| {
        chunk.iter().skip_while(|l| !is_def(l)).skip(1).any(|l| {
            let t = l.trim_start();
            t.starts_with("def ") || has_word(l, "lambda")
        })
    };
    let mut body: Vec<String> = head;
    let mut after: Vec<String> = Vec::new();
    for chunk in chunks {
        if !nested(&chunk) {
            body.extend(chunk);
            continue;
        }
        let d = chunk.iter().position(|l| is_def(l)).expect("a def");
        let header = &chunk[d];
        // J103-UM4: an `async def` member forwards to an `async def` function it awaits (a
        // coroutine awaited at once runs in the caller's turn: no loop turn is added).
        let is_async = header.starts_with("    async def ");
        let prefix = if is_async {
            "    async def "
        } else {
            "    def "
        };
        let key = header[prefix.len()..]
            .split('(')
            .next()
            .unwrap_or("")
            .to_string();
        let open = header.find('(').expect("(");
        let close = header.rfind(')').expect(")");
        let params = &header[open + 1..close];
        let tail = &header[close..];
        let fname = format!("_js_method_{class}_{key}");
        // J105-PMX: a parameter after `*args` is keyword-only (a static method's `_js_this`), so it
        // is forwarded by name.
        let mut keyword = false;
        let forward: Vec<String> = split_params(params)
            .into_iter()
            .filter_map(|p| {
                let name = p.split('=').next().unwrap_or("").trim().to_string();
                let by_name = keyword && !name.starts_with('*');
                keyword |= name.starts_with('*');
                // J105-G1CXe: a bare `*` (a TypeScript static method without parameters that reads
                // `this`) only marks the next ones, and `*_` is no argument.
                if name == "*" || name == "*_" {
                    None
                } else if by_name {
                    Some(format!("{name}={name}"))
                } else {
                    Some(name)
                }
            })
            .collect();
        // The method: its decorator and header as written, one forwarding line.
        body.extend(chunk[..=d].iter().cloned());
        let awaited = if is_async { "await " } else { "" };
        body.push(format!(
            "        return {awaited}{fname}({})",
            forward.join(", ")
        ));
        // The function: the same header under the new name, the body one level out.
        let trailing: Vec<&String> = chunk[d + 1..].iter().collect();
        let blank = trailing.iter().rev().take_while(|l| l.is_empty()).count();
        after.push(String::new());
        after.push(String::new());
        let returns = tail.trim_start_matches(')').trim_end_matches(':');
        let def = if is_async { "async def" } else { "def" };
        after.push(format!("{def} {fname}({params}){returns}:"));
        for l in &trailing[..trailing.len() - blank] {
            after.push(if l.is_empty() {
                String::new()
            } else {
                l[4..].to_string()
            });
        }
        for _ in 0..blank {
            body.push(String::new());
        }
    }
    // Keep the blank lines that separated members in the class as the source had them.
    let mut out = body;
    while out.last().is_some_and(String::is_empty) {
        out.pop();
    }
    out.extend(after);
    out
}

/// A parameter list split at its top-level commas.
fn split_params(params: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut from = 0;
    for (i, c) in params.char_indices() {
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            ',' if depth == 0 => {
                out.push(params[from..i].trim());
                from = i + 1;
            }
            _ => {}
        }
    }
    if !params[from..].trim().is_empty() {
        out.push(params[from..].trim());
    }
    out
}

/// J105-FM3: whether a function's text (comments blanked) names `this` outside its string and
/// template-literal text: it may read its own `this` (one in a nested function or class counts).
pub(super) fn names_this(text: &str) -> bool {
    let bytes = text.as_bytes();
    let word = |c: u8| c.is_ascii_alphanumeric() || c == b'_' || c == b'$' || c >= 0x80;
    // The brace depth of each `${` open: its `}` returns to the template's text.
    let mut holes: Vec<usize> = Vec::new();
    let mut depth = 0usize;
    let mut i = 0;
    // Skips a template's text from `i` (just after a backtick or a hole's `}`): to the closing
    // backtick, or into the next `${` (pushed).
    let template = |mut i: usize, holes: &mut Vec<usize>, depth: usize| -> usize {
        while i < bytes.len() {
            match bytes[i] {
                b'\\' => i += 2,
                b'`' => return i + 1,
                b'$' if bytes.get(i + 1) == Some(&b'{') => {
                    holes.push(depth);
                    return i + 2;
                }
                _ => i += 1,
            }
        }
        i
    };
    while i < bytes.len() {
        match bytes[i] {
            q @ (b'"' | b'\'') => {
                i += 1;
                while i < bytes.len() && bytes[i] != q && bytes[i] != b'\n' {
                    i += if bytes[i] == b'\\' { 2 } else { 1 };
                }
            }
            b'`' => {
                i = template(i + 1, &mut holes, depth);
                continue;
            }
            b'{' => depth += 1,
            b'}' if holes.last() == Some(&depth) => {
                holes.pop();
                i = template(i + 1, &mut holes, depth);
                continue;
            }
            b'}' => depth = depth.saturating_sub(1),
            b't' if bytes[i..].starts_with(b"this")
                && (i == 0 || !word(bytes[i - 1]))
                && bytes.get(i + 4).is_none_or(|&c| !word(c)) =>
            {
                return true;
            }
            _ => {}
        }
        i += 1;
    }
    false
}

/// J105-FM3: a `def` line with the keyword-only `_js_this=_JS_UNDEFINED` added after its
/// parameters (after a `*` parameter when there is one).
pub(super) fn with_this_param(line: &str) -> String {
    with_keyword_param(line, "_js_this=_JS_UNDEFINED")
}

/// J105-PMX: the `def` line with the keyword-only parameter `param` (`name=default`) added.
fn with_keyword_param(line: &str, param: &str) -> String {
    let open = line.find('(').expect("a def line");
    let close = balanced_close(line, open).expect("a def line closes its parameters");
    let params = &line[open + 1..close];
    let add = if params.trim().is_empty() {
        format!("*, {param}")
    } else if params.split(", ").any(|p| p.starts_with('*')) {
        format!(", {param}")
    } else {
        format!(", *, {param}")
    };
    format!("{}{add}{}", &line[..close], &line[close..])
}

/// ADLC B3 (#27), R2.7: whether the text of an object method names `this`, `super`, `arguments`
/// or `new.target` (a word in a string or comment counts: the method is refused, never mis-bound).
/// J105-FM2: `names_receiver` without `new.target` (a function's is `undefined`, FM1 spec 5.6):
/// whether a function expression or a nested declaration names `this`, `super` or `arguments`.
fn names_receiver_fm2(text: &str) -> bool {
    let bytes = text.as_bytes();
    let word = |c: u8| c.is_ascii_alphanumeric() || c == b'_' || c == b'$' || c >= 0x80;
    ["this", "super", "arguments"].iter().any(|name| {
        let mut from = 0;
        while let Some(at) = text[from..].find(name) {
            let start = from + at;
            let end = start + name.len();
            if (start == 0 || !word(bytes[start - 1])) && (end == bytes.len() || !word(bytes[end]))
            {
                return true;
            }
            from = end;
        }
        false
    })
}

pub(super) fn names_receiver(text: &str) -> bool {
    let bytes = text.as_bytes();
    let word = |c: u8| c.is_ascii_alphanumeric() || c == b'_' || c == b'$' || c >= 0x80;
    for name in ["this", "super", "arguments"] {
        let mut from = 0;
        while let Some(at) = text[from..].find(name) {
            let start = from + at;
            let end = start + name.len();
            if (start == 0 || !word(bytes[start - 1])) && (end == bytes.len() || !word(bytes[end]))
            {
                return true;
            }
            from = end;
        }
    }
    let mut from = 0;
    while let Some(at) = text[from..].find("new") {
        let start = from + at;
        let end = start + 3;
        if (start == 0 || !word(bytes[start - 1])) && text[end..].trim_start().starts_with('.') {
            return true;
        }
        from = end;
    }
    false
}

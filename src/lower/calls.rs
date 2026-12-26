//! calls: arguments, method dispatch, `new` (split out of `src/lower.rs` by J105-LS; no logic changed).

use super::held::held_name;
use super::object_methods::{
    SlotCall, dispatch_with_text, function_literal, is_data_literal, may_be_object,
};
use super::object_names::Owner;
use super::static_methods::{StaticCallee, apart_def};
use super::*;
use crate::dictionary::{ArgSite, Meaning, Position, Site, Status, V_ALL, V_INDEX, V_INT};

impl<'s> Lowerer<'s> {
    /// `o.k` (lifted out of `expr_inner` for ADLC B3 #27: a link of an optional chain).
    /// J105-FM2b (FM1 spec 5.5): the value a spread iterates; `...arguments` is a list of them.
    pub(super) fn spread_value(&mut self, e: &Expression<'_>) -> Py {
        if self.is_arguments(e) && self.arguments_fn {
            return Py {
                is_list: true,
                ..Py::atom(format!("list({})", self.args_now()))
            };
        }
        self.expr(e)
    }

    pub(super) fn args(
        &mut self,
        args: &[Argument<'_>],
        callback: Option<usize>,
        spread_ok: bool,
    ) -> Option<Vec<String>> {
        let lowered = self.args_py(args, callback, spread_ok)?;
        Some(lowered.into_iter().map(|a| a.code).collect())
    }

    /// The arguments lowered, with what each proves (J87). A spread argument's code starts `*`.
    pub(super) fn args_py(
        &mut self,
        args: &[Argument<'_>],
        callback: Option<usize>,
        spread_ok: bool,
    ) -> Option<Vec<Py>> {
        let spread_list = std::mem::take(&mut self.spread_list);
        let spread_call = std::mem::take(&mut self.spread_call);
        let exit_from = self.exit_args.take();
        let walrus = std::mem::take(&mut self.exit_walrus_args);
        let slot_class = std::mem::take(&mut self.slot_class);
        let slot_kept = std::mem::take(&mut self.slot_kept);
        let mut slot_raw = None;
        let mut out = Vec::new();
        for (i, arg) in args.iter().enumerate() {
            let Some(e) = arg.as_expression() else {
                // J105-FM2b (FM1 spec 5.5): `f(...arguments)` passes them as they came.
                if let Argument::SpreadElement(spread) = arg
                    && (spread_call || spread_ok)
                    && self.is_arguments(&spread.argument)
                    && self.arguments_fn
                {
                    out.push(Py::atom(format!("*{}", self.args_now())));
                    continue;
                }
                if let Argument::SpreadElement(spread) = arg
                    && (spread_call || spread_ok)
                {
                    // ADLC B3 (#27), R2.14: `f(...xs)` iterates `xs` as JS does (`_js_spread_args`),
                    // in order with the other arguments; V8 words a null or undefined `xs` with the
                    // source text of the spread (as `callee_text` prints it) when it is the last
                    // argument, and without it otherwise.
                    // J105-PT6: a choice's call is worded here as anywhere (`call_inner`).
                    self.generator_call_ok =
                        matches!(strip(&spread.argument), Expression::CallExpression(_))
                            && !calls_a_choice(&spread.argument);
                    self.seal_next(&spread.argument, Seal::Use);
                    let value = self.expr(&spread.argument);
                    self.generator_call_ok = false;
                    // `a.splice(i, n, ...xs)` takes an array proven to be one.
                    if spread_list && !value.is_list {
                        self.refuse(spread.span, "spread of a value not proven an array");
                        return None;
                    }
                    let text =
                        callee_text(&spread.argument).map_or("None".to_string(), |t| py_str(&t));
                    let last = if i + 1 == args.len() { "True" } else { "False" };
                    out.push(Py::atom(format!(
                        "*_js_spread_args({}, {text}, {last})",
                        value.code
                    )));
                    continue;
                }
                self.refuse(arg.span(), "spread argument");
                return None;
            };
            if callback == Some(i) {
                // J105-FM3: a `thisArg` reaches a function that reads `this` (an arrow ignores it).
                let this = self.callback_this.take();
                let with_this = |code: String| match &this {
                    Some(t) => format!("_js_with_this({code}, {t})"),
                    None => code,
                };
                // J105-OC1: an instance's own method of the name is given the value itself (`slot_raw`),
                // the builtin the value checked to be a function.
                if slot_class && !function_literal(e) {
                    let known = matches!(strip(e), Expression::Identifier(id)
                        if !self.is_scoped(id.name.as_str())
                            && (self.sigs.contains_key(id.name.as_str())
                                || self.names_global(id.name.as_str())
                                    && dictionary::active().callback_row(id.name.as_str()).is_some()));
                    let value = self.expr(e);
                    if value.code == "None" && !matches!(strip(e), Expression::NullLiteral(_)) {
                        return None;
                    }
                    slot_raw = Some(value.code.clone());
                    if !known {
                        out.push(Py::atom(with_this(if self.callback_sort {
                            format!("_js_callback_member({}, True)", value.code)
                        } else {
                            format!("_js_callback({})", value.code)
                        })));
                        continue;
                    }
                }
                match strip(e) {
                    Expression::ArrowFunctionExpression(a) => {
                        self.sync_slot = self.slot_sync;
                        self.slot_kept = slot_kept;
                        let value = self.callback(a);
                        self.slot_kept = false;
                        self.sync_slot = false;
                        out.push(value);
                    }
                    // J105-FM2 (FM1 spec 3.4): a function expression is the loose nested `def`
                    // a block-bodied arrow is (`function_value`); it reads no `this`, so the
                    // `thisArg` a callback method passes is not observed.
                    Expression::FunctionExpression(f) => {
                        self.sync_slot = self.slot_sync;
                        let value = self.function_value(f);
                        self.sync_slot = false;
                        if this.is_some() && value.code != "None" {
                            out.push(Py::atom(with_this(value.code)));
                        } else {
                            out.push(value);
                        }
                    }
                    // J88-2: a module function by name (`rows.map(dumpsLine)`): called with as
                    // many of the callback's arguments as it declares parameters, as JS binds
                    // them (the rest JS passes are ignored by a function that declares none).
                    Expression::Identifier(id)
                        if !self.is_scoped(id.name.as_str())
                            && self.sigs.contains_key(id.name.as_str())
                            && !self.generator_fns.contains(id.name.as_str()) =>
                    {
                        // J105-FM2b: one that reads `arguments` is passed every argument.
                        let n = if self.sigs[id.name.as_str()].arguments {
                            0
                        } else {
                            self.sigs[id.name.as_str()].params.len()
                        };
                        let callee = self.resolve(id.name.as_str(), id.span);
                        let args: Vec<String> =
                            (0..n).map(|k| format!("_js_a{k}=_JS_UNDEFINED")).collect();
                        let pass: Vec<String> = (0..n).map(|k| format!("_js_a{k}")).collect();
                        // DR-T13F1: a rest parameter takes every argument the slot passes beyond
                        // the declared ones.
                        let rest = self.sigs[id.name.as_str()].rest
                            || self.sigs[id.name.as_str()].arguments;
                        let mut params = args;
                        let mut pass = pass;
                        if let Some(t) = this.as_ref().filter(|_| self.sigs[id.name.as_str()].this)
                        {
                            pass.push(format!("_js_this={t}"));
                        }
                        if rest {
                            params.push("*_js_rest".to_string());
                            pass.push("*_js_rest".to_string());
                        } else {
                            params.push("*_".to_string());
                        }
                        out.push(Py::new(
                            format!(
                                "lambda {}: {}({})",
                                params.join(", "),
                                callee.code,
                                pass.join(", ")
                            ),
                            LAMBDA,
                        ));
                    }
                    // ADLC B3 (#27): a one-argument `Math` function by name (`xs.map(Math.abs)`):
                    // called with the callback's first argument, the rest ignored as JS's
                    // `Math.abs` ignores them.
                    Expression::StaticMemberExpression(m)
                        if matches!(strip(&m.object), Expression::Identifier(o) if o.name == "Math")
                            && self.names_global("Math")
                            // J105-LMF1: a host's row in the core row's place answers, or refuses, too.
                            && let Some(row) = dictionary::active()
                                .rows_of(&format!("Math.{}", m.property.name))
                                .find(|row| {
                                    matches!(
                                        row.guard.position(),
                                        None | Some(dictionary::Position::Call)
                                    ) && !row.guard.typed()
                                })
                                .filter(|row| {
                                    row.status == Status::Refuse || row.min_max() == (1, 1)
                                }) =>
                    {
                        let name = format!("Math.{}", m.property.name);
                        out.push(self.builtin_callback(row, &name, m.span)?);
                    }
                    // J105-FM2 row 3 (FM1 spec 3.4): a builtin function by name (`xs.map(String)`,
                    // `xs.map(parseInt)`), called with as many of the callback's arguments as the
                    // builtin takes, as JS passes them (`parseInt` reads the index as its radix:
                    // `1,NaN,NaN`). J105-LM1b (M26): the phrase's row says so (`as_callback`).
                    Expression::Identifier(id)
                        if self.names_global(id.name.as_str())
                            && let Some(row) =
                                dictionary::active().callback_row(id.name.as_str()) =>
                    {
                        out.push(self.builtin_callback(row, id.name.as_str(), id.span)?);
                    }
                    // J105-OC1: the same builtin read off the global object (`xs.map(globalThis.String)`), which
                    // the program cannot have changed: a write to `globalThis` stops loudly.
                    Expression::StaticMemberExpression(m)
                        if !m.optional
                            && matches!(strip(&m.object), Expression::Identifier(o)
                                if o.name == "globalThis")
                            && self.names_global("globalThis")
                            && let Some(row) =
                                dictionary::active().callback_row(m.property.name.as_str()) =>
                    {
                        out.push(self.builtin_callback(row, m.property.name.as_str(), m.span)?);
                    }
                    // J105-FM2 row 3 (FM1 spec 3.4): a function value by name (a parameter, a local,
                    // a module binding that holds one): handed over as it is, cut to the arguments
                    // it declares (`_js_callback`, `_js_loosen`); a value that is not a
                    // function is a loud stop, not Python's own TypeError.
                    Expression::Identifier(id)
                        if (self.is_scoped(id.name.as_str())
                            || self.self_name(id.name.as_str()).is_some()
                            || self.globals.contains_key(id.name.as_str()))
                            && !self.generator_fns.contains(id.name.as_str()) =>
                    {
                        let value = self.expr(e);
                        out.push(Py::atom(format!("_js_callback({})", with_this(value.code))));
                    }
                    // J105-FM4 (FM1 spec 7.1): any other builtin with a value row by name
                    // (`xs.map(encodeURIComponent)`): its value object, which takes the arguments
                    // its JS function declares (`_JsBuiltin`); a class is a loud stop.
                    Expression::Identifier(id)
                        if self
                            .builtin_named(id.name.as_str(), id.span.start)
                            .is_some() =>
                    {
                        let value = self.expr(e);
                        if value.code == "None" {
                            return None;
                        }
                        out.push(Py::atom(format!("_js_callback({})", value.code)));
                    }
                    // J105-GF6: any other builtin static whose function has a value row (`xs.map(Math.max)`,
                    // `xs.reduce(Math.hypot)`, `xs.map(Number.parseFloat)`): the same value object.
                    Expression::StaticMemberExpression(m)
                        if !m.optional
                            && matches!(strip(&m.object), Expression::Identifier(o)
                            if self.names_global(o.name.as_str())
                                && dictionary::active()
                                    .rows_of(&format!("{}.{}", o.name, m.property.name))
                                    .any(|row| {
                                        row.returns == Some(dictionary::Returns::Function)
                                            && row.guard.position()
                                                == Some(dictionary::Position::Value)
                                    })) =>
                    {
                        let value = self.expr(e);
                        if value.code == "None" {
                            return None;
                        }
                        out.push(Py::atom(format!("_js_callback({})", value.code)));
                    }
                    // J105-FM3: a call's answer (`xs.map(f.bind(t))`), checked as a function value.
                    Expression::CallExpression(_) => {
                        let value = self.expr(e);
                        if value.code == "None" {
                            return None;
                        }
                        out.push(Py::atom(format!("_js_callback({})", with_this(value.code))));
                    }
                    // J105-FM2b row 5 (FM1 spec 3.4, 6.1): a member read as a callback
                    // (`keys.sort(options.sort)`, `.sort(ctx.sortMapEntries)`): the property's value,
                    // read where JS reads it (a method of a proven receiver stays refused by the
                    // read); a function value of the subset reads no `this`. `undefined` is the
                    // default order in a `sort` slot; anything else not a function is a loud stop.
                    Expression::StaticMemberExpression(m)
                        if !m.optional
                            && !matches!(strip(&m.object), Expression::Super(_))
                            && !matches!(strip(&m.object), Expression::Identifier(o)
                                if !self.is_scoped(o.name.as_str())
                                    && !self.globals.contains_key(o.name.as_str())) =>
                    {
                        let value = self.expr(e);
                        let sort = if self.callback_sort { "True" } else { "False" };
                        out.push(Py::atom(format!(
                            "_js_callback_member({}, {sort})",
                            with_this(value.code)
                        )));
                    }
                    other => {
                        self.refuse(
                            other.span(),
                            "callback that is not an inline arrow function",
                        );
                        return None;
                    }
                }
            } else if exit_from.is_some_and(|from| i >= from) {
                self.exit_walrus = walrus;
                out.push(self.exit_expr(e));
                self.exit_walrus = false;
            } else {
                out.push(self.expr(e));
            }
        }
        self.slot_raw = slot_raw;
        Some(out)
    }

    /// J87: a direct call of a module function: its typed body when every guarded parameter's
    /// argument is proven, else its guarded entry (which the call makes it need). The result
    /// carries what the body (or both bodies) proved of its returns.
    /// J105-G1CXe: the callee of `name(...)`, `name` a value: where it may be a class, a function that
    /// throws Node's TypeError in its place (once the arguments are evaluated, as in JS): a class
    /// is a Python callable that would construct.
    fn callable(&self, name: &str, callee: Py, c: &CallExpression<'_>) -> String {
        let calls = self.ctx.class_calls.get(&self.ctx.path);
        if self.adapter_fns.contains(name) && !self.is_scoped(name)
            || !calls.is_some_and(|calls| calls.contains(&c.span.start))
        {
            return callee.code;
        }
        let f = callee.at(ATOM);
        // A builtin error is a Python class too, and `Error('m')` needs no `new`: of those only
        // `Error` declares `_js_own_methods` itself, as every compiled class does.
        let builtin = format!("{f} is _JS_ERROR_CLASS or \"_js_own_methods\" not in {f}.__dict__");
        // The class is bound before the arguments run: one of them may write the name.
        let throws = format!("lambda *_, _js_c={f}: _js_ob_reflect_apply(_js_c, None, [])");
        format!("({f} if not isinstance({f}, type) or {builtin} else {throws})")
    }

    /// J105-PT101: `e`, the operand of a spread in an array, of a for-of or of an array pattern: V8 says of a call
    /// there whose callee is no function that it `is not a function or its return value is not iterable`.
    pub(super) fn iterates(&mut self, e: &Expression<'_>) {
        if let Expression::CallExpression(c) = strip(e) {
            self.iterated.insert(c.span, Iterated::Helper);
        }
    }

    /// J105-PT104: `e`, the right side of a pattern that reads it from a name of its own.
    pub(super) fn iterates_held(&mut self, e: &Expression<'_>) {
        if let Expression::CallExpression(c) = strip(e) {
            self.iterated.insert(c.span, Iterated::Held);
        }
    }

    /// J105-PT104: `e`, the operand of a `for await`: V8 says `f(...) is not a function or its return value is not
    /// async iterable` there.
    pub(super) fn awaits_items(&mut self, e: &Expression<'_>) {
        if let Expression::CallExpression(c) = strip(e) {
            self.iterated.insert(c.span, Iterated::Awaited);
        }
    }

    /// J105-PT101: `text`, how V8 prints the callee of `c` when it is no function, as the runtime words it
    /// (`_js_not_fn`): marked `()` where the answer is iterated, and there V8 prints no `(...)` of a call in it;
    /// `(...)()async ` where a `for await` iterates it.
    pub(super) fn iterated_text(&self, c: &CallExpression<'_>, text: String) -> String {
        if self.yielded == Some(c.span) {
            return "yield* (intermediate value)".to_string();
        }
        match self.iterated.get(&c.span) {
            None => return text,
            Some(Iterated::Awaited) => return text + "(...)()async ",
            Some(_) => {}
        }
        let mut object = strip(&c.callee);
        while let Expression::StaticMemberExpression(m) = object {
            object = strip(&m.object);
        }
        let mut text = text.replace("(...)", "");
        if let Expression::NewExpression(n) = object
            && let Some(class) = callee_text(&n.callee)
        {
            text = text.replacen("(intermediate value)", &class, 1);
        }
        text + "()"
    }

    /// `callee_text` of the callee of `c`, or with `opt` else `callee_text_opt`, as `iterated_text` marks it.
    pub(super) fn called_text(&self, c: &CallExpression<'_>, opt: bool) -> Option<String> {
        callee_text(&c.callee)
            .or_else(|| callee_text_opt(&c.callee).filter(|_| opt))
            .map(|text| self.iterated_text(c, text))
    }

    /// J105-PT101: `callee(args)`, a direct call of a `def`. A spread argument passes as many as it holds: JS
    /// drops those past the last parameter and reads `undefined` for those missing (`_js_call_loose`).
    fn direct_call(callee: &str, args: &[String]) -> String {
        Self::spread_call(callee, args, "")
    }

    /// `direct_call`; `text`: `, ` and how V8 prints a callee that may be no function (`checked_callee`), or nothing.
    fn spread_call(callee: &str, args: &[String], text: &str) -> String {
        if !args.iter().any(|a| a.starts_with('*')) {
            return format!("{callee}({})", args.join(", "));
        }
        match args {
            [only] if only.starts_with("*_js_spread_args(") => {
                format!("_js_call_loose({callee}, {}{text})", &only[1..])
            }
            _ => format!("_js_call_loose({callee}, [{}]{text})", args.join(", ")),
        }
    }

    /// J105-PT104: `callee`, what `name(...)` calls, where nothing proves that it holds a function: V8 throws `name
    /// is not a function` once the arguments ran. A plain name is called as it is, at no cost: Python's own error
    /// at that call becomes V8's where the program catches it (`_js_cls_this_error`, by the module's `_JS_CALLED`).
    /// A spread call hands V8's text of the callee to `_js_call_loose` (the second answer, for `spread_call`).
    /// Tested before the call where Python's error does not say enough: an answer something but a helper iterates
    /// (`Iterated`), and one Python name that stands for two of JavaScript's.
    fn checked_callee(
        &mut self,
        name: &str,
        read: &str,
        callee: String,
        c: &CallExpression<'_>,
    ) -> (String, String) {
        let plain = String::new();
        if !self.is_scoped(name)
            && (self.adapter_fns.contains(name) || self.imported_from.contains_key(name))
        {
            return (callee, plain);
        }
        // `const f = () => ...`, its own local.
        let sites = (self.scope_of(name, c.span.start))
            .and_then(|at| self.scope_all_sites.get(at)?.get(name));
        if sites
            .and_then(|sites| DeclSite::resolve(sites, c.span.start))
            .is_some_and(|site| site.konst && site.def)
        {
            return (callee, plain);
        }
        let spread = |a: &Argument<'_>| matches!(a, Argument::SpreadElement(_));
        let text = py_str(&self.iterated_text(c, name.to_string()));
        let bare = held_name(read).is_some();
        let last = c.arguments.len().saturating_sub(1);
        // V8 passes a spread that is not the last argument through `Reflect.apply`, which says so.
        if bare && c.arguments.iter().take(last).any(spread) {
            let check = format!(
                "({callee} if callable({read}) else lambda *_, _js_c={read}: _js_ob_reflect_apply(_js_c, None, []))"
            );
            return (check, plain);
        }
        if c.arguments.last().is_some_and(spread) {
            return (callee, format!(", {text}"));
        }
        if !bare {
            let check = format!("(lambda *_, _js_f={callee}: _js_call_value(_js_f, {text}, *_))");
            return (check, plain);
        }
        let told = match self.iterated.get(&c.span) {
            None => self.yielded != Some(c.span) || callee == read,
            Some(by) => *by == Iterated::Helper && callee == read,
        };
        if told {
            let known = self.called_names.entry(read.to_string());
            if known.or_insert_with(|| name.to_string()) == name {
                return (callee, plain);
            }
        }
        let check =
            format!("({callee} if callable({read}) else lambda *_: _js_call_value(None, {text}))");
        (check, plain)
    }

    /// J105-PT101: `callee(args)`, a host's function called with a spread argument: those past its last parameter
    /// are cut, as JS drops them. Too few stay as they are: a default of the host's own fills them, or Python's
    /// arity error stops.
    pub(super) fn host_spread(
        callee: &str,
        takes: Option<Option<usize>>,
        args: &[String],
    ) -> String {
        let args = args.join(", ");
        match takes {
            Some(None) => format!("{callee}({args})"),
            Some(Some(takes)) => format!("{callee}(*[{args}][:{takes}])"),
            None => format!("{callee}(*[{args}][:_js_takes({callee})])"),
        }
    }

    /// J105-PT101: the call of a module function with a spread argument: `undefined` for each parameter its `def`
    /// needs and the arguments before the first spread do not fill, then cut to its parameters. A `def` that takes
    /// extra arguments cuts none.
    fn spread_module_call(callee: &str, sig: &Sig, args: &[String]) -> String {
        let given = args.iter().take_while(|a| !a.starts_with('*')).count();
        let needs = sig.required.saturating_sub(given);
        let passed = args.join(", ");
        if !sig.extra_ok {
            let pads = ", _JS_UNDEFINED".repeat(needs);
            return format!("{callee}(*[{passed}{pads}][:{}])", sig.params.len());
        }
        if sig.arguments || needs == 0 {
            return format!("{callee}({passed})");
        }
        let names: Vec<String> = (0..sig.required).map(|i| format!("_js_{i}")).collect();
        format!(
            "(lambda {}=_JS_UNDEFINED, *_js_r: {callee}({}, *_js_r))({passed})",
            names.join("=_JS_UNDEFINED, "),
            names.join(", ")
        )
    }

    fn module_call(&mut self, name: &str, sig: &Sig, c: &CallExpression<'_>) -> Py {
        self.spread_call = true;
        let Some(args) = self.args_py(&c.arguments, None, false) else {
            return Py::atom("None");
        };
        let mut codes: Vec<String> = args.iter().map(|a| a.code.clone()).collect();
        // ADLC B3 (#27), R2.14: after a spread, an argument's position is not its parameter's.
        let spread = codes.iter().any(|c| c.starts_with('*'));
        // J105-FM2 (CM1's arity finding): JS reads a missing argument as `undefined` and ignores
        // an extra one (evaluated all the same, in order); a `def` that has no default for it, or
        // no `*` parameter for them, is called with what JS's call means.
        if !spread {
            while codes.len() < sig.required {
                codes.push("_JS_UNDEFINED".to_string());
            }
            let declared = sig.params.len();
            if !sig.extra_ok && args.len() > declared {
                let extra = codes.split_off(declared);
                if !args[declared..].iter().all(|a| a.pure) {
                    codes.push(format!("*({},)[:0]", extra.join(", ")));
                }
            }
        }
        let proven = !spread
            && sig.params.iter().enumerate().all(|(i, need)| match need {
                None => true,
                Some(need) => args.get(i).is_some_and(|a| a.fact().covers(need)),
            });
        let ret = |typed: bool| Key::Ret {
            name: name.to_string(),
            typed,
        };
        if self.ctx.rebound.contains(&sig.py) {
            // G8-2: the name, read at call time, and nothing proven of its answer (a `None` fact
            // is the fixpoint's optimistic top, so the atom carries no fact at all).
            if sig.typed() {
                self.observed.wrapped.insert(name.to_string());
            }
            return Py::atom(if spread {
                Self::spread_module_call(&sig.py, sig, &codes)
            } else {
                format!("{}({})", sig.py, codes.join(", "))
            });
        }
        let (callee, fact) = if !sig.typed() {
            (sig.py.clone(), self.lookup(&ret(false)))
        } else if proven {
            let callee = if self.is_wrapped(name) {
                sig.typed_py.clone()
            } else {
                sig.py.clone()
            };
            let fact = self.lookup(&ret(true));
            // J105-FX2 row 3: the typed twin's answer, which a body a Python caller runs hands
            // on int-when-exact when it returns it (`ret_out`), as the guarded entry does.
            if !self.typed
                && callee == sig.typed_py
                && fact.as_ref().is_some_and(|f| {
                    !f.top
                        && !f.int_
                        && !f.is_canon()
                        && (f.num || sig.declared_number && !f.str_ && !f.bool_ && !f.list)
                })
            {
                let code = format!("{callee}({})", codes.join(", "));
                self.twin_float_calls.insert(code);
            }
            (callee, fact)
        } else {
            self.observed.wrapped.insert(name.to_string());
            let typed = self.lookup(&ret(true));
            let untyped = self.lookup(&ret(false));
            let fact = match (typed, untyped) {
                (Some(a), Some(b)) => Some(a.meet(&b)),
                (Some(only), None) | (None, Some(only)) => Some(only),
                (None, None) => None,
            };
            (sig.py.clone(), fact)
        };
        // J87-3: what the call proves is what every return of the body proved (the fixpoint's
        // return facts); the `: boolean` annotation the J85 rule trusted is not proof.
        let call = if spread {
            Self::spread_module_call(&callee, sig, &codes)
        } else {
            format!("{callee}({})", codes.join(", "))
        };
        Py::atom(call).with_fact(fact.as_ref())
    }

    /// J103-UM4: how `m(...)` dispatches. The implementations that may answer it: on `this`, the
    /// class's own (or its base's) and its subclasses'; on a receiver TypeScript declares a
    /// NOMINAL class (J103-U5's `sync_receiver`), those classes' and their subclasses'; on any
    /// other receiver (an interface, a union, an alias, anything undeclared: TypeScript is
    /// structural, so any class with such a method may stand there) every class of the call and of
    /// the adapter rows that declares `name` as a method outside calls may reach (not `private`).
    pub(super) fn method_dispatch(&self, m: &StaticMemberExpression<'_>) -> Dispatch {
        let name = m.property.name.as_str();
        if !self.ctx.kept_methods.iter().any(|(_, n)| n == name) {
            return Dispatch::Plain;
        }
        if let Expression::Identifier(ns) = strip(&m.object)
            && !self.is_scoped(ns.name.as_str())
            && self.namespaces.contains_key(ns.name.as_str())
        {
            return Dispatch::Plain;
        }
        let declares = |key: &str| {
            self.ctx
                .class_infos
                .get(key)
                .is_some_and(|i| i.async_methods.contains(name) || i.sync_methods.contains(name))
        };
        let mut by_name = false;
        let roots: Vec<String> = if self.class_this(&m.object) {
            match &self.cur_class {
                Some(key) => vec![key.clone()],
                None => return Dispatch::Plain,
            }
        } else {
            match self.decl_of(&m.object).classes {
                Some(classes)
                    if !classes.is_empty()
                        && classes
                            .iter()
                            .all(|k| self.ctx.class_infos.get(k).is_some_and(|i| i.nominal)) =>
                {
                    classes.into_iter().collect()
                }
                _ => {
                    by_name = true;
                    self.ctx
                        .class_infos
                        .iter()
                        .filter(|(k, i)| declares(k) && !i.private_methods.contains(name))
                        .map(|(k, _)| k.clone())
                        .collect()
                }
            }
        };
        // Every subclass of a root, by base name, directly or not.
        let mut candidates: BTreeSet<String> = roots.into_iter().collect();
        loop {
            let before = candidates.len();
            let names: BTreeSet<String> = candidates
                .iter()
                .filter_map(|k| k.rsplit('#').next().map(str::to_string))
                .collect();
            for (key, info) in &self.ctx.class_infos {
                if info.base.as_ref().is_some_and(|b| names.contains(b)) {
                    candidates.insert(key.clone());
                }
            }
            if candidates.len() == before {
                break;
            }
        }
        // Each candidate answers with its own method, else its nearest base's that declares it.
        let mut implementations: BTreeSet<String> = BTreeSet::new();
        for key in &candidates {
            let mut at = vec![key.clone()];
            let mut seen: HashSet<String> = HashSet::new();
            while let Some(k) = at.pop() {
                if !seen.insert(k.clone()) {
                    continue;
                }
                if declares(&k) {
                    implementations.insert(k);
                    continue;
                }
                if let Some(base) = self.ctx.class_infos.get(&k).and_then(|i| i.base.clone()) {
                    at.extend(
                        self.ctx
                            .class_infos
                            .keys()
                            .filter(|o| o.rsplit('#').next() == Some(base.as_str()))
                            .cloned(),
                    );
                }
            }
        }
        // An adapter class row's methods count whether or not its module could be read (a kept
        // row's class too): on a receiver of no declared type, by the names its row lists.
        if !self.class_this(&m.object) && by_name {
            for row in &self.ctx.adapters.rows {
                if let AdapterKind::Class(methods) | AdapterKind::ImportedClass(methods) = &row.kind
                    && methods.iter().any(|x| x == name)
                {
                    implementations.insert(format!(
                        "{}#{}",
                        row.module.as_deref().unwrap_or(""),
                        row.name
                    ));
                }
            }
            implementations.extend(
                self.ctx
                    .kept_methods
                    .iter()
                    .filter(|(_, n)| n == name)
                    .map(|(k, _)| k.clone()),
            );
        }
        let kept = |k: &String| {
            self.ctx
                .kept_methods
                .contains(&(k.clone(), name.to_string()))
        };
        let others: Vec<&String> = implementations.iter().filter(|k| !kept(k)).collect();
        if others.len() == implementations.len() {
            return Dispatch::Plain;
        }
        if others.is_empty() {
            return Dispatch::Kept;
        }
        let adapter = others.iter().any(|k| {
            let module = k.rsplit_once('#').map_or("", |(m, _)| m);
            !self.ctx.modules.contains_key(module)
        });
        Dispatch::Mixed(if adapter {
            format!(
                "call of method .{name} that an adapter class answers with no async_kept row while another class keeps it (its Python method is a def: give it the row, and an async def in the adapter module)"
            )
        } else {
            format!(
                "call of async method .{name} that some classes keep and others do not (any of them may be the receiver here: give every implementation an async_kept row, or none)"
            )
        })
    }

    /// J103-UM4: `m` reads a held field (`ModuleCtx::held_fields`): allowed on `this` in a kept
    /// method of a class that holds it, refused anywhere else.
    pub(super) fn held_read(&mut self, m: &StaticMemberExpression<'_>) -> Option<Py> {
        let holders = self.ctx.held_fields.get(m.property.name.as_str())?;
        let ok = self.in_kept_method
            && matches!(strip(&m.object), Expression::ThisExpression(_))
            && self.cur_class.as_ref().is_some_and(|k| holders.contains(k));
        if ok {
            None
        } else {
            Some(self.refuse(m.span, HELD_FIELD_REFUSAL))
        }
    }

    /// J103-UM4: the Python name of the method `name` of the class being lowered: a kept method
    /// declared `private` is `_js_kept_<name>` (no Python public name becomes async).
    pub(super) fn method_py(&self, name: &str) -> String {
        match &self.cur_class {
            Some(key)
                if self
                    .ctx
                    .private_kept
                    .contains(&(key.clone(), name.to_string()))
                    || self
                        .ctx
                        .public_kept
                        .contains_key(&(key.clone(), name.to_string())) =>
            {
                kept_py_name(name)
            }
            _ => name.to_string(),
        }
    }

    /// J103-UX3 (M2): calling `callee` calls a value the compiler does not know the function of:
    /// a Promise-callable binding, any other local or parameter, a field (a member no class
    /// declares as a method), an element, the answer of another call. A module function, an
    /// import, an adapter or a class's method is not one.
    pub(super) fn calls_a_value(&self, callee: &Expression<'_>) -> bool {
        match strip(callee) {
            Expression::Identifier(id) => {
                let name = id.name.as_str();
                self.is_async_local(id)
                    || (self.is_scoped(name) && !self.holds(&self.kept_locals, id))
            }
            Expression::StaticMemberExpression(m) => {
                if let Expression::Identifier(ns) = strip(&m.object)
                    && !self.is_scoped(ns.name.as_str())
                    && self.namespaces.contains_key(ns.name.as_str())
                {
                    return false;
                }
                !self.ctx.class_methods.contains(m.property.name.as_str())
            }
            Expression::Super(_) => false,
            _ => true,
        }
    }

    /// ADLC B3 (#27), R2.6: the optional call `callee?.(args)` inside its chain's `_js_opt_then`
    /// lambda (`chain_general`), where the lambda's parameter stands for the callee's value, which
    /// is neither null nor undefined: it is called when it is a function, else Node's
    /// `<text> is not a function` (V8's text, `?.` included, as `callee_text_opt` renders it).
    fn optional_call(&mut self, c: &CallExpression<'_>) -> Py {
        let Some(name) = self.substituted(&c.callee) else {
            return self.refuse(c.span, "optional call");
        };
        if self.is_promise_binding(&c.callee) {
            return self.refuse(c.span, "optional call of a Promise-returning function");
        }
        // A method read as a value (`xs.join?.(",")`) is no property: it stays refused.
        let method = match strip(&c.callee) {
            Expression::StaticMemberExpression(m) => Some((&m.object, m.property.name.as_str())),
            Expression::ComputedMemberExpression(m) => match strip(&m.expression) {
                Expression::StringLiteral(key) => key.value.as_str().map(|k| (&m.object, k)),
                _ => None,
            },
            _ => None,
        };
        if let Some((object, name)) = method
            && self.is_method_name(object, name)
            && !self.declared_data(object, name)
            && self.method_value_refused(object, name)
        {
            let construct = method_as_value(name);
            return self.refuse(c.span, construct);
        }
        let Some(text) = callee_text_opt(&c.callee) else {
            return self.refuse(
                c.span,
                "a call whose callee V8 words differently in `is not a function`",
            );
        };
        self.spread_call = true;
        let Some(args) = self.args(&c.arguments, None, false) else {
            return Py::atom("None");
        };
        let mut all = vec![name, py_str(&text)];
        all.extend(args);
        Py::atom(format!("_js_call_value({})", all.join(", ")))
    }

    /// J105-FX4: `xs.reduce(cb, init)` / `reduceRight`, `cb` an inline arrow whose answer may be an
    /// integral float (`(a, b) => a + b`): the call's answer int-when-exact (`_js_double_out(...)`),
    /// once, where its accumulator stays the native float the arrow answers, so `_js_add`'s
    /// float+float fast path keeps every step (the wrap of each step would hand it an int and a
    /// float instead). J105-LM9b (M16): a `.reduce` whose row is not the core's keeps the wrap of
    /// each step; `reduceRight` has no row (a compiled class may declare the name).
    pub(super) fn call(&mut self, c: &CallExpression<'_>) -> Py {
        if let Some(called) = self.string_call(c) {
            return called;
        }
        // J105-AS2: the arrows a timer global of package mode is handed.
        if self.ctx.promise_model
            && let Expression::Identifier(id) = strip(&c.callee)
            && pm_timer_global(id.name.as_str()).is_some()
            && self.names_global(id.name.as_str())
        {
            for arg in &c.arguments {
                if let Some(Expression::ArrowFunctionExpression(a)) = arg.as_expression().map(strip)
                {
                    self.timer_args.insert(a.span);
                }
            }
        }
        let reduce_cb = match strip(&c.callee) {
            Expression::StaticMemberExpression(m)
                if m.property.name == "reduceRight"
                    || m.property.name == "reduce"
                        && rows::core_only(".reduce")
                        && dictionary::active()
                            .method("reduce")
                            .is_some_and(|row| row.id == "method.reduce") =>
            {
                match c
                    .arguments
                    .first()
                    .and_then(Argument::as_expression)
                    .map(strip)
                {
                    Some(Expression::ArrowFunctionExpression(a))
                        if !matches!(a.body, ArrowFunctionBody::FunctionBody(_)) =>
                    {
                        Some(a.span)
                    }
                    _ => None,
                }
            }
            _ => None,
        };
        let Some(span) = reduce_cb else {
            let since = self.fact_seq;
            let value = self.call_inner(c);
            let value = self.regex_direct(c, value, since); // J105-PT98
            let value = self.decimal_number(c, value); // J105-PT103
            return self.taken_element(c, value); // J105-PT103
        };
        let outer = self.reduce_cb.replace((span, false));
        let value = self.call_inner(c);
        let float = std::mem::replace(&mut self.reduce_cb, outer).is_some_and(|(_, f)| f);
        if !float || value.top || value.code == "None" {
            return value;
        }
        Py {
            code: format!("_js_double_out({})", value.code),
            prec: ATOM,
            ..value
        }
    }

    pub(super) fn call_inner(&mut self, c: &CallExpression<'_>) -> Py {
        // J105-SY1 (rows 3-4): `o.#m(...)` / `o.#f(...)`.
        if let Expression::PrivateFieldExpression(p) = strip(&c.callee) {
            return self.private_call(c, p);
        }
        // J87: the call is a whole expression statement (its value is discarded).
        let as_statement = std::mem::take(&mut self.statement_call);
        let generator_ok = std::mem::take(&mut self.generator_call_ok);
        // J105-SY1 (row 5): a generator method's object is iterated where it is made, as a
        // generator function's is (a JS `break` closes it; a Python one leaves it open).
        // J105-SYX (M3): decided by the receiver at run time, not by the name: a call of a name
        // some class declares `*name()` for answers as it does unless the value it answers is a
        // generator (`_js_no_generator`), so `m.entries()` of a Map stays exact. A call whose
        // value is discarded makes nothing run, in JS as in Python.
        if !generator_ok
            && !as_statement
            && let Expression::StaticMemberExpression(m) = strip(&c.callee)
            && self
                .ctx
                .generator_methods
                .contains(m.property.name.as_str())
        {
            let text = self.text(strip(&c.callee).span()).to_string();
            let name = m.property.name.to_string();
            self.gen_notes.methods.insert(name);
            self.generator_call_ok = true;
            let inner = self.call_inner(c);
            if inner.code == "None" {
                return inner;
            }
            return Py::atom(format!(
                "_js_no_generator({}, {})",
                inner.code,
                py_str(&text)
            ));
        }
        if as_statement {
            self.rows.statements.insert(c.span.start);
        }
        if c.optional {
            return self.optional_call(c);
        }
        // J105-PT94: a declared method of an adapter class.
        if let Some(called) = self.host_call(c, generator_ok, as_statement) {
            return called;
        }
        // J105-LM3 (M09): a dotted path's row (`process.stdout.write(chunk)` as a whole statement, J105-NGX) is
        // asked before every arm that reads the called name alone (a compiled class's own `write`, say).
        if let Expression::StaticMemberExpression(m) = strip(&c.callee)
            && !m.optional
            && let Some(ns) = self.path_namespace(&m.object, m.property.name.as_str())
        {
            let call = rows::RowCall {
                phrase: rows::Phrase::Static(&ns, m.property.name.as_str()),
                position: self.call_position(c.span),
                receiver: None,
                args: &c.arguments,
                span: c.span,
                callee: None,
            };
            if let rows::Pick::Done(py) = self.pick(&call) {
                return self.alias_of_path(&m.object, py);
            }
        }
        if let Some(lowered) = self.arguments_call(c) {
            return lowered;
        }
        // J103-U4: the `super(...)` an Error subclass's constructor opens with is its base's
        // `__init__`; `this` is not bound while its arguments are evaluated.
        if let Expression::Super(_) = &c.callee {
            let Some(base) = self.super_base.take() else {
                return self.refuse(
                    c.span,
                    "super(...) anywhere but as the first statement of a constructor",
                );
            };
            let saved = std::mem::replace(&mut self.before_super, true);
            let lowered = self.args_py(&c.arguments, None, false);
            self.before_super = saved;
            let Some(lowered) = lowered else {
                return Py::atom("None");
            };
            let mut args = vec!["self".to_string()];
            args.extend(lowered.iter().map(|a| a.code.clone()));
            return Py::atom(format!("{base}.__init__({})", args.join(", ")));
        }
        // J103-UM4: a held field called anywhere but in its class's kept methods; a method some
        // implementations of which are kept and others not.
        if let Expression::StaticMemberExpression(m) = strip(&c.callee) {
            if let Some(refused) = self.held_read(m) {
                return refused;
            }
            if let Dispatch::Mixed(construct) = self.method_dispatch(m) {
                return self.refuse(c.span, construct);
            }
        }
        self.allow_promise_props(&c.arguments);
        // J103-UM3: the arguments a registration adapter takes as host callbacks.
        if let Some(params) = self.callback_params_of(&c.callee) {
            self.callback_args(&params, &c.arguments);
        }
        // J103-C1: an async call is the operand of `await`, or (J105-PT2) what an erased async
        // function returns, nowhere else. J105-AS1: in package
        // mode it answers a promise, a value like any other.
        if !self.ctx.promise_model
            && self.awaited_call != Some(c.span)
            && self.is_async_callee(&c.callee)
        {
            if self.is_kept_callee(&c.callee) {
                // J103-UM2: in a kept function, a kept call whose promise is combined, chained or
                // held in a const: an eager task, started at the call as JS starts it.
                if self.in_kept() && self.promise_slots.contains(&c.span) {
                    self.note_concurrent();
                    self.note_kept_edge(&c.callee);
                    let saved = self.awaited_call.replace(c.span);
                    let value = self.call(c);
                    self.awaited_call = saved;
                    return Py::atom(format!("_js_start({})", value.code));
                }
                // J103-UM1: a kept function's call held, returned or made from sync code.
                return self.refuse(c.span, KEPT_UNAWAITED_REFUSAL);
            }
            if let Some(answer) = self.tail_call(c) {
                return answer;
            }
            return self.refuse(c.span, "async call anywhere but as the operand of await");
        }
        // J105-AS1: `Promise(...)` called without `new`: V8's TypeError, after its arguments.
        if self.ctx.promise_model
            && matches!(strip(&c.callee), Expression::Identifier(id)
                if id.name == "Promise" && self.names_global("Promise"))
        {
            self.pm_used = true;
            let Some(args) = self.args(&c.arguments, None, false) else {
                return Py::atom("None");
            };
            return Py::atom(format!("_js_p_no_new({})", args.join(", ")));
        }
        if let Expression::Identifier(id) = strip(&c.callee)
            && !self.is_scoped(id.name.as_str())
        {
            let kept = self.is_kept_callee(&c.callee);
            self.allow_promise_args(id.name.as_str(), &c.arguments, kept, None);
        }
        if let Expression::StaticMemberExpression(m) = strip(&c.callee) {
            let name = m.property.name.as_str();
            if matches!(strip(&m.object), Expression::Identifier(id) if id.name == "Promise" && self.names_global("Promise"))
            {
                // J105-AS1: package mode: the statics of `_async.py`.
                if self.ctx.promise_model {
                    return self.pm_static(c, name);
                }
                // J103-UM2: the combinators, in a kept function.
                if self.in_kept() && matches!(name, "all" | "allSettled" | "race" | "any") {
                    return self.combinator(c, name);
                }
                if let Some(value) = self.promise_resolve(c, name) {
                    return value;
                }
                let construct = self.keep_hint(PROMISE_REFUSAL);
                return self.refuse(c.span, construct);
            }
            // J105-AS1: package mode: `.then` / `.catch` / `.finally` on any receiver, a promise's
            // own method or the receiver's member (a user thenable), decided at run time.
            if self.ctx.promise_model
                && matches!(name, "then" | "catch" | "finally")
                && !c.optional
                && !m.optional
            {
                return self.pm_method(c, m, name);
            }
            // J103-UM2: a promise of a kept function, chained.
            if matches!(name, "then" | "catch" | "finally")
                && self.in_kept()
                && self.is_promise_expr(&m.object)
            {
                return self.promise_method(c, m, name);
            }
            if matches!(name, "then" | "catch" | "finally")
                && !self.ctx.class_methods.contains(name)
            {
                let construct = self.keep_hint(&format!(
                    "promise method .{name} (await the async call instead)"
                ));
                return self.refuse(c.span, construct);
            }
        }
        if let Some(filled) = self.array_filled(c) {
            return filled;
        }
        if let Some(own) = self.has_own_property_call(c) {
            return own;
        }
        if !c.optional
            && let Some(holey) = self.array_holey(&c.callee, &c.arguments, Position::Call, c.span)
        {
            return self.alias_of_callee(&c.callee, holey);
        }
        match strip(&c.callee) {
            Expression::Identifier(id) => {
                let name = id.name.as_str();
                // J89-4a: a generator's object iterated where it is made is Python's own (a JS `break`
                // closes it; a Python one leaves it open to be iterated again).
                // GY1: held anywhere else, its function answers a generator object (`gen_wrap`), as one
                // read as a value does: in this module, or in the one that declares it.
                if !generator_ok
                    && !as_statement
                    && !self.is_scoped(name)
                    && self.generator_fns.contains(name)
                {
                    match self.imported_from.get(name) {
                        Some(of) => drop(self.gen_notes.functions.insert(of.clone())),
                        None => drop(self.observed.fn_values.insert(name.to_string())),
                    }
                }
                // J91-2 (#341): `parseInt(<hash chain>.slice(0, N), 16)`, the hash chain J90-P2's
                // (`createHash(alg).update(x, 'utf8').digest('hex')`) and N a whole literal in
                // `[1, 13]`: `hash_hex_int(alg, x, N)`, the int of the digest's first N hex digits
                // (below 16**13 = 2**52, an index). `x` is evaluated first and nothing else can
                // throw before the hash reads it, as in JS.
                if name == "parseInt"
                    && self.names_global(name)
                    && let Some((alg, data, digits)) = self.hash_int_chain(c)
                {
                    let host = self.host_row("hash_hex_int");
                    let value = self.expr(data);
                    return len_idx(returned(
                        Ret::Num,
                        format!("{host}({}, {}, {digits})", py_str(alg), value.code),
                    ));
                }
                // J105-MO1 (C02): an export of a `node:` builtin module, called: its row.
                if !self.is_scoped(name)
                    && let Some((module, export)) = self.node_imports.get(name).cloned()
                {
                    let call = rows::RowCall {
                        phrase: rows::Phrase::Node(&module, &export),
                        position: self.call_position(c.span),
                        receiver: None,
                        args: &c.arguments,
                        span: c.span,
                        callee: None,
                    };
                    return match self.pick(&call) {
                        rows::Pick::Done(py) => py,
                        rows::Pick::Base(_) | rows::Pick::None => {
                            let construct = format!(
                                "import of {export} from node:{module} (no dictionary row's guard holds here)"
                            );
                            self.refuse(c.span, construct)
                        }
                    };
                }
                if self.names_global(name)
                    && let Some(py) = self.global_call(name, c)
                {
                    return py;
                }
                if self.classes.contains_key(name) && !self.scopes.iter().any(|s| s.contains(name))
                {
                    return self.refuse(c.span, "calling a class without new");
                }
                if !self.is_scoped(name)
                    && let Some(sig) = self.sigs.get(name).cloned()
                {
                    self.note_early_read(name, id.span.start);
                    return self.module_call(name, &sig, c);
                }
                // J91-3 (#341): a direct call of a local function (`Seal::Call`).
                if self.is_scoped(name) {
                    self.seal = Some(Seal::Call);
                }
                let callee = self.resolve(name, id.span);
                // J88-2: an adapter function called with `...xs`.
                if self.adapter_fns.contains(name)
                    && !self.is_scoped(name)
                    && c.arguments
                        .iter()
                        .any(|a| matches!(a, Argument::SpreadElement(_)))
                {
                    let mut codes = Vec::new();
                    for (i, arg) in c.arguments.iter().enumerate() {
                        match arg {
                            Argument::SpreadElement(spread) => {
                                let value = self.spread_value(&spread.argument);
                                // J105-PT6: a declared array type is a claim: worded as in `args_py`.
                                let (text, last) = if value.is_list {
                                    (None, true)
                                } else {
                                    (callee_text(&spread.argument), i + 1 == c.arguments.len())
                                };
                                codes.push(format!(
                                    "*_js_spread_args({}, {}, {})",
                                    value.code,
                                    text.map_or("None".to_string(), |t| py_str(&t)),
                                    if last { "True" } else { "False" }
                                ));
                            }
                            other => {
                                let e = other.as_expression().expect("not a spread");
                                codes.push(self.expr(e).code);
                            }
                        }
                    }
                    let takes = self.host_arities.get(name).copied();
                    return Py::atom(Self::host_spread(&callee.code, takes, &codes));
                }
                self.spread_call = true;
                let Some(lowered) = self.args_py(&c.arguments, None, false) else {
                    return Py::atom("None");
                };
                let mut args: Vec<String> = lowered.iter().map(|a| a.code.clone()).collect();
                // J105-G1CXd: `objectCreate(proto)`, a promoted allocation site (rule P).
                let site = (self.ctx.path.clone(), c.span.start);
                if self.ctx.reflect.creates.contains(&site) {
                    args.push("{}".to_string());
                }
                let read = callee.code.clone();
                let callee = self.callable(name, callee, c);
                let (callee, text) = self.checked_callee(name, &read, callee, c);
                let callee = Py::atom(callee);
                let callee = self.in_register(id.span, callee).code;
                let called = Py::atom(Self::spread_call(&callee, &args, &text));
                // J91-3 (#341): an adapter whose row promises a `str` (`Contract::Str`): its answer.
                if self.str_fns.contains(name) && !self.is_scoped(name) {
                    return Py {
                        is_str: true,
                        ..called
                    };
                }
                // J94-3P: an adapter whose row promises a `bool` (`Contract::Bool`): its answer.
                if self.bool_fns.contains(name) && !self.is_scoped(name) {
                    return Py {
                        is_bool: true,
                        ..called
                    };
                }
                // J91-3 (#341): a function of another compiled module proves of its answer what
                // its returns proved there (`ModuleExports::rets`).
                match self
                    .imported_rets
                    .get(name)
                    .filter(|_| !self.is_scoped(name))
                {
                    Some(fact) => {
                        let fact = fact.clone();
                        called.with_fact(Some(&fact))
                    }
                    None => called,
                }
            }
            Expression::StaticMemberExpression(m) => {
                if m.optional && self.substituted(&m.object).is_none() {
                    return self.refuse(m.span, "optional chaining");
                }
                let method = m.property.name.as_str();
                if self.global_this_builtin(m)
                    && let Some(py) = self.global_call(method, c)
                {
                    return py;
                }
                // J105-SY2: `super.m(...)` in an instance member of a derived class: a method of
                // the base chain, called on `this` (Python's `super(C, self)` walks the same MRO
                // JS walks from the base's prototype); any other member is read, then called.
                if let Expression::Super(_) = &m.object
                    && let Some(class) = self.instance_super.clone()
                {
                    let known = self.class_ctx.as_ref().is_some_and(|ctx| {
                        ctx.methods.contains(method) && !ctx.bag.contains(method)
                    });
                    let inherited = self.cur_class.as_ref().is_some_and(|key| {
                        self.class_base_key(key)
                            .is_some_and(|base| self.chain_has_method(&base, method))
                    });
                    self.spread_call = true;
                    let Some(args) = self.args(&c.arguments, None, false) else {
                        return Py::atom("None");
                    };
                    if known && inherited {
                        let callee = format!("super({class}, self).{method}");
                        return Py::atom(Self::direct_call(&callee, &args));
                    }
                    let mut all = vec![
                        format!("_js_cls_super_get({class}, self, {})", py_str(method)),
                        py_str(&format!("(intermediate value).{method}")),
                    ];
                    all.extend(args);
                    return Py::atom(format!("_js_call_value({})", all.join(", ")));
                }
                // J105-SY2: `super.m(...)` in a static method of a derived class: a static method
                // of the base chain, called with the class as `this`; any other member is read
                // from the base, then called.
                if let Expression::Super(_) = &m.object
                    && let Some((class, takes_this)) = self.static_method_super.clone()
                {
                    // J105-OC8: a static accessor is given no `this`, so the base's method would get this class's.
                    if self.static_accessor {
                        return self.refuse(c.span, "super.m(...) in a static getter or setter");
                    }
                    // J105-OC3: one the base keeps apart, of any module's class. J105-OC10: a field or an accessor
                    // of a nearer class is read at run time.
                    let base = self.cur_class.as_ref();
                    let nearest = base
                        .and_then(|key| self.class_base_key(key))
                        .map(|base| self.static_callee_of(&base, method));
                    let known = self.base_static_method(method)
                        && !matches!(nearest, Some(StaticCallee::Value));
                    let apart = match &nearest {
                        Some(StaticCallee::Method(def)) if def != method => Some(def.clone()),
                        _ => None,
                    };
                    self.spread_call = true;
                    let Some(args) = self.args(&c.arguments, None, false) else {
                        return Py::atom("None");
                    };
                    // The base's method runs on this method's own `this`, a subclass too.
                    let on_this = |read: String| match takes_this {
                        true => format!(
                            "(lambda _js_f: _js_with_this(getattr(_js_f, \"func\", _js_f), _js_this))({read})"
                        ),
                        false => read,
                    };
                    if let Some(def) = apart.or(known.then(|| method.to_string())) {
                        let own = format!("super({class}, {class}).{def}");
                        // J105-PF1: `super` of a compiled subclass binds the method to it.
                        let callee = match takes_this {
                            true => format!(
                                "(super({class}, _js_this).{def} if _js_this is {class} or isinstance(_js_this, type) and issubclass(_js_this, {class}) else {})",
                                on_this(own)
                            ),
                            false => own,
                        };
                        return Py::atom(Self::direct_call(&callee, &args));
                    }
                    // J105-OC10: a field or an accessor is read of the base, as `super.x` is.
                    let read_of = (self.static_super.as_ref()).filter(|_| {
                        matches!(nearest, Some(StaticCallee::Value))
                            && (self.cur_class.as_ref())
                                .is_some_and(|key| self.base_static_value(key, method))
                    });
                    let mut read = match read_of {
                        Some(base) => format!("_js_get({base}, {})", py_str(method)),
                        None => format!("_js_cls_super_static({class}, {})", py_str(method)),
                    };
                    // A function-local class: whether its base keeps the method apart is asked where it runs.
                    if self
                        .cur_class
                        .as_ref()
                        .is_some_and(|key| !self.ctx.class_infos.contains_key(key))
                        && self.apart_static_name(method)
                    {
                        let def = apart_def(method);
                        read = format!(
                            "(super({class}, {class}).{def} if hasattr(super({class}, {class}), {}) else {read})",
                            py_str(&def)
                        );
                    }
                    let text = py_str(&format!("(intermediate value).{method}"));
                    let mut all = vec![on_this(read), text];
                    all.extend(args);
                    return Py::atom(format!("_js_call_value({})", all.join(", ")));
                }
                // J105-FM3 (FM1 spec 3.2): `f.call(t, ...)`, `f.apply(t, a)`, `f.bind(t, ...)` of
                // a function value (no compiled class declares a method of that name).
                // J105-RF2: `Reflect.apply(f, t, args)` is the dictionary's static row, not
                // `Function.prototype.apply` of a value named `Reflect`.
                let reflect_apply = method == "apply"
                    && matches!(strip(&m.object), Expression::Identifier(id)
                        if id.name == "Reflect" && self.is_host_global("Reflect"));
                if matches!(method, "call" | "apply" | "bind")
                    && !reflect_apply
                    && !self.class_this(&m.object)
                    && !matches!(strip(&m.object), Expression::Super(_))
                    && !self.is_class_method_name(method)
                {
                    return self.function_method(c, m, method);
                }
                // J86: `this.m(...)` calls a method the class declares, directly.
                if self.class_this(&m.object) {
                    let declared = self
                        .class_ctx
                        .as_ref()
                        .is_some_and(|class| class.methods.contains(method));
                    // J88-2: `this.f(...)` where `f` is a FIELD holding a function (a clock the
                    // constructor was given). J105-FMX (B2): JS passes `this`, and since FM3 a
                    // compiled function may read it, so the call is `_js_call_member`'s (the
                    // instance its `this`, JS's arity), as the bag's below is.
                    let field = self
                        .class_ctx
                        .as_ref()
                        .is_some_and(|class| class.members.contains(method));
                    // J105-CM1 (C05, row 3): a member of the attribute bag (no declaration types
                    // it), or one that shadows a method of the same name: its value is read
                    // first (`undefined` before its assignment, the method while none shadows
                    // it), then called, or Node's `this.f is not a function`.
                    let bag = self.class_ctx.as_ref().is_some_and(|class| {
                        class.bag.contains(method) || class.shadow.contains(method)
                    });
                    // A held field (J103-UM4: a Promise-callable binding a kept method awaits) is
                    // the attribute called, as before: reading it as a value is refused at run
                    // time, and the host's callable reads no `this`.
                    if !bag && !declared && field && self.is_promise_binding(&c.callee) {
                        self.spread_call = true;
                        let Some(args) = self.args(&c.arguments, None, false) else {
                            return Py::atom("None");
                        };
                        return Py::atom(Self::direct_call(&format!("self.{method}"), &args));
                    }
                    let open = !declared
                        && !field
                        && bag_name_ok(method, false)
                        && self.class_ctx.as_ref().is_some_and(|class| class.open_base);
                    if bag || (!declared && field) || open {
                        self.spread_call = true;
                        let Some(args) = self.args(&c.arguments, None, false) else {
                            return Py::atom("None");
                        };
                        // A bag or shadowing member is read as its attribute (the method until
                        // shadowed, which `_js_get` refuses to read as a value).
                        return Py::atom(format!(
                            "_js_call_member(self, {}, {}, {}{})({})",
                            py_str(method),
                            py_str(&self.iterated_text(c, format!("this.{method}"))),
                            arg_count(&c.arguments),
                            if bag || open { ", getattr" } else { "" },
                            args.join(", ")
                        ));
                    }
                    if !declared {
                        let construct =
                            format!("this.{method}() for a method the class does not declare");
                        return self.refuse(c.span, construct);
                    }
                    self.spread_call = true;
                    let Some(args) = self.args(&c.arguments, None, false) else {
                        return Py::atom("None");
                    };
                    // J103-UM5: a kept public method of an exported class (a subclass may keep
                    // its own under either name): the receiver's class decides at the call.
                    if self.kept_by_private_name(method)
                        && self.cur_class.as_ref().is_some_and(|key| {
                            !self
                                .ctx
                                .private_kept
                                .contains(&(key.clone(), method.to_string()))
                        })
                        && self.is_kept_callee(&c.callee)
                    {
                        let mut all = vec!["self".to_string(), py_str(method)];
                        all.extend(args);
                        return Py::atom(format!("_js_invoke_kept({})", all.join(", ")));
                    }
                    let py = self.method_py(method);
                    return Py::atom(Self::direct_call(&format!("self.{py}"), &args));
                }
                // J88-2: `new Date(ms).toISOString()`.
                if method == "toISOString"
                    && c.arguments.is_empty()
                    && let Expression::NewExpression(n) = strip(&m.object)
                    && matches!(strip(&n.callee), Expression::Identifier(d) if d.name == "Date")
                    && self.names_global("Date")
                    && n.arguments.is_empty()
                    && rows::core_only("Date")
                    && let Some(now) = self.ask_static("Date", "now", (&[], Vec::new()), c.span)
                {
                    // J89-4a: `new Date().toISOString()` is the clock now: `new Date(Date.now())`. J105-LM3
                    // (M14): the fused phrase's clock is the `date.now` row's, a host's in its place included.
                    return returned(Ret::Str, format!("_js_date_to_iso({})", now.code));
                }
                if method == "toISOString"
                    && c.arguments.is_empty()
                    && let Expression::NewExpression(n) = strip(&m.object)
                    && matches!(strip(&n.callee), Expression::Identifier(d) if d.name == "Date")
                    && self.names_global("Date")
                    && n.arguments.len() == 1
                    && rows::core_only("Date")
                {
                    let Some(args) = self.args(&n.arguments, None, false) else {
                        return Py::atom("None");
                    };
                    return returned(Ret::Str, format!("_js_date_to_iso({})", args[0]));
                }
                // J93-3 (#316 G5): `new Date(ms).getUTC<Field>()` for the six calendar and clock
                // fields: `_js_date_utc(ms, "<Field>")`, the field of TimeClip(ms) or NaN.
                if let Some(part) = method.strip_prefix("getUTC")
                    && matches!(
                        part,
                        "FullYear"
                            | "Month"
                            | "Date"
                            | "Hours"
                            | "Minutes"
                            | "Seconds"
                            | "Milliseconds"
                    )
                    && c.arguments.is_empty()
                    && let Expression::NewExpression(n) = strip(&m.object)
                    && matches!(strip(&n.callee), Expression::Identifier(d) if d.name == "Date")
                    && self.names_global("Date")
                    && n.arguments.len() == 1
                    && rows::core_only("Date")
                    && rows::core_only(&format!(".{method}"))
                {
                    let Some(args) = self.args(&n.arguments, None, false) else {
                        return Py::atom("None");
                    };
                    return returned(
                        Ret::Num,
                        format!("_js_date_utc({}, {})", args[0], py_str(part)),
                    );
                }
                // J90-P2: `createHash('sha256' | 'sha1').update(x, 'utf8').digest('hex')` (the
                // node:crypto adapter): `hash_hex(alg, x)`, the three calls' checks and bytes at
                // once. The algorithm is a literal the adapter takes, so no call can throw before
                // `x` is evaluated, as in JS.
                if method == "digest"
                    && let Some((alg, data)) = self.hash_chain(c, m)
                {
                    let host = self.host_row("hash_hex");
                    let value = self.expr(data);
                    return returned(Ret::Str, format!("{host}({}, {})", py_str(alg), value.code));
                }
                // J105-EV: `f.constructor(...)`: what the receiver's `constructor` is (`Function` of a
                // function), called when the program runs. No builtin row has the name.
                if method == "constructor"
                    && !self.class_this(&m.object)
                    && !matches!(strip(&m.object), Expression::Super(_))
                    && !matches!(strip(&m.object), Expression::Identifier(ns)
                        if self.is_namespace(ns.name.as_str()))
                    && !self.class_method(method)
                    && let Some(text) = self.called_text(c, true)
                {
                    let receiver = self.expr(&m.object);
                    self.spread_call = true;
                    let Some(args) = self.args(&c.arguments, None, false) else {
                        return Py::atom("None");
                    };
                    return Py::atom(format!(
                        "_js_call_member({}, {}, {}, {})({})",
                        receiver.code,
                        py_str(method),
                        py_str(&text),
                        arg_count(&c.arguments),
                        args.join(", ")
                    ));
                }
                // J94-4 (#316 G6): `o.f(...)` for `o` a module `const` bound to an object literal
                // of module functions (`fn_objects`, a seam table) and `f` one of its keys that
                // names a function declaration: `o["f"](...)`, the function the key holds when
                // the call runs (a test may have replaced it). JS also passes `o` as `this`, which
                // no compiled function declaration reads.
                if let Expression::Identifier(object) = strip(&m.object)
                    && !self.is_scoped(object.name.as_str())
                    && let Some(func) = self
                        .fn_objects
                        .get(object.name.as_str())
                        .and_then(|table| table.get(method))
                    && self.sigs.get(func.as_str()).is_some_and(|sig| !sig.this)
                    && !self.generator_fns.contains(func.as_str())
                    && !self.is_scoped(func.as_str())
                {
                    let receiver = self.expr(&m.object);
                    self.spread_call = true;
                    let Some(args) = self.args(&c.arguments, None, false) else {
                        return Py::atom("None");
                    };
                    return Py::atom(format!(
                        "{}[{}]({})",
                        receiver.at(ATOM),
                        py_str(method),
                        args.join(", ")
                    ));
                }
                // J105-EV2: `Error.captureStackTrace(e)`: what the class holds now (a program may write it).
                if let Expression::Identifier(object) = strip(&m.object)
                    && self
                        .builtin_named(object.name.as_str(), object.span.start)
                        .is_some_and(|b| b.ends_with("Error"))
                    && let Some(text) = self.called_text(c, false)
                {
                    let receiver = self.expr(&m.object);
                    self.spread_call = true;
                    let Some(args) = self.args(&c.arguments, None, false) else {
                        return Py::atom("None");
                    };
                    return Py::atom(format!(
                        "_js_call_member({}, {}, {}, {})({})",
                        receiver.code,
                        py_str(method),
                        py_str(&text),
                        arg_count(&c.arguments),
                        args.join(", ")
                    ));
                }
                if let Expression::Identifier(object) = strip(&m.object)
                    && (self.names_global(object.name.as_str())
                        || self.is_namespace(object.name.as_str()))
                {
                    return self.static_call(object.name.as_str(), method, c);
                }
                // J105-FM4 (FM1 spec 7.1): `O.keys(x)`, `const O = Object`: the builtin's own static.
                if let Expression::Identifier(object) = strip(&m.object)
                    && let Some(builtin) = self.builtin_alias(object)
                {
                    let py = self.static_call(&builtin, method, c);
                    return self.alias_first(object, py);
                }
                // J94-5 (#316 G6): `ns.f.g(...)`, `ns` a namespace-imported Node module
                // (`fs.realpathSync.native(p)`): the module's adapter row named `f.g`, called
                // with the arguments as given; no row is a refusal, as for `ns.f(...)`.
                if let Expression::StaticMemberExpression(inner) = strip(&m.object)
                    && let Expression::Identifier(ns) = strip(&inner.object)
                    && self.is_namespace(ns.name.as_str())
                {
                    let dotted = format!("{}.{method}", inner.property.name);
                    return self.static_call(ns.name.as_str(), &dotted, c);
                }
                // J88-2: `C.m(...)`, a static method a compiled class declares.
                if let Expression::Identifier(object) = strip(&m.object)
                    && !self.is_scoped(object.name.as_str())
                    && let Some(py) = self.classes.get(object.name.as_str()).cloned()
                {
                    self.spread_call = true;
                    let Some(args) = self.args(&c.arguments, None, false) else {
                        return Py::atom("None");
                    };
                    // J105-LMF6 (M2): an accessor's or a field's value is read, then called with `C` its `this`.
                    // J105-OC3: so is a name no class of the chain has (`C.nope(1)`).
                    let callee = self.static_callee(object.name.as_str(), method);
                    let def = match &callee {
                        StaticCallee::Method(def) => def.as_str(),
                        _ => method,
                    };
                    if self.static_value(object.name.as_str(), method)
                        || matches!(callee, StaticCallee::Value)
                    {
                        return Py::atom(format!(
                            "_js_call_member({py}, {}, {}, {})({})",
                            py_str(method),
                            py_str(&self.iterated_text(c, format!("{}.{method}", object.name))),
                            arg_count(&c.arguments),
                            args.join(", ")
                        ));
                    }
                    // J105-FMX (FM4 leftover 1): a cast callee (`(C.s as any)()`) escaped the type
                    // checker's arity check: called as JS calls it (`_js_call_value`).
                    if is_cast(&c.callee) {
                        let mut all = vec![
                            format!("{py}.{def}"),
                            py_str(&self.iterated_text(c, format!("{}.{method}", object.name))),
                        ];
                        all.extend(args);
                        return Py::atom(format!("_js_call_value({})", all.join(", ")));
                    }
                    if self.extends_function(object.name.as_str()) {
                        return Py::atom(format!(
                            "_js_call_member({py}, {}, {}, {})({})",
                            py_str(method),
                            py_str(&self.iterated_text(c, format!("{}.{method}", object.name))),
                            arg_count(&c.arguments),
                            args.join(", ")
                        ));
                    }
                    return Py::atom(Self::direct_call(&format!("{py}.{def}"), &args));
                }
                // J105-G1A (row 1): `C.m(...)`, a static method of a function-local class `C`.
                if let Expression::Identifier(object) = strip(&m.object)
                    && !is_cast(&c.callee)
                    && let Some(def) =
                        self.local_static(object.name.as_str(), object.span.start, method)
                {
                    // J105-G1X (G1R B1): read as an identifier is (`local_ctor`'s note).
                    let py = self.resolve(object.name.as_str(), object.span).code;
                    self.spread_call = true;
                    let Some(args) = self.args(&c.arguments, None, false) else {
                        return Py::atom("None");
                    };
                    return Py::atom(Self::direct_call(&format!("{py}.{def}"), &args));
                }
                // J105-PM1 (object model 6.7): `f.k(...)` of a module function is its expando
                // `k` (`picomatch.test = ...`), never a builtin row of the same name; the
                // `Function.prototype` / `Object.prototype` names stay where they are.
                if let Expression::Identifier(object) = strip(&m.object)
                    && !self.is_scoped(object.name.as_str())
                    && self.sigs.contains_key(object.name.as_str())
                    && !self.classes.contains_key(object.name.as_str())
                    && !matches!(
                        method,
                        "call"
                            | "apply"
                            | "bind"
                            | "toString"
                            | "toLocaleString"
                            | "valueOf"
                            | "hasOwnProperty"
                            | "isPrototypeOf"
                            | "propertyIsEnumerable"
                    )
                    && let Some(text) = self.called_text(c, false)
                {
                    let receiver = self.expr(&m.object);
                    self.spread_call = true;
                    let Some(args) = self.args(&c.arguments, None, false) else {
                        return Py::atom("None");
                    };
                    return Py::atom(format!(
                        "_js_call_member({}, {}, {})({})",
                        receiver.code,
                        py_str(method),
                        py_str(&text),
                        args.join(", ")
                    ));
                }
                let class_method = self.class_method(method) || self.local_method(method);
                // J105-OC8: an argument that writes a member of the called name: JS read the member before.
                if let Some(py) = self.read_before(c, m, class_method) {
                    return py;
                }
                // J105-GE1: the method's rows (`rows.rs`); its unguarded row is written below.
                let call = rows::RowCall {
                    phrase: rows::Phrase::Method(method, class_method),
                    position: self.call_position(c.span),
                    receiver: Some(&m.object),
                    args: &c.arguments,
                    span: c.span,
                    callee: Some(&c.callee),
                };
                let builtin = match self.pick(&call) {
                    rows::Pick::Done(py) => return py,
                    rows::Pick::Base(row) => Some(row),
                    rows::Pick::None => None,
                };
                // ADLC B3 (#27): `d.getTime()` / `d.toISOString()` of any other receiver (exsorted's
                // `if (a instanceof Date) { a.getTime() ... }`): J105-DT1: a Date's own method
                // (`_js_date_method`); any other receiver is refused at run time. When a compiled
                // class declares the name, the call is `_js_invoke` below, which runs a Date's own
                // method too (J105-DTX, DTR m1).
                if !class_method
                    && c.arguments.is_empty()
                    && matches!(method, "getTime" | "toISOString")
                {
                    let receiver = self.expr(&m.object);
                    let code = format!("_js_date_method({}, {})", receiver.code, py_str(method));
                    let ret = if method == "getTime" {
                        Ret::Num
                    } else {
                        Ret::Str
                    };
                    return returned(ret, code);
                }
                let Some(row) = builtin else {
                    if class_method {
                        // J86: a method a compiled class (or an adapter class) declares.
                        let receiver = self.expr(&m.object);
                        self.spread_call = true;
                        let Some(args) = self.args(&c.arguments, None, false) else {
                            return Py::atom("None");
                        };
                        let kept =
                            self.kept_by_private_name(method) && self.is_kept_callee(&c.callee);
                        if !kept
                            && (!self.known_class_method(method) || self.apart_static_name(method))
                        {
                            let callee = self.later_class_callee(c, method, &receiver);
                            return Py::atom(format!("{callee}({})", args.join(", ")));
                        }
                        let receiver = self.receiver_first(
                            (&m.object, method),
                            receiver,
                            args.iter().map(String::as_str),
                        );
                        let mut all = vec![receiver.code, py_str(method)];
                        all.extend(args);
                        // J103-UM5: a kept call some class answers under its private name.
                        let helper = if kept {
                            "_js_invoke_kept"
                        } else {
                            "_js_invoke"
                        };
                        return Py::atom(format!("{helper}({})", all.join(", ")));
                    }
                    // ADLC B3 (#27), R2.5: a name no builtin, class or method list knows is a
                    // property holding a function, checked when the call runs. J105-FM3: so is a
                    // legacy HTML method of strings (`bold`, ...) on a receiver not proven a string:
                    // no other builtin has one, and a string receiver stops loudly at the read.
                    if !is_js_method_name(method)
                        || (is_legacy_html_method(method)
                            && !is_method_row(method)
                            && !self.py_of_proven_string(&m.object))
                    {
                        // J105-FM2b (FM1 spec 9.3): in a chain, V8 prints the callee's `?.` as
                        // written (`memo?.attach is not a function`).
                        let Some(text) = self.called_text(c, true) else {
                            return self.refuse(
                                c.span,
                                "a call whose callee V8 words differently in `is not a function`",
                            );
                        };
                        let receiver = self.expr(&m.object);
                        self.spread_call = true;
                        let Some(args) = self.args(&c.arguments, None, false) else {
                            return Py::atom("None");
                        };
                        // The receiver is read before the arguments run, as in JS. J105-FMX
                        // (B1): with the number of arguments passed, for JS's arity rule.
                        return Py::atom(format!(
                            "_js_call_member({}, {}, {}, {})({})",
                            receiver.code,
                            py_str(method),
                            py_str(&text),
                            arg_count(&c.arguments),
                            args.join(", ")
                        ));
                    }
                    let construct = format!("builtin method .{method}");
                    return self.refuse(c.span, construct);
                };
                let ((min, max), callback, ret) = (row.min_max(), row.callback, row_ret(row));
                // J105-LM9b (M16; Q-LP-2 = A): a callback form below is recognised by its shape and
                // fused where the core row of its method answers (`fused`, the row's id; a host's
                // row in its place is written the general way) and takes the site's one argument as
                // its callback; what the site claims is the row's `returns`. The forms' own helpers
                // (`_js_bounded`, `_js_every_*`, `_js_sort_*`) stay in code: no row can name them.
                // J105-OC3: a receiver that may be an object with its own function of the name is asked, so
                // the call is written the general way.
                let fuses = c.arguments.len() == 1 && callback == Some(0) && row.is_cores_own();
                let asked = fuses
                    && self.fused_twin != Some(c.span)
                    && self.own_may_keep(method, false)
                    && !self.never_object(&m.object);
                if asked
                    && !class_method
                    && let Some(call) = self.own_or_fused(c, &m.object, method)
                {
                    return call;
                }
                let fused = if fuses && !asked { row.id.as_str() } else { "" };
                // A name a class shares with a builtin is dispatched at run time, so the builtin's
                // arity is checked only when no class could be the receiver.
                // J105-FM3 (FM1 spec 3.2): a callback method's `thisArg` (`xs.forEach(fn, t)`): the
                // callback's `this` (`callback_this`). It is lowered before the callback, so it is
                // a name or a literal, or any expression when the callback is a name or a function
                // literal (whose evaluation observes nothing).
                let quiet_callback = c
                    .arguments
                    .first()
                    .and_then(Argument::as_expression)
                    .is_some_and(|f| {
                        matches!(
                            strip(f),
                            Expression::Identifier(_)
                                | Expression::FunctionExpression(_)
                                | Expression::ArrowFunctionExpression(_)
                        )
                    });
                let this_arg = (callback == Some(0)
                    && c.arguments.len() == max + 1
                    && takes_this_arg(method)
                    // No function: the receiver has its own method, or the call throws.
                    && !c.arguments[0].as_expression().is_some_and(is_data_literal))
                .then(|| c.arguments.last().and_then(Argument::as_expression))
                .flatten()
                .filter(|t| {
                    quiet_callback
                        || matches!(
                            strip(t),
                            Expression::Identifier(_)
                                | Expression::ThisExpression(_)
                                | Expression::NullLiteral(_)
                                | Expression::NumericLiteral(_)
                                | Expression::StringLiteral(_)
                                | Expression::BooleanLiteral(_)
                        )
                });
                let call_args = &c.arguments[..c.arguments.len() - usize::from(this_arg.is_some())];
                if !class_method && (call_args.len() < min || call_args.len() > max) {
                    // J105-G1A (row 2): no builtin of the name takes this many arguments, so on a
                    // receiver nothing proves a builtin's (a name bound to anything, as an
                    // imported function with properties: `picomatch.test(s, re)`) the call is
                    // JS's: the property's value, called with JS's arity rule (FM,
                    // `_js_call_member`); a builtin's method read so stops loudly at run time.
                    if this_arg.is_none()
                        && self.receiver_unproven(&m.object)
                        && let Some(text) = self.called_text(c, false)
                    {
                        let receiver = self.expr(&m.object);
                        self.spread_call = true;
                        let Some(args) = self.args(&c.arguments, None, false) else {
                            return Py::atom("None");
                        };
                        // J105-G1X (G1R m1): a builtin receiver at run time runs the row's
                        // helper with the arguments it reads (`_js_member_extra`); a callback
                        // method keeps the property call (its `thisArg` is not dropped).
                        let (helper, most) = if callback.is_none() && call_args.len() > max {
                            ("_js_member_extra", format!(", {max}"))
                        } else {
                            ("_js_call_member", String::new())
                        };
                        return Py::atom(format!(
                            "{helper}({}, {}, {}, {}{most})({})",
                            receiver.code,
                            py_str(method),
                            py_str(&text),
                            arg_count(&c.arguments),
                            args.join(", ")
                        ));
                    }
                    let construct = format!("argument count for .{method}");
                    return self.refuse(c.span, construct);
                }
                // J103-U6 (B3): `s.matchAll(re)` is an iterator in JS. DR-TX1: it is a lazy one
                // here too (`_JsLiveIter`: the clone is made at the call, each match found when
                // the loop asks for it). DR-TX1F1: it may be stored, read with `.next()`, spread,
                // looped over or handed to `Array.from`; what is not modelled (`.length`, `[i]`,
                // the iterator helpers) is a loud run-time refusal. Only a call that is iterated
                // at once keeps the list fact of its elements.
                // J105-DXX (DXR B1): `keys()`, `values()` and `entries()` answer a live iterator
                // (`_JsLiveIter`) for an array too; their rows say `array` for the call iterated
                // at once, which keeps its list fact, as `matchAll`'s does.
                let ret = if matches!(method, "matchAll" | "keys" | "values" | "entries")
                    && !class_method
                    && !generator_ok
                {
                    Ret::Any
                } else {
                    ret
                };
                // J87-3: an adapter function may be `.sort`'s comparator (`xs.sort(cmpCodepoint)`):
                // `_js_m_sort` calls it with exactly the two values JS passes.
                let callback = match c.arguments.first().and_then(Argument::as_expression) {
                    Some(Expression::Identifier(id))
                        if method == "sort"
                            && self.adapter_fns.contains(id.name.as_str())
                            && !self.is_scoped(id.name.as_str()) =>
                    {
                        None
                    }
                    _ => callback,
                };
                // J89-3: `xs.sort((a, b) => t[b] - t[a] || a - b)` (or `t[a] - t[b]`) for `t` a
                // Float64Array: a key sort when the items allow it (`_js_sort_by_f64`), else the
                // general sort with the same comparator.
                let by_key = if fused == "method.sort" {
                    c.arguments[0]
                        .as_expression()
                        .and_then(|e| self.key_comparator(e))
                } else {
                    None
                };
                // J90-P: `xs.sort((a, b) => k(a) - k(b))` (or `k(b) - k(a)`) for a pure key `k`:
                // a stable sort by the keys when every key is a number and none is NaN
                // (`_js_sort_keyed`), else the general sort with the same comparator.
                let keyed = if fused == "method.sort" && !class_method && by_key.is_none() {
                    c.arguments[0]
                        .as_expression()
                        .and_then(|e| self.keyed_comparator(e))
                } else {
                    None
                };
                // J90-P2: `xs.sort((a, b) => k1(a) - k1(b) || cmpCodepoint(k2(a), k2(b)) || ...)`:
                // stable sorts by each key, last first, when every key is a number JS holds
                // exactly and none is NaN (a code-point key: a `str`), else the general sort.
                let lex = if fused == "method.sort"
                    && !class_method
                    && by_key.is_none()
                    && keyed.is_none()
                {
                    c.arguments[0]
                        .as_expression()
                        .and_then(|e| self.lex_comparator(e))
                } else {
                    None
                };
                // J90-2: `xs.every((x) => Number.isInteger(x))` / `xs.every((x) => typeof x ===
                // 'string')`, the hot index's shape checks over 5,000-element columns: one helper
                // per test, which answers at C speed for a list of exactly that Python type and
                // runs the same per-element test as the general lowering otherwise.
                if fused == "method.every"
                    && !class_method
                    && self.other_truth(&Py::boolean("", ATOM), c.span).is_none()
                    && let Some(test) = c.arguments[0]
                        .as_expression()
                        .and_then(|e| self.every_test(e))
                {
                    let receiver = self.expr(&m.object);
                    let result = returned(ret, format!("_js_every_{test}({})", receiver.code));
                    return if receiver.top {
                        result.with_fact(None)
                    } else {
                        result
                    };
                }
                // J90-P2: `xs.every/some/map/filter((x) => e)` with one plain parameter and no
                // function inside `e`: the comprehension `_js_m_every` (...) runs, with `e` inline
                // instead of a lambda called per element.
                if matches!(
                    fused,
                    "method.every" | "method.some" | "method.map" | "method.filter"
                ) && !class_method
                    && let Some(Expression::ArrowFunctionExpression(arrow)) =
                        c.arguments[0].as_expression().map(strip)
                    && self.inlinable_callback(arrow)
                {
                    // J90-P6: the comprehension's iterable, where `:=` is a SyntaxError.
                    // J103-U3: iterated where it is read, as a for-of's iterable (`Seal::Use`).
                    self.no_walrus += 1;
                    self.seal_next(&m.object, Seal::Use);
                    self.sealed_sort = matches!(strip(&m.object), Expression::CallExpression(s)
                        if matches!(strip(&s.callee), Expression::StaticMemberExpression(sm)
                            if sm.property.name == "sort"));
                    let receiver = self.expr(&m.object);
                    self.sealed_sort = false;
                    self.no_walrus -= 1;
                    let items = if receiver.is_list {
                        receiver.at(OR + 1)
                    } else {
                        format!("_js_array({}, {})", py_str(method), receiver.code)
                    };
                    // ADLC B3 (#27, B3-X1F1): always bounded: any callback may reach the receiver
                    // (a call, a getter), and Node reads the length once; `map` refuses a
                    // receiver that shrinks (its answer would have a hole).
                    let maps = fused == "method.map";
                    let items = if maps {
                        format!("_js_bounded_map({items})")
                    } else {
                        format!("_js_bounded({items})")
                    };
                    if !maps && let Some(body) = arrow.body.as_expression() {
                        self.only_tested(body);
                    }
                    self.hot_comp += 1;
                    let (param, value) = self.inline_callback(
                        arrow,
                        matches!(fused, "method.every" | "method.some"),
                        element_param(&receiver),
                    );
                    self.hot_comp -= 1;
                    // J105-FX2 row 3: a `map` element is an element of the array it answers, as
                    // an array literal's is: proven a float, it leaves int-when-exact (`k + v` of
                    // an int and a float, where the general twin's `_js_add` answers an int).
                    let value = if maps {
                        let body = arrow
                            .body
                            .as_expression()
                            .expect("inlinable_callback checked an expression body");
                        self.f64_out(body, value)
                    } else {
                        value
                    };
                    // A comprehension's element may be a conditional expression; its `if` clause
                    // may not.
                    // J105-LM5d: what the callback answers is tested: the `op:truthy` row.
                    let own_test = arrow
                        .body
                        .as_expression()
                        .filter(|_| !maps)
                        .and_then(|e| Some((self.truth_row(&value, Some(e), e.span())?, e.span())))
                        .map(|(row, span)| self.write_op(row, vec![value.clone()], span));
                    let test = |v: &Py, prec: u8| {
                        if let Some(own) = &own_test {
                            own.at(prec)
                        } else if v.is_bool {
                            v.at(prec)
                        } else {
                            format!("_js_truthy({})", v.code)
                        }
                    };
                    let code = match fused {
                        "method.every" => {
                            format!("all({} for {param} in {items})", test(&value, TERNARY))
                        }
                        "method.some" => {
                            format!("any({} for {param} in {items})", test(&value, TERNARY))
                        }
                        "method.map" => {
                            format!("[{} for {param} in {items}]", value.at(TERNARY))
                        }
                        _ => format!("[{param} for {param} in {items} if {}]", test(&value, OR)),
                    };
                    let result = returned(ret, code);
                    if receiver.top || value.top {
                        return result.with_fact(None);
                    }
                    // J103-U3: `map`'s comprehension is a fresh list of what the body gave.
                    if maps {
                        return result.with_fact(Some(&Fact {
                            list: true,
                            own: true,
                            elem: Some(Box::new(value.fact().shallow())),
                            ..Fact::default()
                        }));
                    }
                    return result;
                }
                // J105-LMX1: from here the helper tests what the callback answers, by the core's `op:truthy` row.
                if let Some(refused) = self.untested_callback(method, c.span) {
                    return refused;
                }
                // J91-3 (#341): these read or change the receiver in place (`Seal::Use`).
                // J103-U3: and `sort`, which reorders it in place (its comparator is handed
                // elements, never the array), where its answer (the array itself) is not held: a
                // statement, or the receiver an inline comprehension iterates (`sealed_sort`).
                let sealed_sort = std::mem::take(&mut self.sealed_sort);
                if matches!(method, "push" | "set" | "get" | "has" | "add")
                    || method == "sort" && (as_statement || sealed_sort)
                {
                    self.seal_next(&m.object, Seal::Use);
                }
                let receiver = self.expr(&m.object);
                // J89-4a: `a.splice(start, count, ...xs)`, `xs` proven a list.
                let splice_spread = method == "splice";
                self.spread_list = splice_spread;
                // J103-U3: a comparator's parameters are elements of the receiver.
                self.sort_elem = (method == "sort"
                    && !class_method
                    && c.arguments.len() == 1
                    && matches!(
                        c.arguments[0].as_expression().map(strip),
                        Some(Expression::ArrowFunctionExpression(a))
                            if !matches!(a.body, ArrowFunctionBody::FunctionBody(_))
                    ))
                .then(|| element_param(&receiver));
                let object_slot = callback.is_some() && self.object_slot(method);
                self.slot_class = class_method || object_slot;
                self.slot_kept = callback.is_some()
                    && self.own_may_keep(method, class_method)
                    && may_be_object(&receiver.fact());
                // What the program's own method is given may outlive the iteration that made it.
                self.slot_sync = !class_method && !self.slot_kept;
                self.callback_sort = matches!(method, "sort" | "toSorted");
                let mut this_code = None;
                if let Some(t) = this_arg {
                    let t = self.expr(t);
                    this_code = Some(t.code.clone());
                    self.callback_this = Some(t.code);
                }
                // J105-FX4: what a container keeps (an array's new elements, a Map's key and
                // value, a Set's item) is an exit value (`exit_expr`), as an array literal's
                // element is.
                self.exit_args = match method {
                    "push" | "unshift" | "set" | "add" => Some(0),
                    "splice" => Some(2),
                    _ => None,
                };
                // J105-TF2X: a statement's store (`xs.push(v);`) binds its proven float inline.
                self.exit_walrus_args = as_statement && self.typed && self.exit_args.is_some();
                // J105-GY2: a row of any number of arguments takes a spread one (`a.unshift(...xs)`).
                let lowered =
                    self.args_py(call_args, callback, rows::variadic(&format!(".{method}")));
                self.exit_args = None;
                self.callback_this = None;
                self.callback_sort = false;
                self.slot_sync = false;
                self.sort_elem = None;
                let slot_raw = self.slot_raw.take();
                let Some(args) = lowered else {
                    return Py::atom("None");
                };
                let spread = c
                    .arguments
                    .iter()
                    .any(|a| matches!(a, Argument::SpreadElement(_)));
                // J91-3 (#341): what a `push` / `set` / `add` puts into a local `const` (`fill`).
                if let Some(fact) = fill_fact(method, &args, spread) {
                    self.fill(&m.object, fact);
                }
                if let Some((keys, descending)) = by_key {
                    let code = format!(
                        "_js_sort_by_f64({}, {}, {}, {})",
                        receiver.code,
                        self.local_py(&keys),
                        if descending { "True" } else { "False" },
                        args[0].code
                    );
                    let result = answered(row, &receiver, code);
                    return if receiver.top {
                        result.with_fact(None)
                    } else {
                        result
                    };
                }
                if let Some((arrow, key, descending)) = keyed {
                    // J90-PF: `(a, b) => a - b` (or `b - a`): the item is its own key, so a list
                    // of safe ints sorts by value (`_js_sort_num`), else `_js_sort_keyed` as before.
                    let identity = matches!(
                        (strip(key), &arrow.params.items[0].pattern),
                        (Expression::Identifier(k), BindingPattern::BindingIdentifier(p))
                            if k.name == p.name
                    );
                    let flag = if descending { "True" } else { "False" };
                    let code = if identity {
                        format!(
                            "_js_sort_num({}, {}, {})",
                            receiver.code, flag, args[0].code
                        )
                    } else {
                        let key = self.key_lambda(arrow, key, element_param(&receiver));
                        format!(
                            "_js_sort_keyed({}, {}, {}, {})",
                            receiver.code, key, flag, args[0].code
                        )
                    };
                    let result = answered(row, &receiver, code);
                    return if receiver.top {
                        result.with_fact(None)
                    } else {
                        result
                    };
                }
                if let Some((arrow, parts)) = lex {
                    let parts: Vec<String> = parts
                        .into_iter()
                        .map(|(key, descending, cp)| {
                            let key = self.key_lambda(arrow, key, element_param(&receiver));
                            let flag = |b: bool| if b { "True" } else { "False" };
                            format!("({key}, {}, {})", flag(descending), flag(cp))
                        })
                        .collect();
                    let code = format!(
                        "_js_sort_lex({}, ({},), {})",
                        receiver.code,
                        parts.join(", "),
                        args[0].code
                    );
                    let result = answered(row, &receiver, code);
                    return if receiver.top {
                        result.with_fact(None)
                    } else {
                        result
                    };
                }
                // J90-PF: `[...new Set(xs)].sort(cmp)`, `cmp` an adapter whose row promises
                // code-point order (not a local) and `Set` the builtin: `_js_sort_unique(xs, cmp)`,
                // which answers `sorted(set(xs))` for a list of `str`s and the general lowering's
                // own `_js_m_sort([*_JsSet(xs)], cmp)` for anything else.
                if fused == "method.sort"
                    && !class_method
                    && !spread
                    && simple_operand(&args[0].code)
                    && matches!(c.arguments[0].as_expression().map(strip),
                        Some(Expression::Identifier(id))
                            if self.codepoint_fns.contains(id.name.as_str())
                                && !self.is_scoped(id.name.as_str()))
                    && let Some(inner) = self.set_spread(&m.object, &receiver.code)
                {
                    let code = format!("_js_sort_unique({inner}, {})", args[0].code);
                    // `[...new Set(xs)]` is an array whatever its proof says; so is `Object.keys(o)`.
                    let result = returned(Ret::List, code);
                    return if receiver.top {
                        result.with_fact(None)
                    } else {
                        result
                    };
                }
                // J94-4P: `Object.keys(o).sort(cmp)`, `cmp` an adapter whose row promises
                // code-point order (not a local) and `Object` the builtin: `_js_sorted_keys(o,
                // cmp)`, which answers `sorted(o)` for a dict whose keys are all `str`s (its own
                // keys, each a key `Object.keys` answers; code-point order is `str`'s own `<`,
                // and no two keys tie, so the order `Object.keys` gave them is gone) and the
                // general lowering's own `_js_m_sort(_js_object_keys(o), cmp)` for anything else.
                if fused == "method.sort"
                    && !class_method
                    && !spread
                    && simple_operand(&args[0].code)
                    && matches!(c.arguments[0].as_expression().map(strip),
                        Some(Expression::Identifier(id))
                            if self.codepoint_fns.contains(id.name.as_str())
                                && !self.is_scoped(id.name.as_str()))
                    && let Some(inner) = self.object_keys_of(&m.object, &receiver.code)
                {
                    let code = format!("_js_sorted_keys({inner}, {})", args[0].code);
                    let result = returned(Ret::List, code);
                    return if receiver.top {
                        result.with_fact(None)
                    } else {
                        result
                    };
                }
                let optimistic = receiver.top || args.iter().any(|a| a.top);
                let receiver = self.receiver_first(
                    (&m.object, method),
                    receiver,
                    args.iter().map(|a| a.code.as_str()),
                );
                if row.is_cores_own()
                    && !optimistic
                    && !spread
                    && (class_method || (args.len() >= min && args.len() <= max))
                    && let Some(fast) =
                        self.fast_method(method, &receiver, &args, as_statement, c, &m.object)
                {
                    return fast;
                }
                // J105-TF2 row 2: a receiver proven an array (`rows::never_instance`: a fresh
                // array, a callee's proven answer, a narrowing), which no class instance is, takes
                // the builtin `_js_dispatch` would hand it to, directly; only where the arguments
                // fit the builtin's arity (the dispatch cuts extra ones, the helper would raise).
                let direct = class_method
                    && !optimistic
                    && !spread
                    && (min..=max).contains(&args.len())
                    && rows::never_instance(&receiver.fact());
                let class_method = class_method && !direct;
                // J103-U3: `xs.map(cb)`, `cb` a hoisted callback whose every return is proven
                // (`Py::returns`): `_js_m_map` answers a fresh list of what `cb` returned.
                let map_returns = match args.as_slice() {
                    [cb] if method == "map" => cb.returns.clone(),
                    _ => None,
                };
                let by_symbol = self.symbol_answers(row, &args);
                let args: Vec<String> = args.into_iter().map(|a| a.code).collect();
                // J105-OC1: a value in the callback slot is the instance's as it is, the builtin's checked.
                let mut receiver = receiver;
                let mut own_test = None;
                // J105-OC3: an own method is given the `thisArg` as the argument it is.
                let written: Option<Vec<String>> = this_code.map(|t| {
                    let bound = format!(", {t})");
                    let callback = slot_raw.clone().unwrap_or_else(|| {
                        args[0]
                            .strip_prefix("_js_with_this(")
                            .and_then(|a| a.strip_suffix(&bound))
                            .unwrap_or(&args[0])
                            .to_string()
                    });
                    vec![callback, t]
                });
                if class_method && let Some(written) = &written {
                    let called = Py::atom(Self::this_arg_dispatch(
                        &receiver.code,
                        method,
                        row.helper(),
                        written,
                        &args[0],
                    ));
                    return if optimistic {
                        called.with_fact(None)
                    } else {
                        called
                    };
                }
                if let Some(raw) = slot_raw.filter(|_| {
                    class_method
                        || object_slot && written.is_none() && may_be_object(&receiver.fact())
                }) {
                    match self.slot_value_call(&receiver.code, method, row.helper(), &raw, &args) {
                        SlotCall::Whole(code) => {
                            let called = Py::atom(code);
                            return if optimistic {
                                called.with_fact(None)
                            } else {
                                called
                            };
                        }
                        SlotCall::First { test, given } => {
                            receiver.code = given;
                            own_test = Some(test);
                        }
                    }
                }
                let own_slot = |code: String| match &own_test {
                    Some(test) => format!("({test} else {code})"),
                    None => code,
                };
                let text = self.null_proto_text_arg(method, &receiver, &c.callee);
                let worded = self.data_text(class_method, method, &text);
                // J105-LM7c: the receiver may be an object that declares the name itself.
                let own = self.object_method_call(
                    (&c.callee, &c.arguments),
                    method,
                    &receiver,
                    (row.own_args, row.own_partly()),
                    (&args, written.as_deref()),
                    |object, args| {
                        if let Some(text) = &worded {
                            return dispatch_with_text(object, method, row.helper(), *text, args);
                        }
                        let mut all = vec![object.to_string()];
                        if class_method {
                            all.extend([py_str(method), row.helper().to_string()]);
                        }
                        all.extend_from_slice(args);
                        if !class_method {
                            all.extend(text.clone());
                        }
                        let helper = if class_method {
                            "_js_dispatch"
                        } else {
                            row.helper()
                        };
                        format!("{helper}({})", all.join(", "))
                    },
                );
                if let Some(called) = own {
                    let called = Py::atom(own_slot(called));
                    return if optimistic {
                        called.with_fact(None)
                    } else {
                        called
                    };
                }
                if class_method {
                    // J86: a compiled class also declares this name, so the receiver decides, as
                    // JS's prototype lookup does: the instance's method, else the builtin.
                    // J105-FX1 (GEX i2): `toString` too. `_js_m_toString` called an instance's own
                    // `toString` with no argument (`x.toString(16)` was `Kundefined`), and its
                    // answer is the method's, not always a string, so the site claims no `str`.
                    let code = match text {
                        Some(text) if arg_count(&c.arguments) >= 0 && args.len() <= max => {
                            dispatch_with_text(
                                &receiver.code,
                                method,
                                row.helper(),
                                (&text, self.text_kinds(method)),
                                &args,
                            )
                        }
                        _ => {
                            let mut all =
                                vec![receiver.code, py_str(method), row.helper().to_string()];
                            all.extend(args);
                            format!("_js_dispatch({})", all.join(", "))
                        }
                    };
                    let dispatched = Py::atom(own_slot(code));
                    // J94-7P (G6-17): under an optimistic operand the answer is optimistic too, as the
                    // builtin's below is: a round that has not proven the operand yet must not
                    // pin "nothing proven" on the binding it initialises (facts only shrink).
                    return if optimistic {
                        dispatched.with_fact(None)
                    } else {
                        dispatched
                    };
                }
                // J105-LM8: what the row says of its answer on this receiver.
                let claim = Py {
                    code: String::new(),
                    ..receiver.clone()
                };
                let mut all = vec![receiver.code];
                all.extend(args);
                all.extend(text);
                let code = format!("{}({})", row.helper(), all.join(", "));
                if own_test.is_some() {
                    let asked = Py::atom(own_slot(code));
                    return if optimistic {
                        asked.with_fact(None)
                    } else {
                        asked
                    };
                }
                let result = if by_symbol || matches!(ret, Ret::Any) && row_ret(row) != Ret::Any {
                    // An iterator that is not walked at once (`keys`, `matchAll`).
                    Py::atom(code)
                } else {
                    answered(row, &claim, code)
                };
                if optimistic {
                    return result.with_fact(None);
                }
                // J103-U6 (B3): `_js_m_matchAll` answers a lazy iterator of match arrays (each what
                // `exec` answers: `Fact::match_`) or raises; it is iterated at once (a for-of or
                // a spread), so the list fact stands for its elements only.
                if method == "matchAll" && generator_ok && !by_symbol {
                    let each = Fact {
                        match_: true,
                        ..Fact::default()
                    };
                    let fact = Fact {
                        list: true,
                        own: true,
                        elem: Some(Box::new(each)),
                        ..Fact::default()
                    };
                    return result.with_fact(Some(&fact));
                }
                // J103-U3: a fresh list of what the hoisted callback returned.
                match map_returns {
                    Some(returns) => result.with_fact(Some(&Fact {
                        list: true,
                        own: true,
                        elem: Some(Box::new(returns.shallow())),
                        ..Fact::default()
                    })),
                    None => result,
                }
            }
            // J105-FM2 row 6 (FM1 spec 3.5): an IIFE, `(function () { ... })(args)`: the loose
            // `def` a function expression is (`function_value`), called at once (any argument
            // count: missing ones read `undefined`, extra ones are dropped).
            Expression::FunctionExpression(f) => {
                let callee = self.function_value(f);
                if callee.code == "None" {
                    return callee;
                }
                self.spread_call = true;
                let Some(args) = self.args(&c.arguments, None, true) else {
                    return Py::atom("None");
                };
                Py::atom(format!("{}({})", callee.code, args.join(", ")))
            }
            // J105-FM2 row 6: `(0, f)(args)` (a call with no receiver, as bundlers write it) is
            // `f(args)` when the comma's leading operands are literals with no effect.
            Expression::SequenceExpression(seq)
                if seq.expressions.len() >= 2
                    && seq.expressions[..seq.expressions.len() - 1]
                        .iter()
                        .all(|e| matches!(strip(e), Expression::NumericLiteral(_)))
                    && matches!(
                        strip(seq.expressions.last().expect("two or more")),
                        Expression::Identifier(_)
                            | Expression::StaticMemberExpression(_)
                            | Expression::ComputedMemberExpression(_)
                    ) =>
            {
                // V8 words the callee `(0 , f)` in `is not a function` (spec 9.3).
                let text = format!(
                    "({} , {})",
                    seq.expressions[..seq.expressions.len() - 1]
                        .iter()
                        .map(|e| self.code_text(e.span()))
                        .collect::<Vec<_>>()
                        .join(" , "),
                    self.code_text(seq.expressions.last().expect("two or more").span())
                );
                let callee = self.expr(seq.expressions.last().expect("two or more"));
                self.spread_call = true;
                let Some(args) = self.args(&c.arguments, None, true) else {
                    return Py::atom("None");
                };
                let mut all = vec![callee.code, py_str(&text)];
                all.extend(args);
                Py::atom(format!("_js_call_value({})", all.join(", ")))
            }
            // J105-FM2b (FM1 spec 6.1, row 6): `o['k'](args)` with a string-literal key is
            // `o.k(args)`: the receiver's method (a compiled class's, a Map's or Set's builtin) or
            // the property holding a function, read before the arguments run; V8 words the callee
            // `o.k` in `is not a function`.
            Expression::ComputedMemberExpression(m)
                if !m.optional
                    && matches!(strip(&m.expression), Expression::StringLiteral(k)
                        if k.value.as_str().is_some_and(|k| !k.is_empty()))
                    && !self.class_this(&m.object)
                    && !matches!(strip(&m.object), Expression::Super(_))
                    && !self.is_arguments(&m.object) =>
            {
                let Expression::StringLiteral(key) = strip(&m.expression) else {
                    unreachable!("matched above")
                };
                let key = key.value.as_str().expect("checked above").to_string();
                let Some(text) = self.called_text(c, false) else {
                    return self.refuse(
                        c.span,
                        "a call whose callee V8 words differently in `is not a function`",
                    );
                };
                let receiver = self.expr(&m.object);
                self.spread_call = true;
                let Some(args) = self.args(&c.arguments, None, false) else {
                    return Py::atom("None");
                };
                Py::atom(format!(
                    "_js_call_key({}, {}, {}, {})({})",
                    receiver.code,
                    py_str(&key),
                    py_str(&text),
                    arg_count(&c.arguments),
                    args.join(", ")
                ))
            }
            // J105-FM3 (FM1 spec 3.2, 9.1): `o[k](args)`, any key: the receiver's method or the
            // property's function, called with the receiver as `this` (`_js_call_key`).
            Expression::ComputedMemberExpression(m)
                if !m.optional
                    && !self.class_this(&m.object)
                    && !matches!(strip(&m.object), Expression::Super(_))
                    && !self.is_arguments(&m.object)
                    && self.called_text(c, false).is_some() =>
            {
                let text = self.called_text(c, false).expect("checked above");
                let receiver = self.expr(&m.object);
                let key = self.expr(&m.expression);
                self.spread_call = true;
                let Some(args) = self.args(&c.arguments, None, false) else {
                    return Py::atom("None");
                };
                Py::atom(format!(
                    "_js_call_key({}, {}, {}, {})({})",
                    receiver.code,
                    key.code,
                    py_str(&text),
                    arg_count(&c.arguments),
                    args.join(", ")
                ))
            }
            // J105-FM3 (FM1 spec 9.1): a call's answer called (`f.bind(t)(x)`, `make()(x)`): its
            // value, with no `this`; V8 words the callee `f.bind(...)`.
            Expression::CallExpression(_) if self.called_text(c, false).is_some() => {
                let text = self.called_text(c, false).expect("checked above");
                let callee = self.expr(&c.callee);
                self.spread_call = true;
                let Some(args) = self.args(&c.arguments, None, true) else {
                    return Py::atom("None");
                };
                let mut all = vec![callee.code, py_str(&text)];
                all.extend(args);
                Py::atom(format!("_js_call_value({})", all.join(", ")))
            }
            // J105-AS2, J105-EV2: an arrow called where it is written (`(() => { ... })()`; an async one
            // in package mode): the function value it is, called at once.
            Expression::ArrowFunctionExpression(a)
                if !a.r#async || self.ctx.promise_model && !self.in_kept() =>
            {
                let saved = self.module_init;
                if self.scopes.is_empty() {
                    self.module_init = true;
                }
                let callee = self.expr(&c.callee);
                self.module_init = saved;
                if callee.code == "None" {
                    return callee;
                }
                self.spread_call = true;
                let Some(args) = self.args(&c.arguments, None, true) else {
                    return Py::atom("None");
                };
                Py::atom(format!("{}({})", callee.code, args.join(", ")))
            }
            // J105-FM4 (row 4, the G5 case `new Function('return ' + s)()`): a `new` expression's
            // answer called, with no `this`; V8 words the callee `(intermediate value)`.
            Expression::NewExpression(_) => {
                let callee = self.expr(&c.callee);
                if callee.code == "None" {
                    return callee;
                }
                self.spread_call = true;
                let Some(args) = self.args(&c.arguments, None, true) else {
                    return Py::atom("None");
                };
                let mut all = vec![callee.code, py_str("(intermediate value)")];
                all.extend(args);
                Py::atom(format!("_js_call_value({})", all.join(", ")))
            }
            // J105-PT6: a choice called where it is made (`(options.install ?? currentInstall)()`): its value,
            // read once, with no `this`; checked to be a function after the arguments, as in JS.
            choice @ (Expression::LogicalExpression(_) | Expression::ConditionalExpression(_)) => {
                let Some(text) = choice_text(choice) else {
                    return self.refuse(
                        c.span,
                        "a call whose callee V8 words differently in `is not a function`",
                    );
                };
                if generator_ok {
                    return self.refuse(c.span, CHOICE_ITERATED_REFUSAL);
                }
                let callee = self.expr(choice);
                self.spread_call = true;
                let Some(args) = self.args(&c.arguments, None, false) else {
                    return Py::atom("None");
                };
                let mut all = vec![callee.code, py_str(&text)];
                all.extend(args);
                Py::atom(format!("_js_call_value({})", all.join(", ")))
            }
            other => self.refuse(other.span(), "call of a computed callee"),
        }
    }

    /// J105-LM3 (M11): `name(...)` has rows that read type facts, and no row of a call of it takes `count`
    /// arguments.
    fn no_row_takes(&self, name: &str, count: usize) -> bool {
        let d = dictionary::active();
        d.typed(name)
            && d.rows_of(name)
                .filter(|row| matches!(row.guard.position(), None | Some(Position::Call)))
                .all(|row| {
                    let (min, max) = row.min_max();
                    count < min || count > max
                })
    }

    /// J103-U3 (J103-D9 design (d)): `BigInt(Math.trunc(y))`, `y` a name proven a finite float
    /// (`types::Fact::{f64, finite}`): `int(y)`, Python's exact truncation toward zero, is the integer
    /// `Math.trunc` keeps and `BigInt` takes (a `-0` truncation is `0n`, as `int(-0.5)` is `0`). J105-LM3
    /// (M11): the fused argument is a proven int, so what is written of it is the row `global.BigInt.int`.
    /// J105-LMF1: a host's row that answers `BigInt` of a proven int is given the same `int(y)`, or refuses it.
    fn bigint_trunc(&mut self, c: &CallExpression<'_>) -> Option<Py> {
        let int = Site {
            position: self.call_position(c.span),
            receiver: V_ALL,
            args: vec![ArgSite {
                values: V_INDEX | V_INT,
                literal: None,
            }],
            spread: false,
            right: None,
        };
        let row = dictionary::active()
            .select("BigInt", &int)
            .filter(|row| !row.core || row.id == "global.BigInt.int" && row.is_cores_own())
            .filter(|row| {
                let (min, max) = row.min_max();
                (min..=max).contains(&1) && rows::core_only("Math.trunc")
            })?;
        let y = self.finite_float_trunc(&c.arguments)?;
        self.rows.chose(c.span, row);
        if row.is_cores_own() {
            return Some(Py {
                is_big: true,
                is_bigint: true,
                ..Py::atom(format!("{}(int({y}))", row.helper()))
            });
        }
        if row.status == dictionary::Status::Refuse {
            return Some(self.refuse(c.span, row.why.clone()));
        }
        let mut all = row.bind.clone();
        all.push(format!("int({y})"));
        let code = format!("{}({})", row.helper(), all.join(", "));
        Some(returned(ret_of(row.returns), code))
    }

    /// J105-LM2 (M15): the core row of `new <name>(...)` written with `args` arguments (a spread
    /// counts as one: `args_py` refuses it), whatever its `arity` says of the count. `None` when a
    /// host's row replaces it or reads what only `pick` knows: `pick_new` chooses and writes that one.
    pub(super) fn new_row(&self, name: &str, args: usize) -> Option<&'static Meaning> {
        let d = dictionary::active();
        let unknown = ArgSite {
            values: V_ALL,
            literal: None,
        };
        let site = Site {
            position: Position::New,
            receiver: V_ALL,
            args: vec![unknown; args],
            spread: false,
            right: None,
        };
        d.select(name, &site)
            .filter(|row| !row.override_ && !d.typed(name))
    }

    /// J105-LM2 (M15): `n` refused before its arguments are lowered: with the text of the `refuse` row that
    /// holds at `new <name>(...)`, or (J105-LMF3) for a count outside the `arity` of the row that does.
    pub(super) fn refused_new(&mut self, name: &str, n: &NewExpression<'_>) -> Option<Py> {
        let count = n.arguments.len();
        let row = self.new_row(name, count)?;
        let (min, max) = row.min_max();
        let why = if row.status == Status::Refuse {
            row.why.clone()
        } else if count < min || count > max {
            format!("argument count for new {name}")
        } else {
            return None;
        };
        self.rows.selected.push((n.span, row.id.clone()));
        Some(self.refuse(n.span, why))
    }

    /// J105-LM2c: `new Float64Array(...)` anywhere but a `const`'s initializer (which `assign.rs` writes), refused
    /// in the words of the row `global.Float64Array.new`, whatever its arguments. `None` where a host's row answers.
    fn refused_f64(&mut self, n: &NewExpression<'_>) -> Option<Py> {
        self.new_row("Float64Array", n.arguments.len())?;
        let row = dictionary::active()
            .rows_of("Float64Array")
            .find(|row| row.id == "global.Float64Array.new")?;
        self.rows.selected.push((n.span, row.id.clone()));
        Some(self.refuse(n.span, row.why.clone()))
    }

    pub(super) fn new_expr(&mut self, n: &NewExpression<'_>) -> Py {
        let py = self.construct(n);
        self.alias_of_callee(&n.callee, py)
    }

    fn construct(&mut self, n: &NewExpression<'_>) -> Py {
        if let Some(holey) = self.array_holey(&n.callee, &n.arguments, Position::New, n.span) {
            return holey;
        }
        // J105-FM4 (FM1 spec 7.2): `new (x.constructor)(...)`: the constructor `x` answers
        // (`_js_constructor_of`: a builtin's value, a compiled class), constructed at run time.
        if let Expression::StaticMemberExpression(m) = strip(&n.callee)
            && m.property.name == "constructor"
            && !m.optional
            && !self.class_this(&m.object)
        {
            let object = self.expr(&m.object);
            let text = py_str(self.text(m.span));
            let Some(args) = self.args(&n.arguments, None, false) else {
                return Py::atom("None");
            };
            // J105-LMF1: a host's row of the read `.constructor` answers here too.
            let ctor = match self.pick_read(m, object) {
                Ok(read) => read.code,
                Err(object) => format!("_js_constructor_of({})", object.code),
            };
            let mut all = vec![ctor, text];
            all.extend(args);
            return Py::atom(format!("_js_new({})", all.join(", ")));
        }
        let Expression::Identifier(id) = strip(&n.callee) else {
            // J105-PM1 (object model 6.5): `new (A || B)()`, `new x.constructor(...)`, `new
            // o.F()`: the callee evaluated, then `new` of that value.
            return self.construct_value(n);
        };
        // J105-FM4: `new A(...)`, `const A = Array`: the builtin's own `new`.
        let alias = self.builtin_alias(id);
        let name = alias.as_deref().unwrap_or(id.name.as_str());
        if name == "Promise" && self.names_global(name) {
            // J105-AS1: package mode: `new Promise(executor)` (`_js_p_new`).
            if self.ctx.promise_model {
                self.pm_used = true;
                let callback = expr_arrow_first(&n.arguments).then_some(0);
                let args = self.args(&n.arguments, callback, false);
                let Some(args) = args else {
                    return Py::atom("None");
                };
                return Py::atom(format!("_js_p_new({})", args.join(", ")));
            }
            // J105-PT3: the sleep promise, returned or answered (awaited: `pm_await`).
            if let Some(slept) = self.sleep_promise(n, false) {
                return slept;
            }
            return self.refuse(n.span, PROMISE_REFUSAL);
        }
        self.allow_promise_props(&n.arguments);
        if !self.is_scoped(name) {
            // J103-UM4: a class holding a parameter for its kept methods (`holder_params`).
            let held = self
                .class_key(name)
                .and_then(|k| self.ctx.holder_params.get(&k).cloned());
            self.allow_promise_args(name, &n.arguments, false, held.as_ref());
        }
        if name == "Float64Array"
            && self.names_global(name)
            && let Some(refused) = self.refused_f64(n)
        {
            return refused;
        }
        let shadowed = self.scopes.iter().any(|s| s.contains(name))
            || self.catch_param(name).is_some()
            || self.self_name(name).is_some();
        let class: Option<String> = if let Some(py) = self.classes.get(name).filter(|_| !shadowed) {
            let py = py.clone();
            self.note_early_read(name, id.span.start);
            Some(py)
        } else if !self.names_global(name) {
            None
        } else {
            // J105-LM2 (M15): more arguments than the constructor's row takes: its `refuse` row.
            if let Some(refused) = self.refused_new(name, n) {
                return refused;
            }
            match name {
                // J105-LM2 (M15), J105-LM2b: the row says what is written (`_JsMap`, `_JsSet`, `_JsError`, ...);
                // a host's row is `pick_new`'s below.
                "Map" | "Set" | "Error" | "TypeError" | "RangeError" | "WeakMap" | "WeakSet"
                | "WeakRef" | "Proxy" => {
                    // J105-RF2 (object model 7.1): a proxy's target's allocation site is a reflective receiver
                    // (rule P): a trap-less proxy forwards descriptors and integrity levels to it.
                    if name == "Proxy"
                        && let Some(target) = n.arguments.first().and_then(|a| a.as_expression())
                    {
                        let recv = self.reflect_recv(target);
                        self.note_site(recv, n.span);
                    }
                    // J90-P: `new Map(Object.entries(x))` (or through a module `const` arrow
                    // `(v) => Object.entries(v)`): the Map built from the object's own keys at
                    // once (`_js_map_entries`), not through the entries array it would discard.
                    if name == "Map"
                        && rows::core_only("Map")
                        && let Some(object) = n.arguments.first().and_then(|a| a.as_expression())
                        && let Some(source) = self.entries_source(object)
                    {
                        let source = self.expr(source);
                        // J91-1: `_js_map_entries` answers a `_JsMap` itself, or raises.
                        let map = Py {
                            is_map: true,
                            ..Py::atom(format!("_js_map_entries({})", source.code))
                        };
                        // J105-LMF4: the arrow is read before its argument.
                        return match strip(object) {
                            Expression::CallExpression(c) => self.alias_of_callee(&c.callee, map),
                            _ => map,
                        };
                    }
                    self.new_row(name, n.arguments.len()).map(|row| {
                        self.rows.chose(n.span, row);
                        row.helper().to_string()
                    })
                }
                "RegExp" => return self.dynamic_regex(n),
                _ => match self.ctx.adapters.global(name) {
                    Some(adapter) if matches!(adapter.kind, AdapterKind::Class(_)) => {
                        let host = self.host_row(&adapter.py_name);
                        Some(host)
                    }
                    _ => None,
                },
            }
        };
        let Some(class) = class else {
            // J105-G1A (row 1): `new C(...)` of a function-local class nothing reassigns: the
            // class itself, as a module class's `new` is.
            // J105-G1X (G1R B1): the name is read as an identifier is (`resolve`), so a closure's
            // reads, its loop's per-iteration binding and a block twin's check see it.
            if self.local_ctor(id.name.as_str(), id.span.start).is_some() {
                let py = self.resolve(id.name.as_str(), id.span).code;
                self.spread_call = true;
                let Some(args) = self.args(&n.arguments, None, false) else {
                    return Py::atom("None");
                };
                return Py::atom(format!("{py}({})", args.join(", ")));
            }
            // J105-PM1 (object model 6.1): a name of the program (a function constructor, a
            // parameter, an import): `new` of its value.
            if shadowed || !self.names_global(name) {
                return self.construct_value(n);
            }
            // J105-GE1: a `position = "new"` row of the global (`rows.rs`).
            if self.names_global(name)
                // J105-LM3 (M11): a phrase whose typed rows are all of a call (`BigInt`) has no `new` row to ask.
                && dictionary::active()
                    .rows_of(name)
                    .any(|row| row.guard.position() == Some(Position::New))
                && let Some(py) = self.pick_new(name, n)
            {
                // J105-G1CXa (M3): `new Object()` is an allocation site (rule P).
                return match name == "Object" && n.arguments.is_empty() {
                    true => self.allocated(n.span.start, py),
                    false => py,
                };
            }
            // J105-FM4 (FM1 spec 7.1): `new Object(v)` and `new Array(a, b, ...)` (or a `const`
            // alias): the builtin value's own `new` (`_js_new`).
            if matches!(name, "Object" | "Array")
                && self.names_global(name)
                && let Some(ctor) = self.pick_global_value(name, id.span)
            {
                let text = py_str(self.text(n.callee.span()));
                let Some(args) = self.args(&n.arguments, None, false) else {
                    return Py::atom("None");
                };
                let mut all = vec![ctor.code, text];
                all.extend(args);
                return Py::atom(format!("_js_new({})", all.join(", ")));
            }
            let construct = format!("new {}", self.text(n.callee.span()));
            return self.refuse(n.span, construct);
        };
        // ADLC B3 (#27), R2.14: `new C(...xs)` of a compiled class.
        self.spread_call = !shadowed && self.classes.contains_key(name);
        let Some(lowered) = self.args_py(&n.arguments, None, false) else {
            return Py::atom("None");
        };
        let args: Vec<String> = lowered.iter().map(|a| a.code.clone()).collect();
        // J91-1 (#341): the builtin `Map` (not a compiled class or a local of that name, both
        // handled above) constructs a `_JsMap` itself, or raises.
        let builtin_map = name == "Map" && self.names_global(name);
        let builtin_set = name == "Set" && self.names_global(name);
        // J91-3 (#341): a Map or Set just made is `own`. One made empty holds nothing yet, so what
        // its entries are is vacuous (`Fact::top`); a Set made from a list proven `own` or a frozen
        // constant's elements, every one a `str`, holds exactly those `str`s (`_JsSet` keeps a
        // `str` item as itself). Anything else proves nothing of its contents.
        let made = (builtin_map && class == "_JsMap") || (builtin_set && class == "_JsSet");
        let elem = if !made {
            None
        } else if lowered.is_empty() {
            Some(Box::new(Fact::top()))
        } else if builtin_set
            && let [items] = lowered.as_slice()
            && items.top
        {
            // Optimistic while the items are.
            Some(Box::new(Fact::top()))
        } else if builtin_set
            && let [items] = lowered.as_slice()
            && items.is_list
            && items.elem.as_ref().is_some_and(|e| e.top || e.str_)
        {
            Some(Box::new(Fact::str_()))
        } else {
            None
        };
        Py {
            is_map: builtin_map && class == "_JsMap",
            is_set: builtin_set && class == "_JsSet",
            own: made,
            elem,
            ..Py::atom(format!("{class}({})", args.join(", ")))
        }
    }
    /// A compiled class (or an adapter class) declares a method `name`, so the receiver decides.
    pub(super) fn class_method(&self, name: &str) -> bool {
        self.known_class_method(name) || self.assume.local_methods.contains(name)
    }

    /// J105-LM7c: `class_method` but for a name only a function-local class further down declares.
    fn known_class_method(&self, name: &str) -> bool {
        self.ctx.class_methods.contains(name) || self.imported_methods.contains(name)
    }

    /// J105-LM7c: the callee of `receiver.method(...)` where only a function-local class further
    /// down declares `method` and no builtin row has it: an instance of such a class runs its method
    /// (`_js_invoke`); any other receiver is what it was without the class, a Date's own method
    /// or the property's value (`_js_call_member`).
    fn later_class_callee(&self, c: &CallExpression<'_>, method: &str, receiver: &Py) -> String {
        let name = py_str(method);
        let other = if c.arguments.is_empty() && matches!(method, "getTime" | "toISOString") {
            format!("lambda: _js_date_method(_js_o, {name})")
        } else {
            let text = self
                .called_text(c, true)
                .unwrap_or_else(|| format!("(intermediate value).{method}"));
            format!(
                "_js_call_member(_js_o, {name}, {}, {})",
                py_str(&text),
                arg_count(&c.arguments)
            )
        };
        format!(
            "(lambda _js_o: (lambda *_js_a: _js_invoke(_js_o, {name}, *_js_a)) if {name} in _js_class_names(type(_js_o), \"_js_own_methods\") else {other})({})",
            receiver.code
        )
    }

    /// `c`, a call of the builtin global `name`, by its rows; `None`: they have no answer.
    fn global_call(&mut self, name: &str, c: &CallExpression<'_>) -> Option<Py> {
        // J105-LM3 (M11): a phrase whose rows read type facts has its arguments lowered before a
        // row is chosen; a count no row of it takes is refused first (a spread counts as one).
        if self.no_row_takes(name, c.arguments.len()) {
            let construct = format!("argument count for {name}()");
            return Some(self.refuse(c.span, construct));
        }
        if name == "BigInt"
            && let Some(fused) = self.bigint_trunc(c)
        {
            return Some(fused);
        }
        // J105-GE1: the global's rows (`rows.rs`); its unguarded row is written below.
        let call = rows::RowCall {
            phrase: rows::Phrase::Global(name),
            position: self.call_position(c.span),
            receiver: None,
            args: &c.arguments,
            span: c.span,
            callee: None,
        };
        let row = match self.pick(&call) {
            rows::Pick::Done(py) => return Some(py),
            rows::Pick::Base(row) => row,
            rows::Pick::None => return None,
        };
        let (helper, (min, max), ret) = (row.helper(), row.min_max(), ret_of(row.returns));
        if c.arguments.len() < min || c.arguments.len() > max {
            let construct = format!("argument count for {name}()");
            return Some(self.refuse(c.span, construct));
        }
        let Some(args) = self.args_py(&c.arguments, None, false) else {
            return Some(Py::atom("None"));
        };
        let args: Vec<String> = args.into_iter().map(|a| a.code).collect();
        Some(returned(ret, format!("{helper}({})", args.join(", "))))
    }

    /// J105-OC3: `globalThis.<name>`, a builtin function a callback slot may be handed (`String`, `parseInt`). The
    /// program cannot have changed it, a write to `globalThis` stops loudly, and no binding of its own shadows it.
    pub(super) fn global_this_builtin(&self, m: &StaticMemberExpression<'_>) -> bool {
        !m.optional
            && matches!(strip(&m.object), Expression::Identifier(o) if o.name == "globalThis")
            && self.names_global("globalThis")
            && dictionary::active()
                .callback_row(m.property.name.as_str())
                .is_some()
            && self.builtin_value(m.property.name.as_str())
    }

    /// J105-FM3: whether `e` is a name proven a string.
    /// J105-G1A (row 2): `e` is a name, not annotated (but `any` / `unknown`), nothing proves to
    /// be a string, number, boolean, array,
    /// `Map`, match or BigInt here (so a builtin method row's arity says nothing of its call; a
    /// plain object has no such method of its own).
    pub(super) fn receiver_unproven(&mut self, e: &Expression<'_>) -> bool {
        // Not a cast, nor a binding TypeScript types (it checked the call's arity there).
        let Expression::Identifier(id) = strip_parens(e) else {
            return false;
        };
        if self
            .declared_key(e)
            .is_some_and(|key| self.annotated.contains(&key))
        {
            return false;
        }
        let Some(key) = self.var_key(id.name.as_str()) else {
            return true;
        };
        self.current(&key).is_none_or(|f| {
            f.top
                || !(f.str_
                    || f.num
                    || f.bool_
                    || f.list
                    || f.map
                    || f.match_
                    || f.bigint
                    || f.tuple.is_some())
        })
    }
}

/// J105-FMX (B1): the number of arguments a call passes, for the runtime's arity rule
/// (`_js_call_member`): `-1` when a spread makes it known only at run time.
pub(super) fn arg_count(args: &[Argument]) -> i64 {
    if args.iter().any(|a| matches!(a, Argument::SpreadElement(_))) {
        -1
    } else {
        args.len() as i64
    }
}
impl Lowerer<'_> {
    /// J105-OC11: a plain object of the program may hold a `method` (`toString` alone) that is no function.
    fn data_method(&self, method: &str) -> bool {
        self.ctx.owners_of(method, false).contains(&Owner::Data)
    }

    /// The callee's text and `text_kinds` for a dispatched call that may reach such an object.
    pub(super) fn data_text<'t>(
        &self,
        dispatched: bool,
        method: &str,
        text: &'t Option<String>,
    ) -> Option<(&'t str, &'static str)> {
        let text = text.as_deref()?;
        (dispatched && self.data_method(method)).then(|| (text, self.text_kinds(method)))
    }

    /// The kinds of receiver whose own `method` the helper calls by the callee's text.
    pub(super) fn text_kinds(&self, method: &str) -> &'static str {
        match self.data_method(method) {
            true => "dict, _JsObj, _JsNullProto",
            false => "_JsObj, _JsNullProto",
        }
    }

    /// J105-RFX (RFR B6): `_js_text="<callee>"` for a call of an `Object.prototype` method name in
    /// a module that can make a null-prototype object, when the receiver is not proven a value
    /// whose prototype chain has the method (a primitive, an array, a Map, a plain dict).
    pub(super) fn null_proto_text_arg(
        &self,
        method: &str,
        receiver: &Py,
        callee: &Expression<'_>,
    ) -> Option<String> {
        // J105-OC11: a plain object may hold a `toString` that is no function.
        let data = self.data_method(method);
        if !(self.null_proto_text || data)
            || !matches!(
                method,
                "toString"
                    | "valueOf"
                    | "toLocaleString"
                    | "hasOwnProperty"
                    | "propertyIsEnumerable"
            )
        {
            return None;
        }
        let fact = receiver.fact();
        if fact.str_ || fact.num || fact.bool_ || fact.list || fact.map || fact.dict_ && !data {
            return None;
        }
        let chain = || callee_text_opt(callee).filter(|_| data);
        callee_text(callee)
            .or_else(chain)
            .map(|text| format!("_js_text={}", py_str(&text)))
    }
}

pub(super) fn callee_text(e: &Expression<'_>) -> Option<String> {
    match strip(e) {
        Expression::Identifier(id) => Some(id.name.to_string()),
        Expression::ThisExpression(_) => Some("this".to_string()),
        // J105-EV: `(function () {}).constructor`.
        Expression::StaticMemberExpression(m)
            if !m.optional
                && m.property.name == "constructor"
                && matches!(
                    strip(&m.object),
                    Expression::FunctionExpression(_) | Expression::ArrowFunctionExpression(_)
                ) =>
        {
            Some("(intermediate value).constructor".to_string())
        }
        // V8 words the `?.` of a chain differently (`o?.a.z()` ...), so a chain is refused.
        Expression::StaticMemberExpression(m) if !m.optional => {
            Some(format!("{}.{}", callee_text(&m.object)?, m.property.name))
        }
        Expression::ComputedMemberExpression(m) if !m.optional => {
            let object = callee_text(&m.object)?;
            match strip(&m.expression) {
                Expression::StringLiteral(key) => {
                    let name = key.value.as_str()?;
                    let word = !name.is_empty()
                        && !name.starts_with(|c: char| c.is_ascii_digit())
                        && name
                            .chars()
                            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '$');
                    word.then(|| format!("{object}.{name}"))
                }
                Expression::NumericLiteral(n)
                    if n.value.fract() == 0.0 && (0.0..1e15).contains(&n.value) =>
                {
                    Some(format!("{object}[{}]", n.value as u64))
                }
                Expression::Identifier(id) => Some(format!("{object}[{}]", id.name)),
                // J105-FM2b (spec 9.3): a member key prints as a callee does (`a[b.c]`, and
                // `a[b['c']]` as `a[b.c]`); one holding a call is not proven.
                key @ (Expression::StaticMemberExpression(_)
                | Expression::ComputedMemberExpression(_)) => callee_text(key)
                    .filter(|t| !t.contains("(...)"))
                    .map(|t| format!("{object}[{t}]")),
                _ => None,
            }
        }
        Expression::CallExpression(c) if !c.optional => {
            Some(format!("{}(...)", callee_text(&c.callee)?))
        }
        _ => None,
    }
}

/// J105-PT6: where V8 iterates a call's answer, it says `... is not a function or its return value is not
/// iterable` of a callee that is no function, which `_js_call_value` does not.
pub(super) const CHOICE_ITERATED_REFUSAL: &str =
    "a call whose callee is a choice, its answer iterated (hold the answer in a const first)";

/// J105-PT6: `e` calls a choice: `(a ?? b)(...)`, `||`, `&&` or `(a ? b : c)(...)`.
pub(super) fn calls_a_choice(e: &Expression<'_>) -> bool {
    matches!(strip(e), Expression::CallExpression(c) if matches!(
        strip(&c.callee),
        Expression::LogicalExpression(_) | Expression::ConditionalExpression(_)
    ))
}

/// J105-PT6: how V8 prints a choice it finds no function (`(o.a ?? f) is not a function`), measured on Node
/// 26.13.0: each operator in parentheses, a run of one operator written without them flat
/// (`(a ?? b ?? c)`), a conditional as three intermediate values, an operand holding a `?.` as one. `None`
/// for an operand whose print is not measured.
fn choice_text(e: &Expression<'_>) -> Option<String> {
    fn run<'b, 'a>(l: &'b oxc_ast::ast::LogicalExpression<'a>, out: &mut Vec<&'b Expression<'a>>) {
        match &l.left {
            Expression::LogicalExpression(left) if left.operator == l.operator => run(left, out),
            left => out.push(left),
        }
        out.push(&l.right);
    }
    match strip(e) {
        Expression::LogicalExpression(l) => {
            let mut operands = Vec::new();
            run(l, &mut operands);
            let texts: Option<Vec<String>> = operands.into_iter().map(choice_text).collect();
            Some(format!(
                "({})",
                texts?.join(&format!(" {} ", l.operator.as_str()))
            ))
        }
        Expression::ConditionalExpression(_) => Some("(intermediate value)".repeat(3)),
        Expression::ArrowFunctionExpression(_)
        | Expression::FunctionExpression(_)
        | Expression::NewExpression(_)
        | Expression::ChainExpression(_) => Some("(intermediate value)".to_string()),
        Expression::NullLiteral(_) => Some("null".to_string()),
        Expression::BooleanLiteral(b) => Some(b.value.to_string()),
        other => callee_text(other),
    }
}

/// ADLC B3 (#27), R2.6: `callee_text` for the callee of an optional call, where V8 prints the `?.`
/// of an optional link as written (`o?.a.z`, `o.a?.z`, `o?.[k]`) and a call as `callee(...)`. A
/// parenthesized or cast part that holds an optional link prints `(intermediate value)`: `None`.
pub(super) fn callee_text_opt(e: &Expression<'_>) -> Option<String> {
    let dot = |optional: bool| if optional { "?." } else { "." };
    let bracket = |optional: bool| if optional { "?." } else { "" };
    match e {
        Expression::Identifier(id) => Some(id.name.to_string()),
        Expression::ThisExpression(_) => Some("this".to_string()),
        // J105-OC6: `new C().m()`; an iterable's text names the class instead, so not in `callee_text`.
        e if matches!(strip(e), Expression::NewExpression(_)) => {
            Some("(intermediate value)".to_string())
        }
        Expression::StaticMemberExpression(m) => Some(format!(
            "{}{}{}",
            callee_text_opt(&m.object)?,
            dot(m.optional),
            m.property.name
        )),
        Expression::ComputedMemberExpression(m) => {
            let object = callee_text_opt(&m.object)?;
            match strip(&m.expression) {
                Expression::StringLiteral(key) => {
                    let name = key.value.as_str()?;
                    let word = !name.is_empty()
                        && !name.starts_with(|c: char| c.is_ascii_digit())
                        && name
                            .chars()
                            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '$');
                    word.then(|| format!("{object}{}{name}", dot(m.optional)))
                }
                Expression::NumericLiteral(n)
                    if n.value.fract() == 0.0 && (0.0..1e15).contains(&n.value) =>
                {
                    Some(format!(
                        "{object}{}[{}]",
                        bracket(m.optional),
                        n.value as u64
                    ))
                }
                Expression::Identifier(id) => {
                    Some(format!("{object}{}[{}]", bracket(m.optional), id.name))
                }
                // J105-FM2b (spec 9.3): `contributors[ch.def.check]?.(...)`.
                key @ (Expression::StaticMemberExpression(_)
                | Expression::ComputedMemberExpression(_)) => callee_text(key)
                    .filter(|t| !t.contains("(...)"))
                    .map(|t| format!("{object}{}[{t}]", bracket(m.optional))),
                _ => None,
            }
        }
        Expression::CallExpression(c) => Some(format!("{}(...)", callee_text_opt(&c.callee)?)),
        other => (!has_optional(other)).then(|| callee_text(other)).flatten(),
    }
}

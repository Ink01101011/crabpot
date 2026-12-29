//! async functions, promises and await (J103 modes and package mode) (split out of `src/lower.rs` by J105-LS; no logic changed).

use super::*;

/// J103-UM1: `await` of a kept function where the caller is neither kept nor a boundary.
pub(super) const KEPT_IN_ERASED_REFUSAL: &str = "await of a kept async function in an erased function (give the caller an async_kept or an async_boundary row)";

/// J103-UM5: the same, for a kept export of another compiled module: UM1's sentence, naming it.
pub(super) fn kept_import_in_erased(module: &str) -> String {
    format!(
        "await of a kept async function of {module} in an erased function (give the caller an async_kept or an async_boundary row)"
    )
}

/// J103-UM5: a kept export re-exported: the module that awaits it must import it from the module
/// its row names, where the compiler sees the row.
pub(super) const KEPT_RE_EXPORT_REFUSAL: &str = "re-export of a kept async function (a module that awaits it imports it from the module that declares it)";

/// J103-UM5: the private Python name of a kept body whose TypeScript name is public: `py` is the
/// name the function or method would have had. ONE convention for functions and methods (J103-UM4
/// uses it for `private` methods).
pub fn kept_py_name(py: &str) -> String {
    format!("_js_kept_{py}")
}

/// J103-UM1: a kept function called but not awaited (held, returned, or called from sync code).
pub(super) const KEPT_UNAWAITED_REFUSAL: &str = "call of a kept async function anywhere but as the operand of await in a kept or boundary function";

/// J103-UM1: `await` of a kept function where the lowering writes a lambda (`&&`, `||`, `??`).
pub(super) const KEPT_IN_LAMBDA_REFUSAL: &str =
    "await of a kept async function inside &&, || or ?? (await it in its own statement)";

/// J103-UM2: `await` of an erased async call where every `await` is a real one.
const CONCURRENT_ERASED_AWAIT_REFUSAL: &str = "await of an erased async call in a kept function that runs work at once (Python finishes it before any other task moves, Node interleaves its awaits: give it an async_kept row)";

/// J103-UM2: `await` where the lowering writes a lambda, in a kept function that runs work at once.
const CONCURRENT_IN_LAMBDA_REFUSAL: &str = "await inside &&, || or ?? in a kept function that runs work at once (await it in its own statement)";

/// J103-UM2: a promise (a combinator, a `.then` chain) that nothing observes.
const PROMISE_UNOBSERVED_REFUSAL: &str = "promise that is not awaited, combined, chained or held in a const (Node reports a rejection nobody observes, Python does not)";

/// J103-UM2: a promise held in a `const` read where it is not observed.
pub(super) const PROMISE_LOCAL_READ_REFUSAL: &str =
    "promise held in a const read anywhere but where it is awaited, combined or chained";

/// J103-UM2: a promise held in a `const` that something could leave or wait before observing.
const PROMISE_LOCAL_LATE_REFUSAL: &str = "promise held in a const and not awaited, combined or chained in its own block before the function waits or leaves (an await, return, throw, break or continue, or its end): a rejection there would go unobserved";

/// J103-UM2: `Promise.any`.
const PROMISE_ANY_REFUSAL: &str = "Promise.any (AggregateError is not in the subset)";

/// J103-UM2: `Promise.race` that could never settle, or over members the compiler cannot count.
const PROMISE_RACE_REFUSAL: &str =
    "Promise.race over anything but a non-empty array literal (an empty one never settles)";

/// J103-UM2: an async arrow in a kept function where it is not a const, a handler or a callback.
pub(super) const KEPT_ASYNC_ARROW_REFUSAL: &str = "async arrow function anywhere but a const, a promise handler or the .map callback of a combinator in a kept function";

/// J103-C1: the refusal of `Promise` (a construction, a static call, the name as a value).
pub(super) const PROMISE_REFUSAL: &str = "Promise (each async call is awaited where it is made)";

/// J103-UM3: an async arrow handed to a registration adapter where no `[[async_callback]]` row
/// names the parameter.
pub(super) const HOST_CALLBACK_SLOT_REFUSAL: &str = "async arrow function handed to a registration adapter at a parameter no async_callback row names";

/// J103-UM3: a host callback the lowering cannot define before its statement.
const HOST_CALLBACK_PLACE_REFUSAL: &str = "host callback inside a callback argument or outside a function (register it in a function body)";

/// J103-UM3: what an `[[async_callback]]` parameter is handed must be awaitable on the host's loop.
const HOST_CALLBACK_VALUE_REFUSAL: &str = "host callback that is not an async arrow, an async arrow held in a const or a kept async function (the host awaits what it is handed)";

/// J103-UM3: an async arrow a `const` of a non-kept function holds for a host callback.
pub(super) const HOST_ARROW_READ_REFUSAL: &str = "async arrow held for a host callback read anywhere but as a host callback, the callee of await or a Promise-callable argument of a kept call in a kept body";

/// J103-UM3: a Promise-callable binding a kept function hands on: it may hold an `async def`.
pub(super) const KEPT_BINDING_ESCAPE_REFUSAL: &str = "Promise-callable binding handed on from a kept function to anything but a kept call (an erased callee would call it without awaiting the coroutine)";

/// J103-UM4: a held field (a Promise-callable binding a class keeps for its kept methods) read
/// anywhere else.
pub(super) const HELD_FIELD_REFUSAL: &str = "member holding a Promise-callable binding for a class's kept methods read anywhere but in those kept methods (elsewhere it would be called without awaiting the coroutine)";

/// J105-AS1: an `await` the package-mode lowering would have to write inside a lambda.
const PM_AWAIT_IN_LAMBDA_REFUSAL: &str =
    "await inside an expression the lowering writes as a lambda (await it in its own statement)";

/// J103-C1: the refusal of an async arrow (a module `const`, a callback, a local).
pub(super) const ASYNC_ARROW_REFUSAL: &str =
    "async arrow function (declare an async function instead)";

/// J103-C1: the refusal of a binding annotated `Promise<T>`.
pub(super) const PROMISE_TYPED_REFUSAL: &str =
    "Promise-typed binding (an async call is awaited where it is made)";

/// J103-C1: the refusal of an async member (`ModuleCtx::async_members`) read but not called.
pub(super) const ASYNC_MEMBER_REFUSAL: &str =
    "async member read as a value (it may only be called, as the operand of await)";

/// J103-CX: the refusal of a Promise-callable binding (`Lowerer::async_locals`) read as a value
/// where no `async_read_ok` place allows it.
pub(super) const ASYNC_BINDING_REFUSAL: &str =
    "Promise-callable binding read as a value (it may only be called, as the operand of await)";

/// J103-CX: the refusal of an object type, written inside a body, with a member answering a
/// `Promise` that no module-level declaration of the call names (`async_members`).
const INLINE_ASYNC_REFUSAL: &str =
    "async member of an object type written inside a function (declare the type at module level)";

/// J105-PT2: a promise returned where a `try` still guards the `return`: JS does not wait for it
/// there (no `catch` sees its rejection, a `finally` runs before it settles).
const TAIL_IN_TRY_REFUSAL: &str = "return of an async call inside a try (its rejection is not caught there and a finally does not wait for it: return await it, or return it after the try)";

/// J105-PT2: an erased async arrow named by a function written before the `const` holding it.
const ARROW_EARLY_REFUSAL: &str =
    "async arrow function named before the const that holds it (declare the const first)";

/// J105-PT2: what a `return` in `t` is still guarded by: its block, and with a `finally` its
/// `catch` too. A `return` in the `finally` itself, or in a `catch` with none, leaves `t`.
pub(super) fn guarded_by_try(t: &TryStatement<'_>) -> (Span, &'static str) {
    let span = match &t.finalizer {
        Some(f) => Span::new(t.block.span.start, f.span.start),
        None => t.block.span,
    };
    (span, TAIL_IN_TRY_REFUSAL)
}

/// J105-PT2: a `for...of` a `return` leaves closes its generator before the promise returned
/// settles: asked only where a generator of the call has a `finally` to run (`gen_closes`).
const TAIL_IN_LOOP_REFUSAL: &str = "return of an async call inside a for...of that may close a generator (its finally does not wait for the call: return await it, or return it after the loop)";

pub(super) fn guarded_by_loop(f: &ForOfStatement<'_>) -> (Span, &'static str) {
    (f.body.span(), TAIL_IN_LOOP_REFUSAL)
}

/// J103-UM1: how the function body being lowered treats an `await` of a kept function.
#[derive(Clone, Copy, Default, PartialEq)]
pub(super) enum AsyncMode {
    /// Erased (R1): `await` of a kept function is refused.
    #[default]
    Erased,
    /// `async def`: `await` of a kept function stays `await`.
    Kept,
    /// Erased, and `await` of a kept function is `_js_run_sync(...)`.
    Boundary,
}
impl<'s> Lowerer<'s> {
    /// J105-PT2: `e` is what the function being lowered returns. In an erased async function an
    /// async call there (`e`, or a branch of a conditional `e`) is lowered as if awaited: nothing
    /// of the function runs after it, so `return f()` and `return await f()` differ only inside a
    /// `try` (`tail_call`). A kept function's `return` is as before.
    pub(super) fn note_tail_calls(&mut self, e: &Expression<'_>) {
        if self.ctx.promise_model
            || self.in_kept()
            || self.async_ret_depth != Some((self.rets.len(), false))
        {
            return;
        }
        self.note_answer(e);
    }

    /// J105-PT3: a promise made at `e`, or at a branch of a conditional `e`, is awaited by whoever
    /// called the erased function that answers it.
    fn note_answer(&mut self, e: &Expression<'_>) {
        match strip(e) {
            Expression::CallExpression(c) => {
                self.promise_slots.insert(c.span);
            }
            Expression::NewExpression(n) => {
                self.promise_slots.insert(n.span);
            }
            Expression::ConditionalExpression(c) => {
                self.note_answer(&c.consequent);
                self.note_answer(&c.alternate);
            }
            _ => {}
        }
    }

    /// J105-PT2: why the async call at `span` may not be returned there, if a statement of the
    /// function being lowered still does something after the `return` (`Breaks::guards`).
    fn open_guard(&self, span: Span) -> Option<&'static str> {
        let holds = |g: &Span| g.start <= span.start && span.end <= g.end;
        self.breaks
            .guards
            .iter()
            .find(|(g, _)| holds(g))
            .map(|(_, why)| *why)
    }

    /// J105-PT2: the erased async call `c` where `note_tail_calls` found it; `None` elsewhere.
    pub(super) fn tail_call(&mut self, c: &CallExpression<'_>) -> Option<Py> {
        if self.in_kept() || !self.promise_slots.contains(&c.span) {
            return None;
        }
        if let Some(why) = self.open_guard(c.span) {
            return Some(self.refuse(c.span, why));
        }
        // The function does not settle at its call, as one that awaits does not.
        if !self.ctx.kept_fns.is_empty()
            && let Some((f, _)) = &self.cur_fn
        {
            self.observed.awaiting.insert(f.clone());
        }
        let saved = self.awaited_call.replace(c.span);
        let value = self.call(c);
        self.awaited_call = saved;
        Some(self.value_call(&c.callee, &value).unwrap_or(value))
    }

    /// J103-UX3 (M2): erased, the await of a call through a VALUE (a Promise-callable parameter, a
    /// field, a local) is the call itself. In a host file that keeps functions that value may be an
    /// `async def` (the one a kept chain is handed): its coroutine is run to its end where a
    /// boundary awaits it (`_js_cross`: the boundary's row names the crossing), and refused
    /// anywhere else (`_js_erased`), never left un-awaited.
    pub(super) fn value_call(&self, callee: &Expression<'_>, value: &Py) -> Option<Py> {
        if !self.calls_a_value(callee) {
            return None;
        }
        if !self.ctx.mixed {
            // J105-PT3: with no kept function, a caller's option may still be an `async def`
            // (`_js_erased` refuses its coroutine by name) or answer a thenable (`await` adopts
            // it). Asked only of what a choice filled (`chosen`): any other call is as written.
            if !self.erases_values() || !self.is_chosen(callee) {
                return None;
            }
            return Some(Py::atom(format!("_js_adopt(_js_erased({}))", value.code)));
        }
        let depth = self.rets.len();
        let crossing = matches!(
            self.async_fn,
            Some((AsyncMode::Boundary, at, ..)) if at == depth
        );
        let helper = if crossing { "_js_cross" } else { "_js_erased" };
        Some(Py::atom(format!("{helper}({})", value.code)))
    }

    /// J105-FM3 (CMR M2): what `return e` answers, `e` lowered to `value`: an async function's
    /// promise adopts a thenable returned.
    pub(super) fn async_answer(&self, e: &Expression<'_>, value: Py) -> String {
        match self.async_ret_depth {
            Some((depth, kept))
                if depth == self.rets.len()
                    && may_be_thenable(e, &value)
                    && !matches!(strip(e), Expression::CallExpression(c)
                        if self.is_async_callee(&c.callee)) =>
            {
                let helper = if kept { "_js_kept_return" } else { "_js_adopt" };
                format!("{helper}({})", value.code)
            }
            _ => value.code,
        }
    }

    /// J105-PT2: `Promise.resolve(v)` as the operand of `await`, or returned (`note_tail_calls`), in
    /// an erased function: `v`, whose thenable the `await` or the `return` adopts. `None` for any
    /// other static, place or argument list.
    pub(super) fn promise_resolve(&mut self, c: &CallExpression<'_>, name: &str) -> Option<Py> {
        let awaited = self.awaited_call == Some(c.span);
        if name != "resolve"
            || self.in_kept()
            || !(awaited || self.promise_slots.contains(&c.span))
            || c.arguments.len() > 1
        {
            return None;
        }
        let Some(arg) = c.arguments.first() else {
            return Some(Py::atom("_JS_UNDEFINED"));
        };
        let arg = arg.as_expression()?;
        let value = self.expr(arg);
        if !awaited
            && may_be_thenable(arg, &value)
            && let Some(why) = self.open_guard(c.span)
        {
            return Some(self.refuse(c.span, why));
        }
        Some(value)
    }

    /// J105-PT2: an async arrow may be a value here: written where a Promise-callable one is taken
    /// (`allow_async_read`), so every call of it is awaited. Not where the host file keeps
    /// functions: a kept one may run it beside other work, and an erased body runs at once.
    pub(super) fn erased_arrow_ok(&self, a: &ArrowFunctionExpression<'_>) -> bool {
        !self.in_kept() && !self.ctx.mixed && self.async_read_ok.contains(&a.span)
    }

    /// J105-PT3: `let ask = options.fetch ?? fetchIndex` (`makes_async_value`): held to the rule of
    /// `hold_erased_arrow`, and its calls checked (`value_call`).
    pub(super) fn hold_async_value(&mut self, id: &BindingIdentifier<'_>) {
        self.hold_erased_arrow(id);
        let (owner, name, at) = self.decl_key(id);
        self.async_locals.insert((owner, chosen(&name), at));
    }

    /// J105-PT3: `callee` is a binding or a member a choice of Promise-callable values filled.
    fn is_chosen(&self, callee: &Expression<'_>) -> bool {
        match strip(callee) {
            e @ Expression::Identifier(_) => self
                .declared_key(e)
                .is_some_and(|(o, name, at)| self.async_locals.contains(&(o, chosen(&name), at))),
            Expression::StaticMemberExpression(m) => self
                .ctx
                .async_members
                .contains(&chosen(m.property.name.as_str())),
            _ => false,
        }
    }

    /// J105-PT2: `const f = async (...) => ...` in a function that is not kept: a call of `f` is an
    /// async call, as one of a binding annotated Promise-callable is. (Where the host file keeps
    /// functions the arrow is refused: `nested_def_closure`.)
    pub(super) fn hold_erased_arrow(&mut self, id: &BindingIdentifier<'_>) {
        let key = self.decl_key(id);
        // A function above the `const` was lowered before `f` was known to be async.
        let name = id.name.to_string();
        let above = Span::new(if key.0 == MODULE { 0 } else { key.0 }, id.span.start);
        let early = self
            .places(above, std::iter::once(&name))
            .iter()
            .any(|t| self.site_at(&name, t.at) == key.2);
        if early {
            self.refuse(id.span, ARROW_EARLY_REFUSAL);
        }
        self.async_locals.insert(key);
    }

    /// J103-CX: refuse an object type in `t` whose member answering a `Promise` is not among the
    /// call's `async_members` (each module-level declaration's are; one written in a body is not).
    pub(super) fn check_inline_async(&mut self, t: &TSType<'_>, span: Span) {
        let mut found = BTreeSet::new();
        let promise_fns = &self.ctx.promise_fns;
        types::promise_members(t, &|n| promise_fns.contains(n), &mut found);
        if found.iter().any(|m| !self.ctx.async_members.contains(m)) {
            self.refuse(span, INLINE_ASYNC_REFUSAL);
        }
    }

    /// J103-CX: each argument handed to a parameter of `callee` (a module-level function or class
    /// of the call) annotated Promise-callable (`ModuleCtx::promise_params`) may be read there.
    /// J103-UM3: in a kept body, a name handed to a kept call (`kept`) may hold an `async def`
    /// (`kept_args`); one handed to anything else is refused (`kept_escape`).
    /// J103-UM4: `held` names the parameters of a constructor stored into a held field (a kept
    /// method awaits it): a kept body may hand a binding there as to a kept call.
    pub(super) fn allow_promise_args(
        &mut self,
        callee: &str,
        args: &[Argument<'_>],
        kept: bool,
        held: Option<&BTreeSet<usize>>,
    ) {
        // J103-UM5: an import bound under another name (`import { render as r }`) is the
        // function its module declares.
        let declared = self
            .imported_from
            .get(callee)
            .map_or(callee, |(_, name)| name.as_str());
        let Some(flags) = self.ctx.promise_params.get(declared).cloned() else {
            return;
        };
        for (at, (arg, ok)) in args.iter().zip(flags).enumerate() {
            if let (true, Some(e)) = (ok, arg.as_expression()) {
                self.allow_async_read(e);
                if self.in_kept() {
                    self.mark_names(e, kept || held.is_some_and(|h| h.contains(&at)));
                }
            }
        }
    }

    /// J103-UM3: the names `e` evaluates to (itself, or either branch of a conditional) go to
    /// `kept_args` (`kept`) or `kept_escape`.
    pub(super) fn mark_names(&mut self, e: &Expression<'_>, kept: bool) {
        match strip(e) {
            Expression::Identifier(id) => {
                if kept {
                    self.kept_args.insert(id.span);
                } else {
                    self.kept_escape.insert(id.span);
                }
            }
            Expression::ConditionalExpression(c) => {
                self.mark_names(&c.consequent, kept);
                self.mark_names(&c.alternate, kept);
            }
            _ => {}
        }
    }

    /// J103-CX: `e`, a name or a member, may be read here though it is Promise-callable.
    /// J103-UM3: so may either branch of a conditional `e` (each is the value handed on).
    pub(super) fn allow_async_read(&mut self, e: &Expression<'_>) {
        match strip(e) {
            Expression::Identifier(id) => {
                self.async_read_ok.insert(id.span);
            }
            Expression::StaticMemberExpression(m) => {
                self.async_read_ok.insert(m.span);
            }
            // J105-PT2: an async arrow written there (`erased_arrow_ok`).
            Expression::ArrowFunctionExpression(a) => {
                self.async_read_ok.insert(a.span);
                // J105-PT3: what a sync one answers is awaited where it is called.
                if !a.r#async
                    && self.erases_values()
                    && let Some(body) = a.body.as_expression()
                {
                    self.note_answer(body);
                }
            }
            Expression::ConditionalExpression(c) => {
                self.allow_async_read(&c.consequent);
                self.allow_async_read(&c.alternate);
            }
            // J105-PT3: either operand is the value handed on (`options.sleep ?? sleep`).
            Expression::LogicalExpression(l) if self.erases_values() => {
                self.allow_async_read(&l.left);
                self.allow_async_read(&l.right);
            }
            _ => {}
        }
    }

    /// J105-PT3: an object literal among `args` may hold a Promise-callable value under a name
    /// whose every call is an async call (`async_members`), as a member assigned one may.
    pub(super) fn allow_promise_props(&mut self, args: &[Argument<'_>]) {
        if self.ctx.async_members.is_empty() || !self.erases_values() {
            return;
        }
        for arg in args {
            let Some(Expression::ObjectExpression(o)) = arg.as_expression().map(strip) else {
                continue;
            };
            for p in &o.properties {
                if let ObjectPropertyKind::ObjectProperty(p) = p
                    && !p.computed
                    && property_key_name(&p.key)
                        .is_some_and(|k| self.ctx.async_members.contains(&k))
                {
                    self.allow_async_read(&p.value);
                }
            }
        }
    }

    /// J105-PT3: a Promise-callable value is the plain function that answers what its promise
    /// settles with: erased code of a host file that keeps no function (a kept one may run the
    /// value beside other work, and its call may be a coroutine).
    pub(super) fn erases_values(&self) -> bool {
        !self.ctx.promise_model && !self.ctx.mixed && !self.in_kept()
    }

    /// J105-PT3: `init` makes an unannotated `const` or `let` Promise-callable: a member so typed,
    /// or a `??`, `||`, `&&` or conditional with a branch that is one, an async function or an
    /// async arrow. Every call of the binding is then held to the await rule
    /// (`hold_async_value`). A bare name is not taken: annotate its alias.
    pub(super) fn makes_async_value(&self, init: &Expression<'_>) -> bool {
        self.erases_values()
            && !matches!(
                strip(init),
                Expression::Identifier(_) | Expression::ArrowFunctionExpression(_)
            )
            && self.may_be_async_value(init)
    }

    fn may_be_async_value(&self, e: &Expression<'_>) -> bool {
        match strip(e) {
            Expression::Identifier(id) => {
                let name = id.name.as_str();
                self.is_async_local(id) || !self.is_scoped(name) && self.async_fns.contains(name)
            }
            Expression::StaticMemberExpression(m) => {
                let name = m.property.name.as_str();
                self.ctx.async_members.contains(name)
                    && !self.ctx.class_methods.contains(name)
                    && !self.declared_sync(&m.object, name, false)
            }
            Expression::ArrowFunctionExpression(a) => a.r#async,
            Expression::LogicalExpression(l) => {
                self.may_be_async_value(&l.left) || self.may_be_async_value(&l.right)
            }
            Expression::ConditionalExpression(c) => {
                self.may_be_async_value(&c.consequent) || self.may_be_async_value(&c.alternate)
            }
            _ => false,
        }
    }

    /// J105-PT3: the sleep promise, `new Promise((r) => setTimeout(r, ms))` (or with the call as
    /// the one statement of a block), where erased code awaits or returns it (`promise_slots`):
    /// wait `ms` milliseconds as a timer counts them (`_js_p_delay`), then `undefined`. `None` for
    /// any other executor or place.
    pub(super) fn sleep_promise(&mut self, n: &NewExpression<'_>, awaited: bool) -> Option<Py> {
        if !self.erases_values()
            || !(awaited || self.promise_slots.contains(&n.span))
            || !self.names_global("setTimeout")
            || !self.names_global("Promise")
            || !matches!(strip(&n.callee), Expression::Identifier(id) if id.name == "Promise")
        {
            return None;
        }
        let [arg] = n.arguments.as_slice() else {
            return None;
        };
        let Expression::ArrowFunctionExpression(a) = strip(arg.as_expression()?) else {
            return None;
        };
        let ([param], None, false) = (a.params.items.as_slice(), &a.params.rest, a.r#async) else {
            return None;
        };
        let BindingPattern::BindingIdentifier(resolve) = &param.pattern else {
            return None;
        };
        let body = match &a.body {
            ArrowFunctionBody::FunctionBody(b) => match b.statements.as_slice() {
                [Statement::ExpressionStatement(s)] if b.directives.is_empty() => &s.expression,
                _ => return None,
            },
            other => other.as_expression()?,
        };
        let Expression::CallExpression(timer) = strip(body) else {
            return None;
        };
        let (Expression::Identifier(set), [callback, ms]) =
            (strip(&timer.callee), timer.arguments.as_slice())
        else {
            return None;
        };
        let ms = ms.as_expression()?;
        let name = resolve.name.as_str();
        // `r` is the timer's callback and nothing else: `ms` may not name it.
        if param.initializer.is_some()
            || timer.optional
            || set.name != "setTimeout"
            || name == "setTimeout"
            || !matches!(callback.as_expression().map(strip), Some(Expression::Identifier(id)) if id.name == name)
            || self.code_text(ms.span()).contains('\\')
            || self
                .code_text(ms.span())
                .split(|c: char| !(c.is_alphanumeric() || matches!(c, '_' | '$')))
                .any(|word| word == name)
        {
            return None;
        }
        // An executor that throws rejects the promise: in a guarded `try` that escapes the catch.
        if !awaited && let Some(why) = self.open_guard(n.span) {
            return Some(self.refuse(n.span, why));
        }
        let ms = self.expr(ms);
        Some(Py::atom(format!(
            "(_js_sleep_ms(_js_helper(\"_js_p_delay\")(_js_to_primitive({}))), _JS_UNDEFINED)[1]",
            ms.code
        )))
    }

    /// J103-CX (review F6): the receiver's declared type makes `name` a property holding a sync
    /// function (`types::TypeDecls::sync_fns`), where TypeScript lets no async callable or async
    /// method stand: the async-member rule does not hold it. With `method_too`, it is no method
    /// read as a value either, unless a builtin, compiled class or adapter class has a sync method
    /// so named (one of those could stand there).
    pub(super) fn declared_sync(
        &self,
        object: &Expression<'_>,
        name: &str,
        method_too: bool,
    ) -> bool {
        let declared = self
            .declared_key(object)
            .and_then(|key| self.declared_sync.get(&key))
            .is_some_and(|props| props.contains(name));
        declared
            && !(method_too
                && (is_js_method_name(name)
                    || is_method_row(name)
                    || self.ctx.sync_methods.contains(name)))
    }

    /// J103-U5 (row 5): the receiver's declared type is one or more classes (compiled, or a class
    /// adapter row's, read from its module), each NOMINAL (a `private` / `protected` / `#` member,
    /// so TypeScript lets only its instances and its subclasses' stand there), each declaring
    /// `name` as its own sync method, and no class of the call or of those modules that extends
    /// one of them (by name, directly or not) declares `name` async: a call `r.name()` is then a
    /// sync call, outside the async-member set. CX-8 (`declared_sync`) is the property half.
    fn sync_receiver(&self, object: &Expression<'_>, name: &str) -> bool {
        let Some(classes) = self.decl_of(object).classes else {
            return false;
        };
        !classes.is_empty()
            && classes.iter().all(|key| {
                let class = key.rsplit('#').next().unwrap_or_default();
                self.ctx.class_infos.get(key).is_some_and(|info| {
                    info.nominal
                        && info.sync_methods.contains(name)
                        && !self
                            .ctx
                            .async_overrides
                            .contains(&(class.to_string(), name.to_string()))
                        && !self
                            .ctx
                            .async_overrides
                            .contains(&("*".to_string(), name.to_string()))
                })
            })
    }

    /// J103-UX (F3): a top-level `const` of `stmts` bound to a promise (`is_promise_expr`, plus
    /// what the block itself makes one before it: a promise `const` read as an alias, the call
    /// of an async arrow it holds in a `const`, a chain on either).
    pub(super) fn block_holds_promise(&self, stmts: &[Statement<'_>]) -> bool {
        let mut arrows: HashSet<&str> = HashSet::new();
        let mut promises: HashSet<&str> = HashSet::new();
        let mut found = false;
        for s in stmts {
            let Statement::VariableDeclaration(v) = s else {
                continue;
            };
            if v.kind != VariableDeclarationKind::Const {
                continue;
            }
            for d in &v.declarations {
                let (BindingPattern::BindingIdentifier(id), Some(init)) = (&d.id, &d.init) else {
                    continue;
                };
                if let Expression::ArrowFunctionExpression(a) = strip(init)
                    && a.r#async
                {
                    arrows.insert(id.name.as_str());
                } else if self.promise_init(init, &arrows, &promises) {
                    promises.insert(id.name.as_str());
                    found = true;
                }
            }
        }
        found
    }

    fn promise_init(
        &self,
        e: &Expression<'_>,
        arrows: &HashSet<&str>,
        promises: &HashSet<&str>,
    ) -> bool {
        match strip(e) {
            Expression::Identifier(id) if promises.contains(id.name.as_str()) => true,
            Expression::CallExpression(c) => match strip(&c.callee) {
                Expression::Identifier(id) if arrows.contains(id.name.as_str()) => true,
                Expression::StaticMemberExpression(m)
                    if matches!(m.property.name.as_str(), "then" | "catch" | "finally")
                        && self.promise_init(&m.object, arrows, promises) =>
                {
                    true
                }
                _ => self.is_promise_expr(e),
            },
            _ => self.is_promise_expr(e),
        }
    }

    /// J103-UM2: `for await (const x of it)` in a kept function: `_JsForAwait` over an array
    /// literal (its members observed) or a call's answer (a list, or an async iterator), each step
    /// awaited as JS awaits it, and an iterator left early (break, return, a throw in the body)
    /// closed by the `async with` it is entered by (`__aexit__`: no `await` in an `except` or a
    /// `finally`, which mypyc 2.4.1 compiles losing the exception being handled).
    pub(super) fn for_await(
        &mut self,
        f: &ForOfStatement<'_>,
        indent: usize,
        out: &mut Vec<String>,
    ) {
        let p = pad(indent);
        self.note_concurrent();
        let ForStatementLeft::VariableDeclaration(v) = &f.left else {
            self.refuse(f.left.span(), "for await over anything but a const name");
            return;
        };
        let id = match (v.kind, v.declarations.as_slice()) {
            (VariableDeclarationKind::Const, [d]) => match &d.id {
                BindingPattern::BindingIdentifier(id) => id,
                _ => {
                    self.refuse(v.span, "for await over anything but a const name");
                    return;
                }
            },
            _ => {
                self.refuse(v.span, "for await over anything but a const name");
                return;
            }
        };
        // The call's name as V8 prints it in its TypeError (`f(...)`), None for an array literal.
        let call = match strip(&f.right) {
            Expression::ArrayExpression(array) => {
                for element in &array.elements {
                    if let Some(e) = element.as_expression() {
                        self.promise_slots.insert(strip(e).span());
                    }
                }
                "None".to_string()
            }
            Expression::CallExpression(c) => {
                py_str(&format!("{}(...)", self.text(c.callee.span())))
            }
            other => {
                self.refuse(
                    other.span(),
                    "for await over anything but an array literal or a call",
                );
                return;
            }
        };
        self.awaits_items(&f.right);
        let right = self.expr(&f.right);
        self.unobserved_before(f.span);
        let n = self.tmp;
        self.tmp += 1;
        let it = format!("_js_l{n}");
        let name = self.local_py(id.name.as_str());
        self.bind(id.name.as_str(), Fact::default());
        if let Some(key) = self.var_key(id.name.as_str()) {
            self.consts.insert(key);
        }
        out.push(format!(
            "{p}async with _JsForAwait({}, {call}) as {it}:",
            right.code
        ));
        out.push(format!("{p}    while True:"));
        out.push(format!("{p}        {name} = await {it}.next()"));
        out.push(format!("{p}        if {name} is _JS_DONE:"));
        out.push(format!("{p}            break"));
        self.breaks.push(BreakTarget::Loop);
        self.body(&f.body, indent + 2, out);
        self.breaks.pop();
    }

    /// J105-AS2 (async-model.md 6): `for await (const x of it)` in a package-mode async body (a
    /// generator): GetIterator async (`_js_p_fa_open`), each step's `next()` awaited
    /// (`(yield ...)`), its result checked (`_js_p_fa_step`). Left by a `break`, a `return` or a
    /// generator's return, the iterator's `return()` is awaited and its answer checked
    /// (`finally`); left by a JS throw, it is awaited and whatever it does dropped (`except`). A
    /// body dropped while suspended (GeneratorExit) closes nothing, as JS never resumes it.
    pub(super) fn pm_for_await(
        &mut self,
        f: &ForOfStatement<'_>,
        indent: usize,
        out: &mut Vec<String>,
    ) {
        let p = pad(indent);
        // The head: one name, or an array pattern of names and holes (`[k, v]`, read through the
        // value's iterator, `_js_destructure`).
        let mut bound: Vec<(String, Option<String>)> = Vec::new();
        match &f.left {
            ForStatementLeft::VariableDeclaration(v)
                if v.kind != VariableDeclarationKind::Var && v.declarations.len() == 1 =>
            {
                match &v.declarations[0].id {
                    BindingPattern::BindingIdentifier(id) => {
                        bound.push((id.name.to_string(), None))
                    }
                    BindingPattern::ArrayPattern(pattern) if pattern.rest.is_none() => {
                        for element in &pattern.elements {
                            match element {
                                Some(BindingPattern::BindingIdentifier(id)) => {
                                    bound.push((id.name.to_string(), Some(String::new())))
                                }
                                None => bound.push((String::new(), Some(String::new()))),
                                _ => {
                                    self.refuse(v.span, "for await with this destructuring head");
                                    return;
                                }
                            }
                        }
                    }
                    _ => {
                        self.refuse(v.span, "for await with this destructuring head");
                        return;
                    }
                }
            }
            other => {
                self.refuse(
                    other.span(),
                    "for await over anything but a const or let name",
                );
                return;
            }
        }
        // A generator function's call iterates here as in a for-of (J89-4a).
        self.generator_call_ok = matches!(strip(&f.right), Expression::CallExpression(_));
        self.awaits_items(&f.right);
        let right = self.expr(&f.right);
        self.generator_call_ok = false;
        let (text, call) = iter_operand_text(&f.right);
        let n = self.tmp;
        self.tmp += 1;
        let rec = format!("_js_fa{n}");
        let live = format!("_js_fa{n}x");
        let caught = format!("_js_fa{n}e");
        let closing = format!("_js_fa{n}c");
        let pattern = bound.first().is_none_or(|(_, p)| p.is_some());
        let mut names = Vec::new();
        for (js, _) in &bound {
            if js.is_empty() {
                names.push("_js_hole".to_string());
            } else {
                names.push(self.local_py(js));
                self.bind(js, Fact::default());
            }
        }
        self.pm_yields += 1;
        out.push(format!(
            "{p}{rec} = _js_p_fa_open({}, {text}, {call})",
            right.code
        ));
        out.push(format!("{p}{live} = False"));
        out.push(format!("{p}try:"));
        out.push(format!("{p}    while True:"));
        out.push(format!("{p}        {live} = False"));
        out.push(format!(
            "{p}        if _js_p_fa_step({rec}, (yield _js_p_fa_next({rec}))):"
        ));
        out.push(format!("{p}            break"));
        out.push(format!("{p}        {live} = True"));
        if pattern {
            out.push(format!(
                "{p}        {} = _js_destructure({rec}.value, {})",
                super::control::for_target(&names),
                names.len()
            ));
        } else {
            out.push(format!("{p}        {} = {rec}.value", names[0]));
        }
        let start = out.len();
        self.breaks.push(BreakTarget::Loop);
        self.body(&f.body, indent + 2, out);
        self.breaks.pop();
        if out.len() == start {
            out.push(format!("{p}        pass"));
        }
        out.push(format!("{p}except BaseException as {caught}:"));
        out.push(format!("{p}    if {live}:"));
        out.push(format!("{p}        {live} = False"));
        out.push(format!(
            "{p}        if _js_p_fa_exit({rec}, {caught}) == 1:"
        ));
        out.push(format!(
            "{p}            {closing} = _js_p_fa_close_quiet({rec})"
        ));
        out.push(format!("{p}            if {closing} is not None:"));
        out.push(format!("{p}                try:"));
        out.push(format!("{p}                    (yield {closing})"));
        out.push(format!("{p}                except Exception:"));
        out.push(format!("{p}                    pass"));
        out.push(format!(
            "{p}        elif _js_p_fa_exit({rec}, {caught}) == 2:"
        ));
        out.push(format!("{p}            {closing} = _js_p_fa_close({rec})"));
        out.push(format!("{p}            if {closing} is not None:"));
        out.push(format!(
            "{p}                _js_p_fa_closed((yield {closing}))"
        ));
        out.push(format!("{p}    raise"));
        out.push(format!("{p}finally:"));
        out.push(format!("{p}    if {live}:"));
        out.push(format!("{p}        {live} = False"));
        out.push(format!("{p}        {closing} = _js_p_fa_close({rec})"));
        out.push(format!("{p}        if {closing} is not None:"));
        out.push(format!("{p}            _js_p_fa_closed((yield {closing}))"));
    }

    /// J105-PT101: `m`, called, is a builtin's method (`split`) of a string: a literal, a template, or a binding
    /// annotated `string`, though a class or an interface of the program has an async method of the name.
    /// TypeScript lets no other value stand there, but `as any` does: `string_call` has the value checked.
    pub(super) fn string_receiver(&self, m: &StaticMemberExpression<'_>) -> bool {
        !m.optional
            && is_js_method_name(m.property.name.as_str())
            && match strip_parens(&m.object) {
                Expression::StringLiteral(_) | Expression::TemplateLiteral(_) => true,
                object => self
                    .declared_key(object)
                    .is_some_and(|key| self.declared_strings.contains(&key)),
            }
    }

    /// J105-PT101: the call of a method an async one shares its name with, on a binding annotated `string`: the
    /// value is a string or the call stops (`_js_string_receiver`; null and undefined are JS's TypeError), so an
    /// object handed over `as any`, whose method may be async, never runs erased.
    pub(super) fn string_call(&mut self, c: &CallExpression<'_>) -> Option<Py> {
        let Expression::StaticMemberExpression(m) = strip(&c.callee) else {
            return None;
        };
        let name = m.property.name.as_str();
        if self.ctx.promise_model
            || !self.ctx.async_members.contains(name)
            || !matches!(strip_parens(&m.object), Expression::Identifier(_))
            || !self.string_receiver(m)
            || self.substituted(&m.object).is_some()
        {
            return None;
        }
        let value = self.expr(&m.object);
        if value.is_str && !value.top {
            return None;
        }
        let checked = format!("_js_string_receiver({}, {})", py_str(name), value.code);
        self.chain_subst
            .push((strip_parens(&m.object).span(), checked));
        let called = self.call(c);
        self.chain_subst.pop();
        Some(called)
    }

    /// J103-C1: calling `callee` is an async call: a module-level async function or Promise
    /// adapter not shadowed, a binding annotated with a function type answering a `Promise`, a
    /// Promise adapter of a namespace-imported module, or a member any compiled module declares
    /// async (`ModuleCtx::async_members`, by name whatever the receiver: the subset has no type
    /// checker to tell receivers apart, so a same-named member elsewhere is checked too).
    pub(super) fn is_async_callee(&self, callee: &Expression<'_>) -> bool {
        match strip(callee) {
            Expression::Identifier(id) => {
                let name = id.name.as_str();
                if self.is_async_local(id) {
                    return true;
                }
                // J103-UM2: an async arrow a kept function holds in a const.
                if self.holds(&self.kept_locals, id) {
                    return true;
                }
                if self.is_scoped(name) {
                    return false;
                }
                self.async_fns.contains(name)
                    || (!self.globals.contains_key(name)
                        && self.ctx.adapters.global(name).is_some_and(|a| a.promise))
            }
            Expression::StaticMemberExpression(m) => {
                let name = m.property.name.as_str();
                if let Expression::Identifier(ns) = strip(&m.object)
                    && !self.is_scoped(ns.name.as_str())
                    && let Some(module) = self.namespaces.get(ns.name.as_str())
                    && self
                        .ctx
                        .adapters
                        .import(module, name)
                        .is_some_and(|a| a.promise)
                {
                    return true;
                }
                (self.ctx.async_members.contains(name)
                    && !self.declared_sync(&m.object, name, false)
                    // J103-U5 (row 5): a receiver declared a nominal class whose `name` is sync.
                    && !self.sync_receiver(&m.object, name)
                    && !self.string_receiver(m))
                    // J103-UM4: a kept method (an adapter class's too).
                    || !matches!(self.method_dispatch(m), Dispatch::Plain)
            }
            _ => false,
        }
    }

    /// J103-UM1: calling `callee` runs a kept function: a name of `kept_callees` not shadowed, or
    /// a kept adapter of a namespace-imported module.
    pub(super) fn is_kept_callee(&self, callee: &Expression<'_>) -> bool {
        match strip(callee) {
            Expression::Identifier(id) => {
                let name = id.name.as_str();
                // J103-UM2: an async arrow a kept function holds in a const.
                if self.holds(&self.kept_locals, id) {
                    return true;
                }
                !self.is_scoped(name) && self.kept_callees.contains(name)
            }
            Expression::StaticMemberExpression(m) => {
                if let Expression::Identifier(ns) = strip(&m.object)
                    && !self.is_scoped(ns.name.as_str())
                    && let Some(module) = self.namespaces.get(ns.name.as_str())
                {
                    return self
                        .ctx
                        .kept_adapters
                        .contains(&(module.clone(), m.property.name.to_string()));
                }
                // J103-UM4: a method every implementation of which is kept.
                matches!(self.method_dispatch(m), Dispatch::Kept)
            }
            _ => false,
        }
    }

    /// J103-UM5: some class of the call emits its kept method `name` under the private name
    /// (a public method of an exported class): a kept call of `.name` goes through
    /// `_js_invoke_kept`, which finds the body under either name on the receiver's class.
    pub(super) fn kept_by_private_name(&self, name: &str) -> bool {
        self.ctx.public_kept.keys().any(|(_, n)| n == name)
    }

    /// J103-UM4: the class key (`<module>#<Class>`) of a class name in scope here.
    pub(super) fn class_key(&self, name: &str) -> Option<String> {
        if self.is_scoped(name) {
            return None;
        }
        if let Some((module, exported)) = self.imported_from.get(name) {
            return Some(format!("{module}#{exported}"));
        }
        self.classes
            .contains_key(name)
            .then(|| format!("{}#{name}", self.ctx.path))
    }

    /// J103-UM2: lexically inside a kept function (its body, or a callback nested in it).
    pub(super) fn in_kept(&self) -> bool {
        matches!(self.async_fn, Some((AsyncMode::Kept, ..)))
    }

    /// J103-UM2: the body being lowered uses a concurrent form: observed for the fixpoint, and it
    /// needs an event loop.
    pub(super) fn note_concurrent(&mut self) {
        if let Some((f, _)) = &self.cur_fn {
            self.observed.concurrent.insert(f.clone());
        }
        if let Some((_, _, _, n)) = &mut self.async_fn {
            *n += 1;
        }
    }

    /// J103-UM2: the module function being lowered calls the module's kept function `callee`.
    pub(super) fn note_kept_edge(&mut self, callee: &Expression<'_>) {
        // J103-UM4: a kept method runs work at once (`in_kept_method`), so does a kept body that
        // awaits one.
        if matches!(strip(callee), Expression::StaticMemberExpression(_)) && self.in_kept() {
            self.note_concurrent();
            return;
        }
        // J103-UM5: a kept export of another module runs work at once (as a kept method), so
        // does a kept body that awaits one.
        if let Expression::Identifier(id) = strip(callee)
            && !self.is_scoped(id.name.as_str())
            && self.kept_imports.contains_key(id.name.as_str())
            && self.in_kept()
        {
            self.note_concurrent();
            return;
        }
        if let Expression::Identifier(id) = strip(callee)
            && !self.is_scoped(id.name.as_str())
            && self.ctx.kept_fns.contains(id.name.as_str())
            && let Some((f, _)) = &self.cur_fn
        {
            self.observed
                .kept_edges
                .insert((f.clone(), id.name.to_string()));
        }
    }

    /// J103-UM2: a concurrent form refused in an async function with no kept row names the row
    /// that would run it at once.
    pub(super) fn keep_hint(&self, base: &str) -> String {
        match (&self.cur_fn, self.async_fn) {
            (Some((f, true)), None | Some((AsyncMode::Boundary, ..))) => format!(
                "{base}; to run work at once, give {f} and the async functions it starts async_kept rows"
            ),
            _ => base.to_string(),
        }
    }

    /// J103-UM2: `e` answers a promise in a kept function: a kept call, a promise held in a
    /// `const`, `Promise.all` / `allSettled` / `race` / `any`, or a `.then` / `.catch` /
    /// `.finally` chain on one.
    pub(super) fn is_promise_expr(&self, e: &Expression<'_>) -> bool {
        match strip(e) {
            Expression::CallExpression(c) => {
                if self.is_kept_callee(&c.callee) {
                    return true;
                }
                let Expression::StaticMemberExpression(m) = strip(&c.callee) else {
                    return false;
                };
                let name = m.property.name.as_str();
                if matches!(strip(&m.object), Expression::Identifier(id) if id.name == "Promise" && self.names_global("Promise"))
                {
                    return matches!(name, "all" | "allSettled" | "race" | "any");
                }
                matches!(name, "then" | "catch" | "finally") && self.is_promise_expr(&m.object)
            }
            Expression::Identifier(id) => self.holds(&self.promise_locals, id),
            _ => false,
        }
    }

    /// J103-UM2: calling `callee` runs an erased async function of this module whose body holds
    /// no `await` (nor a crossing): it settles at the call on Node as in Python.
    fn erased_quiet(&self, callee: &Expression<'_>) -> bool {
        let Expression::Identifier(id) = strip(callee) else {
            return false;
        };
        let name = id.name.as_str();
        !self.is_scoped(name)
            && self.sigs.contains_key(name)
            && !self.ctx.boundary_fns.contains(name)
            && !self.assume.awaiting.contains(name)
    }

    /// J103-UM2: `await e` in a kept function that runs work at once: `(await _js_await(e))`, one
    /// loop turn after `e` settles as in JS; a kept call awaited at once is started first.
    pub(super) fn concurrent_await(&mut self, a: &AwaitExpression<'_>) -> Py {
        let open = match self.async_fn {
            Some((_, _, open, _)) => open,
            None => 0,
        };
        if self.lambda_caps.len() > open {
            return self.refuse(a.span, CONCURRENT_IN_LAMBDA_REFUSAL);
        }
        let operand = strip(&a.argument);
        let mut kept = false;
        let mut binding = false;
        if let Expression::CallExpression(c) = operand
            && self.is_async_callee(&c.callee)
        {
            kept = self.is_kept_callee(&c.callee);
            binding = !kept && self.is_promise_binding(&c.callee);
            if !kept && !binding && !self.erased_quiet(&c.callee) {
                return self.refuse(a.span, CONCURRENT_ERASED_AWAIT_REFUSAL);
            }
        }
        let saved = self.awaited_call.take();
        if let Expression::CallExpression(c) = operand {
            self.awaited_call = Some(c.span);
            if kept {
                self.note_kept_edge(&c.callee);
            }
        }
        let value = self.expr(&a.argument);
        self.awaited_call = saved;
        self.unobserved_before(a.span);
        if let Some((_, _, _, n)) = &mut self.async_fn {
            *n += 1;
        }
        // J103-UM3: a Promise-callable binding may hold an `async def` (a host's, or one held for
        // a host callback) or a sync function a boundary's caller handed in: its call is started
        // when it answers a coroutine and awaited either way.
        let code = if kept {
            format!("_js_start({})", value.code)
        } else if binding {
            format!("_js_started({})", value.code)
        } else {
            value.code
        };
        Py::atom(format!("(await _js_await({code}))"))
    }

    /// J105-AS1: a `yield` the lowering wrote inside a `lambda` would make that lambda a
    /// generator, silently: the await is refused loudly instead (a safety net behind the
    /// `lambda_caps` check of `pm_await`).
    pub(super) fn pm_check_lambdas(&mut self, lines: &[String], span: Span) {
        let bad = lines.iter().any(|l| {
            l.find("lambda")
                .is_some_and(|at| l[at..].contains("(yield "))
        });
        if bad {
            self.refuse(span, PM_AWAIT_IN_LAMBDA_REFUSAL);
        }
    }

    /// GY1: the same for a `yield*` read as a value in a generator.
    pub(super) fn gen_check_lambdas(&mut self, lines: &[String], span: Span) {
        let bad = |l: &String| {
            let at = l.find("lambda");
            at.is_some_and(|at| l[at..].contains("(yield from "))
        };
        if lines.iter().any(bad) {
            self.refuse(span, "yield* read inside an expression lowered as a lambda");
        }
    }

    /// J105-ASX: `await e` at module level. In package mode the module, from the first statement
    /// that awaits on, is one async evaluation (Node runs an ES module's body so): the first round
    /// notes the statement and refuses (`Assume::tla_from`), the next lowers it as a `yield` of
    /// the evaluation's generator that records where it waits (`_JS_TLA.at`). A module of an
    /// import cycle stays refused: Node's evaluation order for a cycle that awaits is not modelled.
    pub(super) fn top_level_await(&mut self, a: &AwaitExpression<'_>) -> Py {
        if !self.ctx.promise_model {
            return self.refuse(a.span, "await outside an async function");
        }
        if self.ctx.ordered_cycle || !self.ctx.cyclic_imports.is_empty() {
            return self.refuse(a.span, "top-level await in a module of an import cycle");
        }
        if !self.tla_active {
            return self.top_level_await_refusal(a.span);
        }
        let open = self
            .pm_async
            .map_or(self.lambda_caps.len(), |(_, open)| open);
        if self.lambda_caps.len() > open {
            return self.refuse(a.span, PM_AWAIT_IN_LAMBDA_REFUSAL);
        }
        let value = self.expr(&a.argument);
        self.pm_yields += 1;
        self.pm_used = true;
        self.tla_used = true;
        let k = self.tla_site(a.span);
        Py::atom(format!("(yield _JS_TLA.at({k}, {}))", value.code))
    }

    /// J105-ASX: lowering is at module level (outside every function): a module-level item, or
    /// the body of a module-level statement (`_js_top<n>`).
    pub(super) fn module_level_await(&self) -> bool {
        self.rets.is_empty() || self.top_statement_rets == self.rets.len()
    }

    /// J105-ASX: the first round's top-level `await` (or `for await`): noted, so that the next
    /// round lowers the module from this statement on as its async evaluation; refused here.
    pub(super) fn top_level_await_refusal(&mut self, span: Span) -> Py {
        if self.ctx.ordered_cycle || !self.ctx.cyclic_imports.is_empty() {
            return self.refuse(span, "top-level await in a module of an import cycle");
        }
        let at = self.cur_top_start;
        self.observed.tla_seen = Some(self.observed.tla_seen.map_or(at, |s| s.min(at)));
        self.refuse(span, "await outside an async function")
    }

    /// J105-ASX: a top-level await site's index in `_JS_TLA`: its line, column and source line.
    pub(super) fn tla_site(&mut self, span: Span) -> usize {
        let start = span.start as usize;
        let line_start = self.src[..start].rfind('\n').map_or(0, |i| i + 1);
        let line_end = self.src[start..]
            .find('\n')
            .map_or(self.src.len(), |i| start + i);
        let line = self.src[..start].matches('\n').count() + 1;
        let col = self.src[line_start..start].chars().count();
        let text = self.src[line_start..line_end]
            .trim_end_matches('\r')
            .to_string();
        self.tla_sites.push((line, col, text));
        self.tla_sites.len() - 1
    }

    /// J105-ASX: the module's async evaluation: `tail`'s items, in order, as the body of the
    /// generator `_js_tla_body` (every module name they bind declared `global`), started by
    /// `_js_p_tla_start` where they stood. Run as a program, the module hands its evaluation to
    /// `_js_p_main`; imported, its import waits for the evaluation (Node's importer waits too).
    pub(super) fn tla_block(&mut self, tail: Vec<Vec<String>>) -> Vec<String> {
        let lines: Vec<String> = tail.join(&String::new());
        let names = tla_binds(&lines);
        let sites: Vec<String> = self
            .tla_sites
            .iter()
            .map(|(line, col, text)| format!("({line}, {col}, {})", py_str(text)))
            .collect();
        let mut out = vec![format!(
            "_JS_TLA = _js_p_tla_record({}, ({}{}))",
            py_str(&self.ctx.path),
            sites.join(", "),
            if sites.len() == 1 { "," } else { "" }
        )];
        out.push(String::new());
        out.push(String::new());
        out.push("def _js_tla_body():".to_string());
        if !names.is_empty() {
            out.push(format!("    global {}", names.join(", ")));
        }
        let ident = |c: char| c.is_ascii_alphanumeric() || c == '_';
        for line in lines {
            if line.is_empty() {
                out.push(line);
                continue;
            }
            // A global cannot be annotated: `x: T = v` is `x = v` here.
            let name: String = line.chars().take_while(|&c| ident(c)).collect();
            if !name.is_empty() && line[name.len()..].starts_with(": ") {
                match line.find(" = ") {
                    Some(eq) => out.push(format!("    {name}{}", &line[eq..])),
                    None => out.push("    pass".to_string()),
                }
                continue;
            }
            out.push(format!("    {line}"));
        }
        out.push(String::new());
        out.push(String::new());
        out.push("_js_tla = _js_p_tla_start(_js_tla_body, _JS_TLA, __name__)".to_string());
        out
    }

    /// J105-AS1 (async-model.md 3.2): `await e` in a package-mode async body: `(yield e)`, which
    /// `_js_step` resumes one job after `e` settles (ECMA-262 Await). `None` outside such a body.
    pub(super) fn pm_await(&mut self, a: &AwaitExpression<'_>) -> Option<Py> {
        // J105-PT3: erased, an awaited `new Promise(...)` may be the sleep promise.
        if self.erases_values()
            && let Expression::NewExpression(n) = strip(&a.argument)
        {
            return self.sleep_promise(n, true);
        }
        let (depth, open) = self.pm_async?;
        if depth != self.rets.len() {
            return None;
        }
        if self.lambda_caps.len() > open {
            return Some(self.refuse(a.span, PM_AWAIT_IN_LAMBDA_REFUSAL));
        }
        let value = self.expr(&a.argument);
        self.pm_yields += 1;
        Some(Py::atom(format!("(yield {})", value.code)))
    }

    /// J105-AS2 (async-model.md 6): `yield v` in a package-mode async generator: `v` awaited, then
    /// yielded (`_JsAsyncYield`); what the expression answers is what the next `next(x)` sends.
    /// `yield* e` delegates to `e`'s async iterator (`_js_p_ag_delegate`).
    pub(super) fn pm_agen_yield(&mut self, y: &YieldExpression<'_>) -> Py {
        let open = self.pm_async.map_or(0, |(_, open)| open);
        if self.lambda_caps.len() > open {
            return self.refuse(y.span, PM_AWAIT_IN_LAMBDA_REFUSAL);
        }
        self.pm_yields += 1;
        if y.delegate {
            let Some(arg) = &y.argument else {
                return self.refuse(y.span, "yield* without an operand");
            };
            let value = self.expr(arg);
            let (text, call) = iter_operand_text(arg);
            return Py::atom(format!(
                "(yield from _js_p_ag_delegate({}, {text}, {call}))",
                value.code
            ));
        }
        let value = match &y.argument {
            Some(arg) => self.expr(arg).code,
            None => "_JS_UNDEFINED".to_string(),
        };
        Py::atom(format!("(yield _JsAsyncYield((yield {value})))"))
    }

    /// J105-AS1 (async-model.md 2.5): `Promise.<name>(...)` in package mode, a static of
    /// `_async.py`.
    pub(super) fn pm_static(&mut self, c: &CallExpression<'_>, name: &str) -> Py {
        let helper = match name {
            "resolve" => "_js_p_resolve",
            "reject" => "_js_p_reject",
            "all" => "_js_p_all",
            "allSettled" => "_js_p_all_settled",
            "race" => "_js_p_race",
            "any" => "_js_p_any",
            "withResolvers" => "_js_p_with_resolvers",
            "try" => "_js_p_try",
            _ => return self.refuse(c.span, format!("Promise.{name}")),
        };
        if c.optional {
            return self.refuse(c.span, format!("Promise.{name}?.()"));
        }
        self.pm_used = true;
        let callback = (name == "try" && expr_arrow_first(&c.arguments)).then_some(0);
        let args = self.args(&c.arguments, callback, false);
        let Some(args) = args else {
            return Py::atom("None");
        };
        Py::atom(format!("{helper}({})", args.join(", ")))
    }

    /// J105-AS1 (async-model.md 2.4): `x.then(...)` / `.catch(...)` / `.finally(...)` in package
    /// mode: a promise's own method, any other receiver's member of that name (a user thenable),
    /// decided at run time. An inline handler that runs after its loop iteration binds the
    /// iteration's values (`handler`).
    pub(super) fn pm_method(
        &mut self,
        c: &CallExpression<'_>,
        m: &StaticMemberExpression<'_>,
        name: &str,
    ) -> Py {
        // A receiver V8 words in a form the subset does not model (`new Promise(...).then`):
        // `None`, a run-time refusal unless it is a promise (whose `then` always exists).
        let text = callee_text(&c.callee).map_or_else(|| "None".to_string(), |t| py_str(&t));
        self.pm_used = true;
        let receiver = self.expr(&m.object);
        let mut args = Vec::new();
        for arg in &c.arguments {
            match arg.as_expression().map(strip) {
                Some(Expression::ArrowFunctionExpression(a)) if !a.r#async => {
                    args.push(self.handler(a).code);
                }
                Some(_) => {
                    let Some(mut one) = self.args(std::slice::from_ref(arg), None, false) else {
                        return Py::atom("None");
                    };
                    args.append(&mut one);
                }
                None => {
                    let construct = format!("spread argument of .{name}");
                    return self.refuse(arg.span(), construct);
                }
            }
        }
        let codes = args.iter().map(String::as_str);
        let receiver = self.receiver_first((&m.object, name), receiver, codes);
        let mut all = vec![receiver.code, text];
        all.extend(args);
        Py::atom(format!("_js_p_{name}({})", all.join(", ")))
    }

    /// J103-UM2: the function waits or leaves at `span`: every promise held in a const must have
    /// been observed in its own block by now.
    pub(super) fn unobserved_before(&mut self, span: Span) {
        if !self.unconsumed.is_empty() {
            self.unconsumed.clear();
            self.refuse(span, PROMISE_LOCAL_LATE_REFUSAL);
        }
    }

    /// J103-UM2: a promise held in a const observed here: it counts only in the block that
    /// declares it and outside any lambda (a branch, a loop or a handler may not run).
    pub(super) fn consume_local(&mut self, id: &IdentifierReference<'_>) {
        let open = match self.async_fn {
            Some((_, _, open, _)) => open,
            None => 0,
        };
        if self.lambda_caps.len() > open {
            return;
        }
        let indent = self.cur_indent;
        let binding = self.binding_at(id.name.as_str(), id.span.start);
        self.unconsumed
            .retain(|(b, at, _)| !(Some(b) == binding.as_ref() && *at == indent));
    }

    /// J103-UM2: the end of a kept body: a promise held in a const and not observed.
    pub(super) fn unobserved_at_end(&mut self) {
        if let Some((_, _, span)) = self.unconsumed.first().cloned() {
            self.unconsumed.clear();
            self.refuse(span, PROMISE_LOCAL_LATE_REFUSAL);
        }
    }

    /// J103-UM2: `Promise.all` / `allSettled` / `race` (`any` refused) in a kept function, over
    /// an array literal (its members observed) or, for `all` / `allSettled`, the `.map` of a
    /// receiver with an inline arrow (its answers observed): `_js_promise_all(...)` and kin.
    pub(super) fn combinator(&mut self, c: &CallExpression<'_>, name: &str) -> Py {
        self.note_concurrent();
        if name == "any" {
            return self.refuse(c.span, PROMISE_ANY_REFUSAL);
        }
        if !self.promise_slots.contains(&c.span) {
            return self.refuse(c.span, PROMISE_UNOBSERVED_REFUSAL);
        }
        let helper = match name {
            "all" => "_js_promise_all",
            "allSettled" => "_js_promise_all_settled",
            _ => "_js_promise_race",
        };
        let shape = if name == "race" {
            PROMISE_RACE_REFUSAL.to_string()
        } else {
            format!(
                "Promise.{name} over anything but an array literal or the .map of one with an inline arrow"
            )
        };
        let arg = match c.arguments.as_slice() {
            [arg] => arg.as_expression(),
            _ => None,
        };
        let Some(arg) = arg else {
            return self.refuse(c.span, shape);
        };
        match strip(arg) {
            Expression::ArrayExpression(array) => {
                if name == "race" && array.elements.is_empty() {
                    return self.refuse(c.span, shape);
                }
                for element in &array.elements {
                    if let Some(e) = element.as_expression() {
                        self.promise_slots.insert(strip(e).span());
                    }
                }
            }
            Expression::CallExpression(map) if name != "race" => {
                let arrow = match (strip(&map.callee), map.arguments.as_slice()) {
                    (Expression::StaticMemberExpression(m), [only]) if m.property.name == "map" => {
                        match only.as_expression().map(strip) {
                            Some(Expression::ArrowFunctionExpression(a)) => Some(a),
                            _ => None,
                        }
                    }
                    _ => None,
                };
                let Some(arrow) = arrow else {
                    return self.refuse(c.span, shape);
                };
                if arrow.r#async {
                    self.promise_slots.insert(arrow.span);
                } else if let Some(body) = arrow.body.as_expression() {
                    self.promise_slots.insert(strip(body).span());
                }
            }
            _ => return self.refuse(c.span, shape),
        }
        let members = self.expr(arg);
        Py::atom(format!("{helper}({})", members.code))
    }

    /// ADLC B3 (#27): a promise handler (`.then(v => v + x)`) runs when the promise settles, which
    /// may be after the iteration that made it ends: a `lambda` would read the loop binding's
    /// last value. Inside a loop it is a `def` with the keyword-only defaults of R2.9 (what
    /// `hoisted_arrow` writes), as a stored arrow is; where that cannot be (a handler nested in
    /// a callback) it is refused.
    pub(super) fn handler(&mut self, a: &ArrowFunctionExpression<'_>) -> Py {
        let in_loop = self.breaks.contains(&BreakTarget::Loop);
        if a.r#async || !in_loop || a.body.as_expression().is_none() {
            return self.callback(a);
        }
        if self.in_callback > 0 || self.scopes.is_empty() {
            return self.refuse(
                a.span,
                "promise handler in a callback inside a loop (it may run after the iteration)",
            );
        }
        self.hoisted_arrow(a)
    }

    /// J103-UM2: `p.then(f, g)`, `p.catch(g)`, `p.finally(h)` on a promise of a kept function:
    /// `_js_then(p, f, g)` / `_js_then(p, None, g)` / `_js_finally(p, h)`, each handler an inline
    /// arrow (an async one an `async def`, started where JS calls it), `then`'s first `undefined`.
    pub(super) fn promise_method(
        &mut self,
        c: &CallExpression<'_>,
        m: &StaticMemberExpression<'_>,
        name: &str,
    ) -> Py {
        self.note_concurrent();
        if !self.promise_slots.contains(&c.span) {
            return self.refuse(c.span, PROMISE_UNOBSERVED_REFUSAL);
        }
        let arity = if name == "then" { 1..=2 } else { 1..=1 };
        if !arity.contains(&c.arguments.len()) {
            let construct = format!(
                "promise method .{name} with {} arguments",
                c.arguments.len()
            );
            return self.refuse(c.span, construct);
        }
        self.promise_slots.insert(strip(&m.object).span());
        let receiver = self.expr(&m.object);
        let mut handlers = Vec::new();
        for (at, arg) in c.arguments.iter().enumerate() {
            match arg.as_expression().map(strip) {
                Some(Expression::ArrowFunctionExpression(a)) => {
                    if a.r#async {
                        self.promise_slots.insert(a.span);
                    } else if let Some(body) = a.body.as_expression() {
                        self.promise_slots.insert(strip(body).span());
                    }
                    handlers.push(self.handler(a).code);
                }
                Some(Expression::Identifier(id))
                    if id.name == "undefined"
                        && self.names_global("undefined")
                        && at == 0
                        && name == "then" =>
                {
                    handlers.push("None".to_string());
                }
                _ => {
                    let construct =
                        format!("promise method .{name} handler that is not an inline arrow");
                    return self.refuse(arg.span(), construct);
                }
            }
        }
        let code = match (name, handlers.as_slice()) {
            ("then", [f]) => format!("_js_then({}, {f}, None)", receiver.code),
            ("then", [f, g]) => format!("_js_then({}, {f}, {g})", receiver.code),
            ("catch", [g]) => format!("_js_then({}, None, {g})", receiver.code),
            (_, [h]) => format!("_js_finally({}, {h})", receiver.code),
            _ => unreachable!("the arity was checked"),
        };
        Py::atom(code)
    }

    /// J103-UM2: an async arrow a kept function hands to a combinator's `.map` or as a promise
    /// handler: a nested `async def` before the statement, called through a lambda that starts it
    /// at once (JS runs it to its first `await` where it is called).
    pub(super) fn async_callback(&mut self, a: &ArrowFunctionExpression<'_>) -> Py {
        if self.in_callback > 0 || self.scopes.is_empty() {
            return self.refuse(a.span, KEPT_ASYNC_ARROW_REFUSAL);
        }
        self.note_concurrent();
        let name = format!("_js_fn{}", self.tmp);
        self.tmp += 1;
        let mut lines = Vec::new();
        let indent = self.cur_indent;
        self.nested_def_with(&name, a, indent, &mut lines, true);
        self.pre.extend(lines);
        // ADLC B3 (#27): in a loop the `def` is rebound each iteration, and the lambda runs when
        // the promise settles: it binds this iteration's function (keyword-only, after `*_js_a`).
        let bound = if self.breaks.contains(&BreakTarget::Loop) {
            format!(", _js_f={name}")
        } else {
            String::new()
        };
        let call = if bound.is_empty() { &name } else { "_js_f" };
        Py::new(
            format!("lambda *_js_a{bound}: _js_start({call}(*_js_a))"),
            LAMBDA,
        )
    }

    /// J103-UM3: the host-callback parameters of a registration adapter `callee` (an imported name,
    /// or a member of a namespace import).
    pub(super) fn callback_params_of(&self, callee: &Expression<'_>) -> Option<BTreeSet<usize>> {
        match strip(callee) {
            Expression::Identifier(id) if !self.is_scoped(id.name.as_str()) => {
                self.callback_locals.get(id.name.as_str()).cloned()
            }
            Expression::StaticMemberExpression(m) => {
                let Expression::Identifier(ns) = strip(&m.object) else {
                    return None;
                };
                if self.is_scoped(ns.name.as_str()) {
                    return None;
                }
                let module = self.namespaces.get(ns.name.as_str())?;
                self.ctx
                    .callback_adapters
                    .get(&(module.clone(), m.property.name.to_string()))
                    .cloned()
            }
            _ => None,
        }
    }

    /// J103-UM3: a registration adapter's arguments: each host-callback parameter takes an async
    /// arrow, an async arrow a `const` holds for one, or a kept function (`callback_slots`); an
    /// async arrow at any other parameter is refused where it is lowered (`wrong_slots`).
    pub(super) fn callback_args(&mut self, params: &BTreeSet<usize>, args: &[Argument<'_>]) {
        for (i, arg) in args.iter().enumerate() {
            let Some(e) = arg.as_expression() else {
                continue;
            };
            let e = strip(e);
            if params.contains(&i) {
                let ok = match e {
                    Expression::ArrowFunctionExpression(a) => a.r#async,
                    Expression::Identifier(id) => {
                        let name = id.name.as_str();
                        if self.is_scoped(name) {
                            self.holds(&self.host_arrows, id)
                        } else {
                            self.ctx.kept_fns.contains(name)
                        }
                    }
                    _ => false,
                };
                if !ok {
                    self.refuse(e.span(), HOST_CALLBACK_VALUE_REFUSAL);
                    continue;
                }
                self.callback_slots.insert(e.span());
                // A kept function the host awaits beside its other work: its awaits are real.
                if let Expression::Identifier(id) = e
                    && !self.is_scoped(id.name.as_str())
                {
                    self.note_host_concurrent(Some(id.name.to_string()));
                }
            } else if matches!(e, Expression::ArrowFunctionExpression(a) if a.r#async) {
                self.wrong_slots.insert(e.span());
            }
        }
    }

    /// J103-UM3: an async arrow handed to a host-callback parameter: a nested `async def` before
    /// the statement, handed over unstarted (the host calls it and awaits it on its own loop).
    /// Its body is a kept body that runs work at once: every `await` a real one.
    pub(super) fn host_callback(&mut self, a: &ArrowFunctionExpression<'_>) -> Py {
        // J105-MS1: a module-level statement's body (`module_statement`) is outside a function.
        if self.in_callback > 0 || self.scopes.is_empty() || self.in_top_statement {
            return self.refuse(a.span, HOST_CALLBACK_PLACE_REFUSAL);
        }
        self.note_host_concurrent(None);
        let name = format!("_js_fn{}", self.tmp);
        self.tmp += 1;
        let mut lines = Vec::new();
        let indent = self.cur_indent;
        self.host_async = true;
        self.nested_def_with(&name, a, indent, &mut lines, true);
        self.pre.extend(lines);
        Py::atom(name)
    }

    /// J103-UM3: what a host runs beside its other work runs work at once (`Assume::concurrent`):
    /// the named kept function, or (for an arrow) the module function lowered, so that the kept
    /// functions its callbacks await (`kept_edges`) are concurrent too.
    pub(super) fn note_host_concurrent(&mut self, kept: Option<String>) {
        if let Some(f) = kept.or_else(|| self.cur_fn.as_ref().map(|(f, _)| f.clone())) {
            self.observed.concurrent.insert(f);
        }
    }

    /// J103-UM3: `callee` is a binding annotated Promise-callable (`async_locals`).
    pub(super) fn is_promise_binding(&self, callee: &Expression<'_>) -> bool {
        match strip(callee) {
            Expression::Identifier(id) => self.is_async_local(id),
            // J103-UM4: a held field, in a kept method of a class that holds it.
            Expression::StaticMemberExpression(m) => {
                self.in_kept_method
                    && matches!(strip(&m.object), Expression::ThisExpression(_))
                    && self
                        .ctx
                        .held_fields
                        .get(m.property.name.as_str())
                        .is_some_and(|h| self.cur_class.as_ref().is_some_and(|k| h.contains(k)))
            }
            _ => false,
        }
    }
}

/// J103-UM5: the sync `def` that keeps a kept export's public name: `def_line` is the kept body's
/// `async def` line (`<indent>async def <kept>(<params>):`), `public` the name, and the lines
/// answered follow the kept body (two blank lines first; a method's caller skips one). A method
/// (`indent` four spaces) reaches its kept body through `self`.
pub(super) fn sync_wrapper(def_line: &str, kept: &str, public: &str, indent: &str) -> Vec<String> {
    let open = def_line.find('(').map_or(0, |i| i + 1);
    let close = def_line.rfind("):").unwrap_or(def_line.len());
    let params = &def_line[open..close];
    let method = !indent.is_empty();
    let bare: Vec<&str> = params
        .split(", ")
        .filter(|p| !p.is_empty())
        .map(|p| p.split('=').next().unwrap_or(p))
        .skip(usize::from(method))
        .collect();
    let target = if method {
        format!("self.{kept}")
    } else {
        kept.to_string()
    };
    vec![
        String::new(),
        String::new(),
        format!("{indent}def {public}({params}):"),
        format!(
            "{indent}    return _js_run_sync({target}({}))",
            bare.join(", ")
        ),
    ]
}

/// J103-UM4: the fields a top-level class's constructor stores a parameter annotated
/// Promise-callable into, at its top level (`this.<field> = <param>;`): (class, field, the
/// parameter's index). `lib.rs` keeps those of the classes with kept methods (*held* fields).
pub fn held_stores(
    program: &Program<'_>,
    promise_fn: &dyn Fn(&str) -> bool,
) -> Vec<(String, String, usize)> {
    let mut out = Vec::new();
    for stmt in &program.body {
        let decl = match stmt {
            Statement::ExportDeclaration(e) => Some(&e.declaration),
            _ => stmt.as_declaration(),
        };
        let Some(Declaration::ClassDeclaration(c)) = decl else {
            continue;
        };
        let Some(id) = &c.id else { continue };
        for element in &c.body.body {
            let ClassElement::MethodDefinition(m) = element else {
                continue;
            };
            if m.kind != MethodDefinitionKind::Constructor {
                continue;
            }
            let params: Vec<Option<&str>> = m
                .value
                .params
                .items
                .iter()
                .map(|p| match &p.pattern {
                    BindingPattern::BindingIdentifier(b)
                        if p.type_annotation.as_ref().is_some_and(|a| {
                            types::returns_promise(&a.type_annotation, promise_fn)
                        }) =>
                    {
                        Some(b.name.as_str())
                    }
                    _ => None,
                })
                .collect();
            // J105-PT1: a parameter property stores its parameter.
            for (at, p) in m.value.params.items.iter().enumerate() {
                if (p.accessibility.is_some() || p.readonly || p.r#override)
                    && m.value.body.is_some()
                    && let Some(name) = params[at]
                {
                    out.push((id.name.to_string(), name.to_string(), at));
                }
            }
            let statements = m.value.body.as_ref().map_or(&[][..], |b| &b.statements);
            for s in statements {
                let Statement::ExpressionStatement(e) = s else {
                    continue;
                };
                let Expression::AssignmentExpression(a) = strip(&e.expression) else {
                    continue;
                };
                let (AssignmentTarget::StaticMemberExpression(target), Expression::Identifier(v)) =
                    (&a.left, strip(&a.right))
                else {
                    continue;
                };
                if a.operator != AssignmentOperator::Assign
                    || !matches!(strip(&target.object), Expression::ThisExpression(_))
                {
                    continue;
                }
                if let Some(at) = params.iter().position(|p| *p == Some(v.name.as_str())) {
                    out.push((id.name.to_string(), target.property.name.to_string(), at));
                }
            }
        }
    }
    out
}

/// J103-C1: the module's top-level `async function`s, by source name (`ModuleExports::asyncs`).
pub fn async_names(program: &Program<'_>) -> HashSet<String> {
    let mut out = HashSet::new();
    for stmt in &program.body {
        let decl = match stmt {
            Statement::ExportDeclaration(e) => Some(&e.declaration),
            _ => stmt.as_declaration(),
        };
        if let Some(Declaration::FunctionDeclaration(f)) = decl
            && f.r#async
            && let Some(id) = &f.id
        {
            out.insert(id.name.to_string());
        }
    }
    out
}

/// J105-PT3: the entry, in a set of Promise-callable names, that says `name` is filled by a choice
/// (`this.sleep = options.sleep ?? ...`), so what a caller handed in may stand there. No
/// JavaScript name holds a `?`.
fn chosen(name: &str) -> String {
    format!("??{name}")
}

/// J105-PT3: `chosen` of each `this.<name> = <a choice>` that is a statement of a class member's body.
fn chosen_fields(c: &Class<'_>, out: &mut BTreeSet<String>) {
    for element in &c.body.body {
        let ClassElement::MethodDefinition(m) = element else {
            continue;
        };
        for s in m.value.body.iter().flat_map(|b| &b.statements) {
            if let Statement::ExpressionStatement(e) = s
                && let Expression::AssignmentExpression(a) = strip(&e.expression)
                && let AssignmentTarget::StaticMemberExpression(target) = &a.left
                && matches!(strip(&target.object), Expression::ThisExpression(_))
                && matches!(
                    strip(&a.right),
                    Expression::LogicalExpression(_) | Expression::ConditionalExpression(_)
                )
            {
                out.insert(chosen(target.property.name.as_str()));
            }
        }
    }
}

/// J103-C1: member names whose call is an async call, declared by the module's top-level classes
/// (an async method; a field or parameter property typed as a function answering a `Promise`),
/// interfaces and type-literal aliases (a method signature answering a `Promise`; a property
/// signature of such a function type). `promise_fn` names the aliases of such function types.
/// J103-CX: and every object type written at any depth in a module-level declaration's types (an
/// alias, an interface, a class member's, a function's or arrow's parameters and return, a
/// variable's annotation): `types::promise_members`.
pub fn async_members(program: &Program<'_>, promise_fn: &dyn Fn(&str) -> bool) -> HashSet<String> {
    let mut out = BTreeSet::new();
    let walk = |a: Option<&TSTypeAnnotation<'_>>, out: &mut BTreeSet<String>| {
        if let Some(a) = a {
            types::promise_members(&a.type_annotation, promise_fn, out);
        }
    };
    let promise_typed = |a: Option<&TSTypeAnnotation<'_>>| {
        a.is_some_and(|a| types::returns_promise(&a.type_annotation, promise_fn))
    };
    for stmt in &program.body {
        let decl = match stmt {
            Statement::ExportDeclaration(e) => Some(&e.declaration),
            _ => stmt.as_declaration(),
        };
        match decl {
            Some(Declaration::ClassDeclaration(c)) => {
                chosen_fields(c, &mut out);
                for element in &c.body.body {
                    match element {
                        ClassElement::MethodDefinition(m) => {
                            if m.value.r#async {
                                out.extend(property_key_name(&m.key));
                            }
                            for p in &m.value.params.items {
                                if m.kind == MethodDefinitionKind::Constructor
                                    && (p.accessibility.is_some() || p.readonly || p.r#override)
                                    && let BindingPattern::BindingIdentifier(id) = &p.pattern
                                    && promise_typed(p.type_annotation.as_deref())
                                {
                                    out.insert(id.name.to_string());
                                }
                                walk(p.type_annotation.as_deref(), &mut out);
                            }
                            walk(m.value.return_type.as_deref(), &mut out);
                        }
                        ClassElement::PropertyDefinition(p) => {
                            if promise_typed(p.type_annotation.as_deref()) {
                                out.extend(property_key_name(&p.key));
                            }
                            walk(p.type_annotation.as_deref(), &mut out);
                        }
                        _ => {}
                    }
                }
            }
            Some(Declaration::TSInterfaceDeclaration(i)) => {
                types::promise_signatures(&i.body.body, promise_fn, &mut out);
            }
            Some(Declaration::TSTypeAliasDeclaration(a)) => {
                types::promise_members(&a.type_annotation, promise_fn, &mut out);
            }
            Some(Declaration::FunctionDeclaration(f)) => {
                types::promise_params(&f.params, promise_fn, &mut out);
                walk(f.return_type.as_deref(), &mut out);
            }
            Some(Declaration::VariableDeclaration(v)) => {
                for d in &v.declarations {
                    walk(d.type_annotation.as_deref(), &mut out);
                    if let Some(Expression::ArrowFunctionExpression(a)) = &d.init {
                        types::promise_params(&a.params, promise_fn, &mut out);
                        walk(a.return_type.as_deref(), &mut out);
                    }
                }
            }
            _ => {}
        }
    }
    // A choice of anything else is no async member (`async_members.is_empty()` stays true).
    out.iter()
        .filter(|n| n.strip_prefix("??").is_none_or(|n| out.contains(n)))
        .cloned()
        .collect()
}

/// J103-CX (review F2): whether the module's export `name` answers a `Promise` (an `async`
/// function or arrow; a declared `Promise` return; a `const` annotated with a function type
/// answering one), and where it is named. `None` when the export is not found or its answer
/// cannot be read from the module alone (an initializer that is not a function).
pub fn export_answers_promise(
    program: &Program<'_>,
    name: &str,
    promise_fn: &dyn Fn(&str) -> bool,
) -> Option<(bool, Span)> {
    let returns = |r: &Option<oxc_allocator::Box<'_, TSTypeAnnotation<'_>>>| {
        r.as_ref()
            .is_some_and(|r| types::is_promise(&r.type_annotation))
    };
    for stmt in &program.body {
        let Statement::ExportDeclaration(e) = stmt else {
            continue;
        };
        match &e.declaration {
            Declaration::FunctionDeclaration(f) => {
                if let Some(id) = &f.id
                    && id.name == name
                {
                    return Some((f.r#async || returns(&f.return_type), id.span));
                }
            }
            Declaration::VariableDeclaration(v) => {
                for d in &v.declarations {
                    let BindingPattern::BindingIdentifier(id) = &d.id else {
                        continue;
                    };
                    if id.name != name {
                        continue;
                    }
                    if let Some(a) = &d.type_annotation {
                        return match &a.type_annotation {
                            t if types::returns_promise(t, promise_fn) => Some((true, id.span)),
                            TSType::TSFunctionType(_) => Some((false, id.span)),
                            _ => None,
                        };
                    }
                    return match &d.init {
                        Some(Expression::ArrowFunctionExpression(f)) => {
                            Some((f.r#async || returns(&f.return_type), id.span))
                        }
                        Some(Expression::FunctionExpression(f)) => {
                            Some((f.r#async || returns(&f.return_type), id.span))
                        }
                        _ => None,
                    };
                }
            }
            _ => {}
        }
    }
    None
}

/// J103-CX (review F6): the names of the module's top-level classes' sync methods.
pub fn sync_methods(program: &Program<'_>) -> Vec<String> {
    let mut out = Vec::new();
    for stmt in &program.body {
        let decl = match stmt {
            Statement::ExportDeclaration(e) => Some(&e.declaration),
            _ => stmt.as_declaration(),
        };
        if let Some(Declaration::ClassDeclaration(c)) = decl {
            for element in &c.body.body {
                if let ClassElement::MethodDefinition(m) = element
                    && m.kind == MethodDefinitionKind::Method
                    && !m.value.r#async
                {
                    out.extend(property_key_name(&m.key));
                }
            }
        }
    }
    out
}

/// J103-CX: per module-level function and class (its constructor), which parameters are annotated
/// Promise-callable (`types::returns_promise`): `ModuleCtx::promise_params`.
pub fn promise_params(
    program: &Program<'_>,
    promise_fn: &dyn Fn(&str) -> bool,
) -> Vec<(String, Vec<bool>)> {
    let flags = |params: &FormalParameters<'_>| -> Vec<bool> {
        let typed = |p: &FormalParameter<'_>| {
            p.type_annotation
                .as_ref()
                .is_some_and(|a| types::returns_promise(&a.type_annotation, promise_fn))
        };
        params.items.iter().map(typed).collect()
    };
    let mut out = Vec::new();
    for stmt in &program.body {
        let decl = match stmt {
            Statement::ExportDeclaration(e) => Some(&e.declaration),
            _ => stmt.as_declaration(),
        };
        match decl {
            Some(Declaration::FunctionDeclaration(f)) => {
                if let Some(id) = &f.id {
                    out.push((id.name.to_string(), flags(&f.params)));
                }
            }
            Some(Declaration::ClassDeclaration(c)) => {
                let ctor = c.body.body.iter().find_map(|e| match e {
                    ClassElement::MethodDefinition(m)
                        if m.kind == MethodDefinitionKind::Constructor =>
                    {
                        Some(flags(&m.value.params))
                    }
                    _ => None,
                });
                if let (Some(id), Some(ctor)) = (&c.id, ctor) {
                    out.push((id.name.to_string(), ctor));
                }
            }
            _ => {}
        }
    }
    out
}

/// J105-ASX (ASR M1): whether a host may hand this parameter a callback that answers a promise:
/// no annotation (a JavaScript source, an untyped parameter), or a function type answering `void`,
/// `unknown` or a `Promise` / `PromiseLike` (also inside a union or parentheses). A callback typed
/// to answer anything else (`number`, an object, `any`) is not checked: a hot callback pays
/// nothing, and the output of typed code is unchanged.
pub(super) fn may_answer_promise(annotation: Option<&TSTypeAnnotation<'_>>) -> bool {
    fn fits(t: &TSType<'_>) -> bool {
        match t {
            TSType::TSFunctionType(f) => {
                matches!(
                    &f.return_type.type_annotation,
                    TSType::TSVoidKeyword(_) | TSType::TSUnknownKeyword(_)
                ) || types::is_promise(&f.return_type.type_annotation)
            }
            TSType::TSUnionType(u) => u.types.iter().any(fits),
            TSType::TSParenthesizedType(p) => fits(&p.type_annotation),
            _ => false,
        }
    }
    annotation.is_none_or(|a| fits(&a.type_annotation))
}

/// J105-FM3 (CMR M2): whether `e`, lowered to `value`, may be an object with a `then`: not proven
/// a string, a number, a boolean, an array, `undefined` or `null`, and not an expression whose
/// value is never such an object (an operator's answer, a literal, a function, an object literal
/// without a `then` key, an awaited value).
pub(super) fn may_be_thenable(e: &Expression<'_>, value: &Py) -> bool {
    let f = value.fact();
    if value.code == "_JS_UNDEFINED"
        || value.code == "None"
        || !f.top && (f.str_ || f.num || f.int_ || f.bool_ || f.list || f.is_undef)
    {
        return false;
    }
    syntax_may_be_thenable(e)
}

fn syntax_may_be_thenable(e: &Expression<'_>) -> bool {
    match strip(e) {
        Expression::BinaryExpression(_)
        | Expression::UnaryExpression(_)
        | Expression::UpdateExpression(_)
        | Expression::TemplateLiteral(_)
        | Expression::StringLiteral(_)
        | Expression::NumericLiteral(_)
        | Expression::BooleanLiteral(_)
        | Expression::NullLiteral(_)
        | Expression::BigIntLiteral(_)
        | Expression::RegExpLiteral(_)
        | Expression::ArrayExpression(_)
        | Expression::ArrowFunctionExpression(_)
        | Expression::FunctionExpression(_)
        | Expression::ClassExpression(_)
        // An awaited value is settled: what a thenable settles with was adopted.
        | Expression::AwaitExpression(_) => false,
        Expression::ObjectExpression(o) => o.properties.iter().any(|p| match p {
            ObjectPropertyKind::SpreadProperty(_) => true,
            ObjectPropertyKind::ObjectProperty(p) => {
                p.computed || p.key.static_name().is_none_or(|k| k == "then")
            }
        }),
        Expression::LogicalExpression(l) => {
            syntax_may_be_thenable(&l.left) || syntax_may_be_thenable(&l.right)
        }
        Expression::ConditionalExpression(c) => {
            syntax_may_be_thenable(&c.consequent) || syntax_may_be_thenable(&c.alternate)
        }
        _ => true,
    }
}

/// J105-AS1: the top-level parameters of a `def` line's parameter text, split at the commas no
/// bracket or string holds.
fn pm_split_params(params: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut quote: Option<char> = None;
    let mut escaped = false;
    let mut cur = String::new();
    for c in params.chars() {
        if let Some(q) = quote {
            cur.push(c);
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == q {
                quote = None;
            }
            continue;
        }
        match c {
            '\'' | '"' => {
                quote = Some(c);
                cur.push(c);
            }
            '(' | '[' | '{' => {
                depth += 1;
                cur.push(c);
            }
            ')' | ']' | '}' => {
                depth -= 1;
                cur.push(c);
            }
            ',' if depth == 0 => {
                out.push(cur.trim().to_string());
                cur.clear();
            }
            _ => cur.push(c),
        }
    }
    if !cur.trim().is_empty() {
        out.push(cur.trim().to_string());
    }
    out
}

/// J105-AS1: the arguments that hand a `def`'s parameters on, as they came, to a function of the
/// same parameters: `a, *rest, k=k` for `a=_JS_UNDEFINED, *rest, k=v`.
fn pass_params(params: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut keyword = false;
    for p in pm_split_params(params) {
        if p == "*" {
            keyword = true;
            continue;
        }
        if p.starts_with("**") {
            out.push(p);
            continue;
        }
        if let Some(rest) = p.strip_prefix('*') {
            out.push(format!(
                "*{}",
                rest.split([':', '=']).next().unwrap_or(rest).trim()
            ));
            keyword = true;
            continue;
        }
        let name = p.split([':', '=']).next().unwrap_or(&p).trim().to_string();
        if keyword {
            out.push(format!("{name}={name}"));
        } else {
            out.push(name);
        }
    }
    out
}

/// J105-AS1 (async-model.md 3.2): an async function of package mode. Its lowered `def` (at `head`)
/// becomes the body `_js_ab_<name>`, a generator when it awaits; the returned lines are the
/// function itself, under the same parameters, answering the promise `_js_async` (or, with no
/// `await`, `_js_async_sync`) makes. `method`: a class method's body is read through the class
/// that defines it, never a subclass's override: J105-MYC1: by the class's name where that is one for
/// good (`class_owner`), as mypyc has no `__class__`.
/// J105-AS2: the runtime function of a timer global of package mode (`_async`).
pub(super) fn pm_timer_global(name: &str) -> Option<&'static str> {
    Some(match name {
        "setTimeout" => "_js_p_set_timeout",
        "setInterval" => "_js_p_set_interval",
        "clearTimeout" | "clearInterval" => "_js_p_clear_timeout",
        "setImmediate" => "_js_p_set_immediate",
        "clearImmediate" => "_js_p_clear_immediate",
        "queueMicrotask" => "_js_p_queue_microtask",
        _ => return None,
    })
}

pub(super) fn pm_async_wrap(
    head: &mut String,
    name: &str,
    yields: bool,
    owner: Option<&str>,
) -> Vec<String> {
    let indent: String = head.chars().take_while(|c| *c == ' ').collect();
    let open = head.find('(').expect("a def line");
    let close = balanced_close(head, open).expect("a def line closes its parameters");
    let params = head[open + 1..close].to_string();
    let wrapper = head.clone();
    let body = format!("_js_ab_{name}");
    *head = head.replacen(&format!("def {name}("), &format!("def {body}("), 1);
    let args = pass_params(&params);
    let callee = own_body(owner, &args, body);
    let args = args.join(", ");
    let call = if yields {
        format!("_js_async({callee}({args}))")
    } else if args.is_empty() {
        format!("_js_async_sync({callee})")
    } else {
        format!("_js_async_sync({callee}, {args})")
    };
    vec![String::new(), wrapper, format!("{indent}    return {call}")]
}

/// J105-AS2 (async-model.md 6): an `async function*`'s `def` becomes its body `_js_ab_<name>`, a
/// generator, and `<name>` a `def` of the same parameters answering the async generator object
/// (`_js_p_agen`); the body starts at the first `next()`.
pub(super) fn pm_agen_wrap(head: &mut String, name: &str, owner: Option<&str>) -> Vec<String> {
    let indent: String = head.chars().take_while(|c| *c == ' ').collect();
    let open = head.find('(').expect("a def line");
    let close = balanced_close(head, open).expect("a def line closes its parameters");
    let params = head[open + 1..close].to_string();
    let wrapper = head.clone();
    let body = format!("_js_ab_{name}");
    *head = head.replacen(&format!("def {name}("), &format!("def {body}("), 1);
    let args = pass_params(&params);
    let callee = own_body(owner, &args, body);
    let args = args.join(", ");
    vec![
        String::new(),
        wrapper,
        format!("{indent}    return _js_p_agen({callee}({args}))"),
    ]
}

/// J105-MYC1: the body function `body` as its wrapper, whose parameters are `args`, names it: `owner`
/// is a method's class (`__class__`, or the class's name, which a parameter of that name hides).
fn own_body(owner: Option<&str>, args: &[String], body: String) -> String {
    match owner {
        Some(class) if args.iter().any(|a| a.trim_start_matches('*') == class) => {
            format!("__class__.{body}")
        }
        Some(class) => format!("{class}.{body}"),
        None => body,
    }
}

/// J105-EV2: a `function*` expression's `def` (from `def_at`; its body from `body_at`, the first `prologue`
/// lines of which bind the parameters) runs that part at the call, as JS does, and answers the generator object
/// (`_js_gen_obj`) of its body `_js_ab_<name>`, which takes each bound name. `false` where the prologue makes a
/// function: it would read the parameter, not the body's.
pub(super) fn gen_wrap(
    out: &mut Vec<String>,
    def_at: usize,
    body_at: usize,
    prologue: usize,
    name: &str,
) -> bool {
    let head = &out[def_at];
    let indent: String = head.chars().take_while(|c| *c == ' ').collect();
    let open = head.find('(').expect("a def line");
    let close = balanced_close(head, open).expect("a def line closes its parameters");
    let mut names: Vec<String> = pass_params(&head[open + 1..close])
        .iter()
        .map(|p| p.trim_start_matches('*'))
        .map(|p| p.split('=').next().unwrap_or(p).to_string())
        .filter(|p| p != "_js_extra")
        .collect();
    let scope = out[def_at + 1..body_at].to_vec();
    let word = |w: &str| {
        w.starts_with(|c: char| c.is_alphabetic() || c == '_')
            && w.chars().all(|c| c.is_alphanumeric() || c == '_')
    };
    for line in &out[body_at..body_at + prologue] {
        if line.contains("lambda") || line.trim_start().starts_with("def ") {
            return false;
        }
        let Some((left, _)) = line.trim_start().split_once(" = ") else {
            continue;
        };
        for target in left.split(", ") {
            let target = target.split(':').next().unwrap_or(target);
            let shared = scope
                .iter()
                .any(|l| l.split([' ', ',']).any(|w| w == target));
            if word(target) && !shared && !names.iter().any(|n| n == target) {
                names.push(target.to_string());
            }
        }
    }
    let names = names.join(", ");
    let body = out.split_off(body_at + prologue);
    let deeper = |l: &String| {
        if l.is_empty() {
            l.clone()
        } else {
            format!("    {l}")
        }
    };
    out.push(format!("{indent}    def _js_ab_{name}({names}):"));
    out.extend(scope.iter().map(deeper));
    if !indent.is_empty() {
        // mypyc 2.4.1 reads the name of a generator inside a nested function when it starts, and stores it
        // only where something uses it: without a use it can raise AttributeError.
        out.push(format!("{indent}        _js_ab_{name}  # noqa: B018"));
    }
    out.extend(body.iter().map(deeper));
    out.push(format!(
        "{indent}    return _js_gen_obj(_js_ab_{name}({names}))"
    ));
    true
}

/// J105-AS1: the first argument is an expression-bodied, non-async arrow: a callback lambda
/// (`callback`) where it is written. A block-bodied one is the `def` an arrow value is.
pub(super) fn expr_arrow_first(args: &[Argument<'_>]) -> bool {
    matches!(
        args.first().and_then(|a| a.as_expression()).map(strip),
        Some(Expression::ArrowFunctionExpression(a)) if !a.r#async && a.body.as_expression().is_some()
    )
}

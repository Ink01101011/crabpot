//! builtin fast paths and fused builtin phrases (job LM moves their meanings to rows) (split out of `src/lower.rs` by J105-LS; no logic changed).

use super::object_methods::may_be_object;
use super::object_names::Owner;
use super::*;
use crate::dictionary::{ArgSite, Meaning, Position, Site, Status, V_ALL};

/// J103-U3: `obj.key` / `obj['key']` of a value proven `type(obj) is dict` (`types::Fact::dict_`),
/// `key` a literal that names no `Object.prototype` member: the dict's own value or `undefined`,
/// which is `_js_get`'s first branch for exactly that pair (`dict`, `str`). A receiver that is a
/// name is read as `(o["k"] if "k" in o else _JS_UNDEFINED)` (no method call: under mypyc the
/// generic `.get` costs more than the two lookups), anything else as `o.get("k", _JS_UNDEFINED)`.
pub(super) fn dict_read(object: &Py, key: &str) -> Option<Py> {
    if !object.is_dict || object.top || is_object_proto_name(key) {
        return None;
    }
    let k = py_str(key);
    Some(if is_name(&object.code) {
        let o = &object.code;
        Py::atom(format!("({o}[{k}] if {k} in {o} else _JS_UNDEFINED)"))
    } else {
        Py::atom(format!("{}.get({k}, _JS_UNDEFINED)", object.at(ATOM)))
    })
}
impl<'s> Lowerer<'s> {
    /// ADLC B3 (#27), R2.22: `structuredClone` or `globalThis.structuredClone`, the one global
    /// function value the subset knows (`typeof` of it is `"function"`).
    pub(super) fn is_structured_clone(&self, e: &Expression<'_>) -> bool {
        match strip(e) {
            Expression::Identifier(id) => {
                id.name == "structuredClone" && self.is_host_global("structuredClone")
            }
            Expression::StaticMemberExpression(m) => {
                !m.optional
                    && m.property.name == "structuredClone"
                    && matches!(strip(&m.object), Expression::Identifier(o)
                        if o.name == "globalThis" && self.is_host_global("globalThis"))
            }
            _ => false,
        }
    }

    /// ADLC B3 (#27): `new Array(n).fill(v)` / `Array(n).fill(v)` (the builtin `Array`, one
    /// argument each): `_js_array_filled(n, v)`, `n` then `v` evaluated as JS evaluates them. A
    /// number `n` must be an array length (else Node's `RangeError: Invalid array length`) and
    /// gives `n` copies of `v`, never a hole; any other `n` is the one-element array `[n]`, filled:
    /// `[v]`. `new Array(n)` alone is `array_holey`. J105-LM9 (M30): the fused phrase of two rows
    /// (`method.fill` over `array_of_length`'s), so it stands only where both would answer.
    /// J105-LMF2: Node's RangeError comes before `v` is evaluated, so where `v` is not quiet and `n`
    /// is not written as a length, the two calls are written one inside the other.
    pub(super) fn array_filled(&mut self, c: &CallExpression<'_>) -> Option<Py> {
        let Expression::StaticMemberExpression(m) = strip(&c.callee) else {
            return None;
        };
        if m.property.name != "fill" || m.optional || c.arguments.len() != 1 {
            return None;
        }
        let (callee, args, position) = match strip(&m.object) {
            Expression::NewExpression(n) => (&n.callee, &n.arguments, Position::New),
            Expression::CallExpression(a) if !a.optional => {
                (&a.callee, &a.arguments, Position::Call)
            }
            _ => return None,
        };
        if !self.builtin_array(callee) {
            return None;
        }
        let array = array_of_length(position, args)?;
        let fill = rows::fused_row(".fill", "method.fill", Position::Call, &c.arguments)?;
        let (Some(length), Some(value)) = (args[0].as_expression(), c.arguments[0].as_expression())
        else {
            return None;
        };
        let is_length = matches!(strip(length), Expression::NumericLiteral(n)
            if n.value.fract() == 0.0 && n.value <= f64::from(u32::MAX));
        let length = self.expr(length);
        let value = self.expr(value);
        self.rows.chose(m.object.span(), array);
        self.rows.chose(c.span, fill);
        let filled = if !is_length && !self.quiet_here(c.arguments[0].as_expression(), &value) {
            let (array, fill) = (array.helper(), fill.helper());
            format!("{fill}({array}({}), {})", length.code, value.code)
        } else {
            format!("_js_array_filled({}, {})", length.code, value.code)
        };
        let filled = Py {
            is_list: true,
            pure: false,
            ..Py::atom(filled)
        };
        Some(self.alias_of_callee(callee, filled))
    }

    /// ADLC B3 (#27): `Object.prototype.hasOwnProperty.call(o, k)` (the builtin `Object`) is
    /// `Object.hasOwn(o, k)`: `_js_object_has_own`. The two convert `o` and `k` in the other order,
    /// which no one sees unless converting `k` runs code, so that form needs `k` proven a string or
    /// a number. J105-TF1: any other `k` is `_js_has_own(o, k)`, which converts `k` first
    /// (ToPropertyKey: an object's `toString` runs before a nullish `o` throws), as
    /// `hasOwnProperty` does. J105-LM9 (M30): the first form's helper is the `object.hasOwn` row's; no
    /// row names the second's, which answers every key. J105-LMF1: a host's row in the first's place writes or
    /// refuses it (`ask_static`); with a host row of the value `Object.prototype.hasOwnProperty` the
    /// call is that value's.
    pub(super) fn has_own_property_call(&mut self, c: &CallExpression<'_>) -> Option<Py> {
        let Expression::StaticMemberExpression(call) = strip(&c.callee) else {
            return None;
        };
        let Expression::StaticMemberExpression(has) = strip(&call.object) else {
            return None;
        };
        let Expression::StaticMemberExpression(proto) = strip(&has.object) else {
            return None;
        };
        if c.optional
            || call.optional
            || has.optional
            || proto.optional
            || call.property.name != "call"
            || has.property.name != "hasOwnProperty"
            || proto.property.name != "prototype"
            || !matches!(strip(&proto.object), Expression::Identifier(o) if o.name == "Object")
            || !self.names_global("Object")
            || c.arguments.len() != 2
            || !rows::core_only("Object.prototype.hasOwnProperty")
        {
            return None;
        }
        let (Some(object), Some(key)) = (
            c.arguments[0].as_expression(),
            c.arguments[1].as_expression(),
        ) else {
            return None;
        };
        let object = self.expr(object);
        let key = self.expr(key);
        let helper = if !(key.is_str || key.is_num) {
            "_js_has_own"
        } else if let Some(row) = object_has_own(&c.arguments) {
            self.rows.chose(c.span, row);
            row.helper()
        } else {
            let args = (c.arguments.as_slice(), vec![object, key]);
            return Some(match self.ask_static("Object", "hasOwn", args, c.span) {
                Some(py) => py,
                None => self.refuse(c.span, "builtin call Object.hasOwn"),
            });
        };
        Some(Py {
            is_bool: true,
            ..Py::atom(format!("{helper}({}, {})", object.code, key.code))
        })
    }

    /// `callee` names the builtin `Array` (no binding of this module or scope shadows it).
    fn builtin_array(&self, callee: &Expression<'_>) -> bool {
        let Expression::Identifier(id) = strip(callee) else {
            return false;
        };
        // J105-FM4: or a `const` alias of it.
        if id.name != "Array" {
            return self.builtin_alias(id).as_deref() == Some("Array");
        }
        self.names_global("Array")
    }

    /// ADLC B3 (#27, owner ruling: a list that tracks its holes): `new Array(n)` / `Array(n)` (the
    /// builtin `Array`, one argument): `_js_array_holey(n)`, `n` holes (a `_JsHoleyArray`; Node's
    /// `RangeError` for an invalid length), or `[n]` for any other `n`. A hole reads as
    /// `undefined`; what tells a hole from `undefined` raises outside the subset at run time while
    /// any is left. The value carries no list fact of its own, but the list fact is
    /// `isinstance(v, list)` (`types.rs`), so one reaches it through `Array.isArray` narrowing, a
    /// return, parameter or element fact. Every inline path for a list either tests
    /// `type(xs) is list` (which a `_JsHoleyArray` fails, so it takes the runtime's helpers) or is
    /// hole-correct: the `every` / `some` / `filter` / `map` comprehension's `_js_bounded` /
    /// `_js_bounded_map` carry the hole test (J105-TF1X B1; `tests/holey_array.rs` holds the table).
    /// J105-LM9 (M30): the helper and the argument count are the row's (`array_of_length`).
    pub(super) fn array_holey(
        &mut self,
        callee: &Expression<'_>,
        args: &oxc_allocator::Vec<'_, Argument<'_>>,
        position: Position,
        span: Span,
    ) -> Option<Py> {
        if !self.builtin_array(callee) {
            return None;
        }
        // J105-GY5: `Array(...xs)`: how many arguments there are is known at run time.
        if args.iter().any(Argument::is_spread) {
            let row = rows::row_at("Array", position, args, |_| true);
            if let Some(row) = row.filter(|row| !row.is_cores_own()) {
                if row.status == Status::Refuse {
                    return None;
                }
                let construct = format!(
                    "Array(...) by row {} (its helper takes a fixed list of arguments, no spread)",
                    row.id
                );
                return Some(self.refuse(span, construct));
            }
            if dictionary::active().typed("Array") {
                return None;
            }
            let items = self.args_py(args, None, true)?;
            if let Some(row) = row {
                self.rows.chose(span, row);
            }
            let items: Vec<String> = items.into_iter().map(|item| item.code).collect();
            return Some(Py {
                pure: false,
                ..Py::atom(format!(
                    "(lambda *a: [*a] if a[1:] or not a else _js_array_holey(*a))({})",
                    items.join(", ")
                ))
            });
        }
        let row = array_of_length(position, args)?;
        let length = self.expr(args[0].as_expression()?);
        self.rows.chose(span, row);
        Some(Py {
            pure: false,
            ..Py::atom(format!("{}({})", row.helper(), length.code))
        })
    }

    /// An inline arrow passed as a callback: a lambda that also swallows the index and array JS
    /// passes after the element. A parameter may be an array pattern of names (J86), read through
    /// the iterator as a declaration's pattern is.
    pub(super) fn callback(&mut self, a: &ArrowFunctionExpression<'_>) -> Py {
        // J105-OC1: a concise body may hold what only a `def` can (`(x) => (t += x)`: Python's `:=` binds a
        // lambda's own scope). The lambda is tried first, so an arrow it can hold is written as before; the arrow
        // is lowered again as a `def` where the lambda stopped at one of those (`wants_def`).
        // So is one that holds a function only a `def` can be, which would stand outside the lambda.
        let kept = self.slot_kept;
        if a.r#async || a.body.as_expression().is_none() {
            return self.callback_lambda(a);
        }
        if !self.def_may_stand() {
            let (value, reads_loop) = self.kept_lambda(a, kept);
            if reads_loop && !self.def_stands() {
                return self.refuse(
                    a.span,
                    "arrow function a method may keep, inside a callback in a loop",
                );
            }
            return value;
        }
        let marks = (
            self.refusals.len(),
            self.pre.len(),
            self.fn_sources.len(),
            self.rows.selected.len(),
            self.rows.warnings.len(),
        );
        let (sync, reduce) = (self.sync_slot, self.reduce_cb);
        let outer = std::mem::replace(&mut self.wants_def, false);
        let (value, reads_loop) = self.kept_lambda(a, kept);
        let wants_def = std::mem::replace(&mut self.wants_def, outer);
        if !reads_loop && (!wants_def || self.refusals.len() == marks.0) {
            return value;
        }
        self.refusals.truncate(marks.0);
        self.pre.truncate(marks.1);
        self.fn_sources.truncate(marks.2);
        self.rows.selected.truncate(marks.3);
        self.rows.warnings.truncate(marks.4);
        (self.sync_slot, self.reduce_cb) = (sync, reduce);
        self.hoisted_arrow(a)
    }

    /// J105-OC1: a `def` may stand before the statement for a function value written here: not in a lambda (an
    /// optional chain's own, which binds no name of the program, is none), nor in a class body's Python.
    fn def_may_stand(&self) -> bool {
        self.in_callback <= self.chain_lambdas && (!self.scopes.is_empty() || self.module_init)
    }

    /// `def_may_stand` for a value only a `def` can be: `false` in a callback's lambda has the callback itself made
    /// a `def` (`wants_def`).
    pub(super) fn def_stands(&mut self) -> bool {
        self.wants_def |= self.in_callback > self.chain_lambdas;
        self.def_may_stand()
    }

    /// J105-PF1: `v.some((x) => e)` (`every`, `map`, `filter`) where an object of the program holds a function of the
    /// name: `<v's own, called> if type(v) is not list and isinstance(v, dict) else <the fused form>`, so only an object is made a function.
    /// `None`: the call is written the general way.
    pub(super) fn own_or_fused(
        &mut self,
        c: &CallExpression<'_>,
        object: &Expression<'_>,
        method: &str,
    ) -> Option<Py> {
        let Some(Expression::ArrowFunctionExpression(arrow)) =
            c.arguments[0].as_expression().map(strip)
        else {
            return None;
        };
        if !matches!(method, "every" | "some" | "map" | "filter")
            || !matches!(strip(object), Expression::Identifier(_))
            || !self.inlinable_callback(arrow)
        {
            return None;
        }
        let owners = self.ctx.owners_of(method, true);
        self.object_asks
            .insert((method.to_string(), true), owners.len());
        // `Late`: the helper and the fused form stop at the same receivers (`_js_array`).
        if !owners
            .iter()
            .all(|o| matches!(o, Owner::Object | Owner::Held | Owner::Late))
        {
            return None;
        }
        let text = callee_text(&c.callee)?;
        let marks = (
            self.refusals.len(),
            self.pre.len(),
            self.fn_sources.len(),
            self.rows.selected.len(),
            self.rows.warnings.len(),
        );
        let wants_def = self.wants_def;
        let both = self.own_and_fused(c, object, arrow);
        if self.refusals.len() == marks.0
            && self.pre.len() == marks.1
            && let Some((receiver, own, fused)) = both
        {
            let answer = Py::atom(format!(
                "(_js_call_member({0}, {1}, {2}, 1)({own}) if type({0}) is not list and isinstance({0}, dict) else {3})",
                receiver.code,
                py_str(method),
                py_str(&text),
                fused.at(TERNARY)
            ));
            return Some(if receiver.top || fused.top {
                answer.with_fact(None)
            } else {
                answer
            });
        }
        self.refusals.truncate(marks.0);
        self.pre.truncate(marks.1);
        self.fn_sources.truncate(marks.2);
        self.rows.selected.truncate(marks.3);
        self.rows.warnings.truncate(marks.4);
        self.wants_def = wants_def;
        None
    }

    /// `own_or_fused`'s receiver, the function its own method is given and the fused call.
    fn own_and_fused(
        &mut self,
        c: &CallExpression<'_>,
        object: &Expression<'_>,
        arrow: &ArrowFunctionExpression<'_>,
    ) -> Option<(Py, String, Py)> {
        let receiver = self.expr(object);
        let fact = receiver.fact();
        let name = |c: char| c.is_alphanumeric() || c == '_';
        if fact.dict_ && !fact.top || !may_be_object(&fact) || !receiver.code.chars().all(name) {
            return None;
        }
        self.slot_kept = true;
        self.kept_names.clear();
        let (value, reads_loop) = self.kept_lambda(arrow, true);
        let mut own = value.code;
        if reads_loop {
            // The lambda binds what it reads of the loop, as the `def` of a kept arrow does.
            let reads = std::mem::take(&mut self.kept_names);
            if reads.is_empty() || !self.def_may_stand() || self.kept_open.is_some() {
                return None;
            }
            let frame = DefFrame {
                scope: self.scopes.len(),
                catches: self.catch_params.len(),
                reads,
                assigns: BTreeSet::new(),
                catch_read: false,
                start: arrow.span.start,
                binds: BTreeSet::new(),
                kept: BTreeSet::new(),
                kept_catch: false,
            };
            let binds = self.loop_binds(arrow.span, &frame);
            let (head, body) = own.split_once(": ")?;
            let mut params: Vec<&str> = head.split(", ").collect();
            for bind in &binds {
                if !params.contains(&bind.as_str()) {
                    params.push(bind);
                }
            }
            own = format!("{}: {body}", params.join(", "));
        }
        let outer = self.fused_twin.replace(c.span);
        let fused = self.call_inner(c);
        self.fused_twin = outer;
        Some((receiver, own, fused))
    }

    /// J105-GF4: `callback_lambda`, and whether the lambda, one that may be `kept`, reads a binding of a loop: Python
    /// would read the last iteration's.
    fn kept_lambda(&mut self, a: &ArrowFunctionExpression<'_>, kept: bool) -> (Py, bool) {
        if !kept {
            return (self.callback_lambda(a), false);
        }
        let open = self.kept_open.replace(self.scopes.len());
        let outer = std::mem::take(&mut self.kept_loop);
        let value = self.callback_lambda(a);
        self.kept_open = open;
        (value, std::mem::replace(&mut self.kept_loop, outer))
    }

    fn callback_lambda(&mut self, a: &ArrowFunctionExpression<'_>) -> Py {
        let kept = std::mem::take(&mut self.slot_kept);
        if a.r#async {
            // J103-UM2: a kept function's async arrow handed to a combinator's `.map` or as a
            // promise handler.
            if self.in_kept() && self.promise_slots.contains(&a.span) {
                return self.async_callback(a);
            }
            // J105-AS2: in package mode an async arrow is a function value: the nested `def` an
            // arrow used as a value is (a lambda cannot hold a generator body).
            if self.ctx.promise_model && !self.in_kept() {
                if self.in_callback > 0 || self.scopes.is_empty() && !self.module_init {
                    return self.refuse(a.span, "async arrow function inside a callback");
                }
                return self.hoisted_arrow(a);
            }
            let construct = if self.in_kept() {
                KEPT_ASYNC_ARROW_REFUSAL.to_string()
            } else {
                self.keep_hint(ASYNC_ARROW_REFUSAL)
            };
            return self.refuse(a.span, construct);
        }
        let body = match &a.body {
            // J88-2: a block body is a loose nested `def` before the statement (`hoisted_arrow`).
            ArrowFunctionBody::FunctionBody(b) => {
                if !self.def_stands() {
                    return self.refuse(b.span, "block-bodied arrow function in a callback");
                }
                return self.hoisted_arrow(a);
            }
            other => other
                .as_expression()
                .expect("an arrow body is a block or an expression"),
        };
        // J103-U3: a `sort` comparator's parameters are two elements of the receiver.
        let element = self.sort_elem.take().unwrap_or_default();
        // ADLC B3 (#27), R2.13: an object pattern parameter is unpacked by statements, so the
        // arrow is the nested `def` an arrow used as a value is (a lambda has no statements).
        // J105-GY2: so is every parameter but a name and a flat array pattern; inside another
        // callback, that callback is made a `def` first (`def_stands`).
        if !lambda_params(&a.params) {
            if !self.def_stands() {
                return self.refuse(a.params.span, "destructuring parameter");
            }
            return self.hoisted_arrow(a);
        }
        // ADLC B3 (#27), R2.14: a rest parameter, a plain name here.
        let rest = a.params.rest.as_ref().and_then(|r| {
            let id = r.rest.argument.get_binding_identifier()?;
            let py = self.claim_local(id.name.as_str(), id.span);
            Some((id.name.to_string(), py))
        });
        let mut params: Vec<String> = Vec::new();
        let mut scope: HashSet<String> = HashSet::new();
        // (argument name, the names it destructures into)
        let mut unpack: Vec<(String, Vec<String>)> = Vec::new();
        for p in &a.params.items {
            match &p.pattern {
                BindingPattern::BindingIdentifier(id) => {
                    let py = self.claim_local(id.name.as_str(), id.span);
                    scope.insert(id.name.to_string());
                    params.push(py);
                }
                BindingPattern::ArrayPattern(pattern) => {
                    let mut names = Vec::new();
                    for element in &pattern.elements {
                        match element {
                            Some(BindingPattern::BindingIdentifier(id)) => {
                                let py = self.claim_local(id.name.as_str(), id.span);
                                scope.insert(id.name.to_string());
                                names.push(py);
                            }
                            // J105-SCX (EXR B2): a hole binds the compiler's own name, never a
                            // source binding spelled `_`.
                            // (one per hole: a lambda's parameters must differ). A lone hole
                            // where no source `_` is in reach keeps `_` (the same code).
                            None => {
                                let holes = pattern.elements.iter().filter(|e| e.is_none()).count();
                                if holes == 1 && !self.is_local("_") {
                                    names.push("_".to_string());
                                } else {
                                    names.push(format!("_js_hole{}", names.len()));
                                }
                            }
                            Some(_) => unreachable!("`lambda_params`: names and holes only"),
                        }
                    }
                    let arg = format!("_js_arg{}", self.tmp);
                    self.tmp += 1;
                    params.push(arg.clone());
                    unpack.push((arg, names));
                }
                _ => unreachable!("`lambda_params`: a name or an array pattern"),
            }
        }
        // J105-FMX (m2): a parameter a slot may not pass reads `undefined` (JS's arity rule): every
        // callback slot of the subset passes at least the element and its index (a comparator its
        // two elements); any parameter after those takes the default.
        // J105-OC3: a method of the program may pass none.
        for param in params.iter_mut().skip(if kept { 0 } else { 2 }) {
            param.push_str("=_JS_UNDEFINED");
        }
        let callback_params: Vec<String> = scope.iter().cloned().collect();
        if let Some((name, _)) = &rest {
            scope.insert(name.clone());
        }
        self.open_lambda(a.span.start);
        self.push_scope(scope, a.span.start);
        self.note_field_binds(&a.params, a.span, body.span());
        if let Some((name, _)) = &rest {
            self.bind_decl(
                name,
                Fact {
                    list: true,
                    ..Fact::default()
                },
            );
            if let Some(key) = self.var_key(name) {
                self.consts.insert(key);
            }
        }
        for name in callback_params {
            self.bind(&name, element.clone());
            // J90-P: an expression body cannot assign a parameter (an assignment inside an
            // expression is refused), so each is a `const` there, which a guard may narrow.
            if let Some(key) = self.var_key(&name) {
                self.consts.insert(key);
            }
        }
        // J89-5: an annotated parameter declares its data fields (`(o: Omission) => o.count`), as
        // a function's parameter does (`bind_params`).
        for p in &a.params.items {
            if let BindingPattern::BindingIdentifier(id) = &p.pattern {
                self.declare_annotation(id, p.type_annotation.as_deref());
            }
        }
        self.rets.push(None);
        self.in_callback += 1;
        // J105-FX4: the callback's answer is handed to the runtime as it stands (a `map` lambda's
        // element), as an arrow body's is. A `reduce` callback's is its accumulator: the call's
        // answer is wrapped instead (`call`), once.
        let value = match self.reduce_cb {
            Some((span, _)) if span == a.span => {
                let value = self.expr(body);
                if self.f64_out(body, value.clone()).code != value.code {
                    self.reduce_cb = Some((span, true));
                }
                value
            }
            _ => self.exit_expr(body),
        };
        self.in_callback -= 1;
        self.rets.pop();
        self.pop_scope();
        let binds = self.lambda_binds();
        let mut code = value.at(TERNARY);
        // ADLC B3 (#27), R2.14: the rest parameter is the tuple `*_js_rest` caught; the body sees
        // it as a fresh list, bound by a lambda around it.
        if let Some((_, py)) = &rest {
            code = format!("(lambda {py}: {code})(list(_js_rest))");
        }
        for (arg, names) in unpack.iter().rev() {
            code = format!(
                "(lambda {}: {code})(*_js_destructure({arg}, {}))",
                names.join(", "),
                names.len()
            );
        }
        // G7-1 (J95-3): a parameter spelled `_` (`rows.map((_, i) => i)`) takes the name the
        // extra arguments are caught in, so they go to `*_js_extra`; Python refuses a repeated
        // parameter name, so `lambda _, i, *_:` would not even import.
        if rest.is_some() {
            params.push("*_js_rest".to_string());
        } else if params.iter().any(|p| p == "_" || p == "_=_JS_UNDEFINED") || self.is_local("_") {
            // J105-SCX (EXR B2): or a source binding spelled `_` the body may read.
            params.push("*_js_extra".to_string());
        } else {
            params.push("*_".to_string());
        }
        // J93-PF: after `*_`, keyword-only, so no element, index or array reaches them.
        params.extend(binds);
        Py::new(format!("lambda {}: {code}", params.join(", ")), LAMBDA)
    }

    /// J90-P2: an expression that cannot change any array's length or run code that could: names,
    /// literals, member reads (a getter is assumed to have no effect, as the key sorts assume),
    /// `typeof`, `!`, `-`, comparisons, arithmetic, `&&` / `||` / `??`, `?:`, and the calls of the
    /// `pure-builtins` list on such expressions.
    pub(super) fn pure_test(&self, e: &Expression<'_>) -> bool {
        match strip(e) {
            Expression::Identifier(_)
            | Expression::NumericLiteral(_)
            | Expression::StringLiteral(_)
            | Expression::BooleanLiteral(_)
            | Expression::NullLiteral(_) => true,
            Expression::StaticMemberExpression(m) => self.pure_test(&m.object),
            Expression::ComputedMemberExpression(m) => {
                self.pure_test(&m.object) && self.pure_test(&m.expression)
            }
            Expression::UnaryExpression(u) => {
                matches!(
                    u.operator,
                    UnaryOperator::Typeof
                        | UnaryOperator::LogicalNot
                        | UnaryOperator::UnaryNegation
                ) && self.pure_test(&u.argument)
            }
            Expression::BinaryExpression(b) => {
                !matches!(b.operator, BinaryOperator::In | BinaryOperator::Instanceof)
                    && self.pure_test(&b.left)
                    && self.pure_test(&b.right)
            }
            Expression::LogicalExpression(l) => self.pure_test(&l.left) && self.pure_test(&l.right),
            Expression::ConditionalExpression(c) => {
                self.pure_test(&c.test)
                    && self.pure_test(&c.consequent)
                    && self.pure_test(&c.alternate)
            }
            Expression::CallExpression(c) => {
                let known = matches!(strip(&c.callee), Expression::StaticMemberExpression(m)
                    if !m.optional
                        && matches!(strip(&m.object), Expression::Identifier(o)
                            if is_pure_builtin(&format!("{}.{}()", o.name, m.property.name))
                                && self.names_global(&o.name)));
                known
                    && !c.optional
                    && c.arguments
                        .iter()
                        .all(|a| a.as_expression().is_some_and(|e| self.pure_test(e)))
            }
            _ => false,
        }
    }

    /// J90-P2: an arrow `(x) => e` whose body a comprehension may hold in place of the lambda
    /// `callback` makes: one plain parameter (no default, no pattern, no rest), an expression body,
    /// and no function in `e` (one could outlive its element, and a comprehension's variable is
    /// one binding for every element, a lambda's parameter one per call).
    pub(super) fn inlinable_callback(&self, a: &ArrowFunctionExpression<'_>) -> bool {
        let Some(body) = a.body.as_expression() else {
            return false;
        };
        let text = self.text(body.span());
        !a.r#async
            && a.params.rest.is_none()
            && a.params.items.len() == 1
            && a.params.items[0].initializer.is_none()
            && matches!(
                a.params.items[0].pattern,
                BindingPattern::BindingIdentifier(_)
            )
            && !needs_def(body)
            && !text.contains("=>")
            && !text.contains("function")
            && !text.contains("class")
    }

    /// J90-P2: the parameter's Python name and the body of an `inlinable_callback`, lowered as
    /// `callback` lowers it (the parameter a `const` a guard may narrow). J93-PF: `genexp` when
    /// the body is a generator expression's element (`every`, `some`), whose variable a lambda in
    /// it then binds as a default (`open_lambda`).
    pub(super) fn inline_callback(
        &mut self,
        a: &ArrowFunctionExpression<'_>,
        genexp: bool,
        element: Fact,
    ) -> (String, Py) {
        let BindingPattern::BindingIdentifier(id) = &a.params.items[0].pattern else {
            unreachable!("inlinable_callback checked a plain parameter")
        };
        let body = a
            .body
            .as_expression()
            .expect("inlinable_callback checked an expression body");
        let py = self.claim_local(id.name.as_str(), id.span);
        let mut scope = HashSet::new();
        scope.insert(id.name.to_string());
        self.push_scope(scope, a.span.start);
        self.note_field_binds(&a.params, a.span, body.span());
        if genexp {
            self.genexp_scopes.push(self.scopes.len() - 1);
        }
        // J103-U3: an element of the receiver (`element_param`).
        self.bind(id.name.as_str(), element);
        if let Some(key) = self.var_key(id.name.as_str()) {
            self.consts.insert(key);
        }
        self.declare_annotation(id, a.params.items[0].type_annotation.as_deref());
        self.rets.push(None);
        self.in_callback += 1;
        let value = self.expr(body);
        self.in_callback -= 1;
        self.rets.pop();
        if genexp {
            self.genexp_scopes.pop();
        }
        self.pop_scope();
        (py, value)
    }

    /// `s.indexOf(lit, ...)` and `s.slice(...)` where `s` has a hoisted UTF-16 view (`units_of`): the
    /// form reads the view, not the receiver, so it is no row's (an optimizer's rewrite, J105-LM7).
    fn units_method(
        &mut self,
        method: &str,
        receiver: &Py,
        args: &[Py],
        call: &CallExpression<'_>,
        object: &Expression<'_>,
    ) -> Option<Py> {
        match method {
            // J87: a hoisted UTF-16 view answers an ASCII literal needle without a lookup.
            // The helpers take any position (and any slice bound) the general way, so only the
            // receiver (and the needle) need the proof.
            "indexOf"
                if receiver.is_str
                    && !args.is_empty()
                    && args.len() <= 2
                    && matches!(call.arguments.first().and_then(|a| a.as_expression()).map(strip),
                        Some(Expression::StringLiteral(l)) if l.value.as_str().is_some_and(str::is_ascii))
                    && let Some(units) = self.units_of(object, true) =>
            {
                let mut codes = vec![units];
                codes.extend(args.iter().map(|a| a.code.clone()));
                Some(returned(
                    Ret::Num,
                    format!("_js_units_index_of({})", codes.join(", ")),
                ))
            }
            "slice"
                if receiver.is_str
                    && args.len() <= 2
                    && let Some(units) = self.units_of(object, true) =>
            {
                let mut codes = vec![units];
                codes.extend(args.iter().map(|a| a.code.clone()));
                Some(returned(
                    Ret::Str,
                    format!("_js_units_slice({})", codes.join(", ")),
                ))
            }
            _ => None,
        }
    }

    /// J87: a builtin method on a receiver PROVEN to be a list, a string or an index, lowered to the
    /// helper (or Python operation) that answers as the general one does for that receiver: the
    /// phrase's fast form, a row (J105-LM7). None when no fast path covers the call; the caller lowers
    /// it the general way.
    pub(super) fn fast_method(
        &mut self,
        method: &str,
        receiver: &Py,
        args: &[Py],
        as_statement: bool,
        call: &CallExpression<'_>,
        object: &Expression<'_>,
    ) -> Option<Py> {
        let spread = args.iter().any(|a| a.code.starts_with('*'));
        if spread {
            return None;
        }
        if let Some(py) = self.units_method(method, receiver, args, call, object) {
            return Some(py);
        }
        let site = rows::RowCall {
            phrase: rows::Phrase::Method(method, false),
            position: if as_statement {
                dictionary::Position::Statement
            } else {
                dictionary::Position::Call
            },
            receiver: Some(object),
            args: &call.arguments,
            span: call.span,
            callee: None,
        };
        if let Some(py) = self.pick_fast(&site, receiver, args) {
            return Some(py);
        }
        match method {
            // J90-PF: `r.endsWith(lit)` / `r.startsWith(lit)`, `lit` an ASCII string literal and the
            // one argument, `r` a name not proven a `str`: the test the rows' guard makes, made at run
            // time: Python's own word for a `str` (`method.startsWith.ascii`), else the helper. No row
            // says it: a template needs a `when.receiver` type (spec 2.7, T).
            // J105-LM7b: where a class declares the name, the receiver decides (`_js_dispatch`).
            "endsWith" | "startsWith"
                if args.len() == 1
                    && !self.class_method(method)
                    && !receiver.is_str
                    && is_name(&receiver.code)
                    && matches!(call.arguments.first().and_then(|a| a.as_expression()).map(strip),
                        Some(Expression::StringLiteral(l)) if l.value.as_str().is_some_and(str::is_ascii)) =>
            {
                let py = method.to_ascii_lowercase();
                let (r, lit) = (&receiver.code, &args[0].code);
                let affix = self.affix(lit, call.span);
                // J105-OC3: an object of the compile, or a class of another module's function, may have its own.
                let (object, local) = (self.object_slot(method), self.local_method(method));
                if (object || local)
                    && let Some(text) = callee_text(&call.callee)
                {
                    let name = py_str(method);
                    let mut other = if local {
                        format!("_js_dispatch({r}, {name}, _js_m_{method}, {lit})")
                    } else {
                        format!("_js_m_{method}({r}, {lit})")
                    };
                    if object {
                        other = format!(
                            "_js_call_member({r}, {name}, {}, 1)({lit}) if isinstance({r}, dict) else {other}",
                            py_str(&text)
                        );
                    }
                    return Some(Py::atom(format!(
                        "({r}.{py}({affix}) if type({r}) is str else {other})"
                    )));
                }
                Some(Py::boolean(
                    format!(
                        "({r}.{py}({affix}) if type({r}) is str else _js_m_{method}({r}, {lit}))"
                    ),
                    ATOM,
                ))
            }
            _ => None,
        }
    }

    /// J90-2: `(x) => Number.isInteger(x)` is `"integer"`, `(x) => typeof x === 'string'` (or `==`)
    /// is `"string"`: a one-parameter arrow whose body is exactly that test of its parameter, with
    /// `Number` the global. Any other callback is the general `every`. J105-LM9b (M16): the first form
    /// is fused where the `number.isInteger` row answers the test, and records it.
    pub(super) fn every_test(&mut self, e: &Expression<'_>) -> Option<&'static str> {
        let Expression::ArrowFunctionExpression(arrow) = strip(e) else {
            return None;
        };
        if arrow.r#async || arrow.params.items.len() != 1 || arrow.params.rest.is_some() {
            return None;
        }
        // J105-LMF2: a default is part of the test (`(x = 5) => Number.isInteger(x)` holds of a
        // missing element), and a parameter named `Number` is not the global.
        let BindingPattern::BindingIdentifier(param) = &arrow.params.items[0].pattern else {
            return None;
        };
        if arrow.params.items[0].initializer.is_some() || param.name == "Number" {
            return None;
        }
        let is_param = |e: &Expression<'_>| matches!(strip(e), Expression::Identifier(id) if id.name == param.name);
        let body = arrow.body.as_expression()?;
        match strip(body) {
            Expression::CallExpression(call)
                if call.arguments.len() == 1
                    && !call.optional
                    && call.arguments[0].as_expression().is_some_and(is_param) =>
            {
                let Expression::StaticMemberExpression(m) = strip(&call.callee) else {
                    return None;
                };
                let number =
                    matches!(strip(&m.object), Expression::Identifier(id) if id.name == "Number");
                if !number || m.property.name != "isInteger" || !self.names_global("Number") {
                    return None;
                }
                let row = rows::fused_row(
                    "Number.isInteger",
                    "number.isInteger",
                    Position::Call,
                    &call.arguments,
                )?;
                self.rows.selected.push((call.span, row.id.clone()));
                Some("integer")
            }
            Expression::BinaryExpression(b)
                if matches!(
                    b.operator,
                    BinaryOperator::StrictEquality | BinaryOperator::Equality
                ) =>
            {
                let typeof_param = |e: &Expression<'_>| {
                    matches!(strip(e), Expression::UnaryExpression(u)
                        if u.operator == UnaryOperator::Typeof && is_param(&u.argument))
                };
                let string = |e: &Expression<'_>| matches!(strip(e), Expression::StringLiteral(s) if s.value == "string");
                let test = (typeof_param(&b.left) && string(&b.right))
                    || (string(&b.left) && typeof_param(&b.right));
                // J105-LM5d (LMR2 m1): the helper stands for the core's rows of `typeof` and of the comparison. With
                // another row of either (a host's, a `refuse`) the test is lowered as written, and asks them.
                (test && rows::all_core("typeof") && rows::all_core(b.operator.as_str()))
                    .then_some("string")
            }
            _ => None,
        }
    }

    /// J89-3: `(a, b) => t[b] - t[a] || a - b` (descending, `true`) or `(a, b) => t[a] - t[b] ||
    /// a - b` for `t` a Float64Array in scope (non-null assertions and parentheses allowed): the
    /// array's name and the direction. Any other comparator is not a key sort.
    pub(super) fn key_comparator(&self, e: &Expression<'_>) -> Option<(String, bool)> {
        let Expression::ArrowFunctionExpression(arrow) = strip(e) else {
            return None;
        };
        if arrow.r#async || arrow.params.items.len() != 2 || arrow.params.rest.is_some() {
            return None;
        }
        let param = |k: usize| match &arrow.params.items[k].pattern {
            BindingPattern::BindingIdentifier(id) => Some(id.name.to_string()),
            _ => None,
        };
        let (a, b) = (param(0)?, param(1)?);
        if a == b {
            return None;
        }
        let body = arrow.body.as_expression()?;
        let Expression::LogicalExpression(or) = strip(body) else {
            return None;
        };
        if or.operator != LogicalOperator::Or {
            return None;
        }
        let name = |e: &Expression<'_>| match strip(e) {
            Expression::Identifier(id) => Some(id.name.to_string()),
            _ => None,
        };
        fn difference<'b, 'a>(
            e: &'b Expression<'a>,
        ) -> Option<(&'b Expression<'a>, &'b Expression<'a>)> {
            match strip(e) {
                Expression::BinaryExpression(d) if d.operator == BinaryOperator::Subtraction => {
                    Some((&d.left, &d.right))
                }
                _ => None,
            }
        }
        // The tie-break: `a - b`.
        let (l, r) = difference(&or.right)?;
        if name(l)? != a || name(r)? != b {
            return None;
        }
        // The key: `t[x] - t[y]` with {x, y} = {a, b}.
        let (l, r) = difference(&or.left)?;
        let element = |e: &Expression<'_>| match strip(e) {
            Expression::ComputedMemberExpression(m) if !m.optional => {
                Some((self.typed_array(&m.object)?, name(&m.expression)?))
            }
            _ => None,
        };
        let ((t1, x), (t2, y)) = (element(l)?, element(r)?);
        if t1 != t2 || a == t1 || b == t1 {
            return None;
        }
        if x == b && y == a {
            Some((t1, true))
        } else if x == a && y == b {
            Some((t1, false))
        } else {
            None
        }
    }

    /// J90-P: `(a, b) => k(a) - k(b)` (ascending) or `(a, b) => k(b) - k(a)` (descending), where
    /// `k(x)` reads only `x`, other bindings, member reads and `.get(...)` (no compiled class
    /// declares `get`, so it is a Map's): an expression with no effect, whose value for an item is
    /// the same however often it is computed. The arrow, `k(a)` and whether it is descending.
    pub(super) fn keyed_comparator<'b, 'a>(
        &self,
        e: &'b Expression<'a>,
    ) -> Option<(&'b ArrowFunctionExpression<'a>, &'b Expression<'a>, bool)> {
        let Expression::ArrowFunctionExpression(arrow) = strip(e) else {
            return None;
        };
        if arrow.r#async || arrow.params.items.len() != 2 || arrow.params.rest.is_some() {
            return None;
        }
        if arrow.params.items.iter().any(|p| p.initializer.is_some()) {
            return None;
        }
        let param = |k: usize| match &arrow.params.items[k].pattern {
            BindingPattern::BindingIdentifier(id) => Some(id.name.to_string()),
            _ => None,
        };
        let (a, b) = (param(0)?, param(1)?);
        if a == b || matches!(&arrow.body, ArrowFunctionBody::FunctionBody(_)) {
            return None;
        }
        let Expression::BinaryExpression(d) = strip(arrow.body.as_expression()?) else {
            return None;
        };
        if d.operator != BinaryOperator::Subtraction {
            return None;
        }
        // `l` is `k(b)` and `r` is `k(a)`: descending; the other way round: ascending.
        if self.swapped(&d.left, &d.right, &a, &b) {
            return Some((arrow, &d.right, true));
        }
        if self.swapped(&d.right, &d.left, &a, &b) {
            return Some((arrow, &d.left, false));
        }
        None
    }

    /// J90-P2: the `x` of `createHash(alg).update(x, 'utf8').digest('hex')`, `createHash` the
    /// node:crypto adapter (not a local) and `alg` the literal `'sha256'` or `'sha1'`: None for
    /// anything else (the calls are then lowered one by one).
    pub(super) fn hash_chain<'b, 'a>(
        &self,
        c: &'b CallExpression<'a>,
        m: &'b StaticMemberExpression<'a>,
    ) -> Option<(&'static str, &'b Expression<'a>)> {
        let literal = |a: &Argument<'_>, want: &[&'static str]| -> Option<&'static str> {
            match a.as_expression().map(strip) {
                Some(Expression::StringLiteral(s)) => want.iter().copied().find(|w| s.value == *w),
                _ => None,
            }
        };
        if c.optional
            || m.optional
            || c.arguments.len() != 1
            || literal(&c.arguments[0], &["hex"]).is_none()
        {
            return None;
        }
        let Expression::CallExpression(update) = strip(&m.object) else {
            return None;
        };
        let Expression::StaticMemberExpression(um) = strip(&update.callee) else {
            return None;
        };
        if update.optional
            || um.optional
            || um.property.name != "update"
            || update.arguments.len() != 2
            || literal(&update.arguments[1], &["utf8"]).is_none()
        {
            return None;
        }
        let Expression::CallExpression(create) = strip(&um.object) else {
            return None;
        };
        let Expression::Identifier(f) = strip(&create.callee) else {
            return None;
        };
        let adapter = self.hash_fns.contains(f.name.as_str()) && !self.is_scoped(f.name.as_str());
        if !adapter || create.optional || create.arguments.len() != 1 {
            return None;
        }
        let alg = literal(&create.arguments[0], &["sha256", "sha1"])?;
        Some((alg, update.arguments[0].as_expression()?))
    }

    /// J91-2 (#341): the arguments of `parseInt(H.slice(0, N), 16)`, `H` a `hash_chain` and `N` a
    /// whole literal in `[1, 13]`: the algorithm, the hashed value and N. A sha1 hex digest has
    /// 40 digits and a sha256 one 64, so the slice is N digits, all `[0-9a-f]`, and `parseInt`
    /// reads every one of them: the int they spell, below 16**13 = 2**52.
    pub(super) fn hash_int_chain<'b, 'a>(
        &self,
        c: &'b CallExpression<'a>,
    ) -> Option<(&'static str, &'b Expression<'a>, u32)> {
        let number = |a: &Argument<'_>| match a.as_expression().map(strip) {
            Some(Expression::NumericLiteral(n)) if n.value.fract() == 0.0 => Some(n.value),
            _ => None,
        };
        if c.optional || c.arguments.len() != 2 || number(&c.arguments[1]) != Some(16.0) {
            return None;
        }
        let Some(Expression::CallExpression(slice)) = c.arguments[0].as_expression().map(strip)
        else {
            return None;
        };
        let Expression::StaticMemberExpression(sm) = strip(&slice.callee) else {
            return None;
        };
        if slice.optional
            || sm.optional
            || sm.property.name != "slice"
            || slice.arguments.len() != 2
            || number(&slice.arguments[0]) != Some(0.0)
        {
            return None;
        }
        let digits = number(&slice.arguments[1]).filter(|n| (1.0..=13.0).contains(n))?;
        let Expression::CallExpression(digest) = strip(&sm.object) else {
            return None;
        };
        let Expression::StaticMemberExpression(dm) = strip(&digest.callee) else {
            return None;
        };
        if dm.property.name != "digest" {
            return None;
        }
        let (alg, data) = self.hash_chain(digest, dm)?;
        Some((alg, data, digits as u32))
    }

    /// J90-P2: `(a, b) => c1 || c2 || ... || cn`, each `ci` a key difference `k(a) - k(b)` /
    /// `k(b) - k(a)` or a code-point comparison `cmp(k(a), k(b))` / `cmp(k(b), k(a))` (`cmp` an
    /// adapter whose row promises `compare-codepoints`, not a local), every `k` pure as for
    /// `keyed_comparator`: the arrow and per part its `k(a)`, whether it is descending and whether
    /// it is a code-point part. Only a chain of two or more parts, or one code-point part (one
    /// difference alone is `keyed_comparator`'s).
    #[allow(clippy::type_complexity)]
    pub(super) fn lex_comparator<'b, 'a>(
        &self,
        e: &'b Expression<'a>,
    ) -> Option<(
        &'b ArrowFunctionExpression<'a>,
        Vec<(&'b Expression<'a>, bool, bool)>,
    )> {
        let Expression::ArrowFunctionExpression(arrow) = strip(e) else {
            return None;
        };
        if arrow.r#async || arrow.params.items.len() != 2 || arrow.params.rest.is_some() {
            return None;
        }
        if arrow.params.items.iter().any(|p| p.initializer.is_some()) {
            return None;
        }
        let param = |k: usize| match &arrow.params.items[k].pattern {
            BindingPattern::BindingIdentifier(id) => Some(id.name.to_string()),
            _ => None,
        };
        let (a, b) = (param(0)?, param(1)?);
        if a == b || matches!(&arrow.body, ArrowFunctionBody::FunctionBody(_)) {
            return None;
        }
        fn chain<'b, 'a>(e: &'b Expression<'a>, out: &mut Vec<&'b Expression<'a>>) {
            match strip(e) {
                Expression::LogicalExpression(or) if or.operator == LogicalOperator::Or => {
                    chain(&or.left, out);
                    chain(&or.right, out);
                }
                other => out.push(other),
            }
        }
        let mut parts = Vec::new();
        chain(arrow.body.as_expression()?, &mut parts);
        let codepoint = |name: &str| self.codepoint_fns.contains(name) && !self.is_scoped(name);
        let mut keys = Vec::new();
        for part in parts {
            let (l, r, cp) = match part {
                Expression::BinaryExpression(d) if d.operator == BinaryOperator::Subtraction => {
                    (&d.left, &d.right, false)
                }
                Expression::CallExpression(c)
                    if !c.optional
                        && c.arguments.len() == 2
                        && matches!(strip(&c.callee), Expression::Identifier(id) if codepoint(id.name.as_str())) =>
                {
                    (
                        c.arguments[0].as_expression()?,
                        c.arguments[1].as_expression()?,
                        true,
                    )
                }
                _ => return None,
            };
            if self.swapped(l, r, &a, &b) {
                keys.push((r, true, cp));
            } else if self.swapped(r, l, &a, &b) {
                keys.push((l, false, cp));
            } else {
                return None;
            }
        }
        (keys.len() >= 2 || keys.first().is_some_and(|k| k.2)).then_some((arrow, keys))
    }

    /// J90-P: `l` is `r` with `a` read as `b`: the same pure expression of the other parameter.
    fn swapped(&self, l: &Expression<'_>, r: &Expression<'_>, a: &str, b: &str) -> bool {
        match (strip(l), strip(r)) {
            (Expression::Identifier(x), Expression::Identifier(y)) => {
                (x.name == b && y.name == a)
                    || (x.name == y.name && x.name != a && x.name != b && x.name != "undefined")
            }
            (Expression::NumericLiteral(x), Expression::NumericLiteral(y)) => {
                x.value.to_bits() == y.value.to_bits()
            }
            (Expression::StringLiteral(x), Expression::StringLiteral(y)) => x.value == y.value,
            (Expression::StaticMemberExpression(x), Expression::StaticMemberExpression(y)) => {
                !x.optional
                    && !y.optional
                    && x.property.name == y.property.name
                    && self.swapped(&x.object, &y.object, a, b)
            }
            // (A Float64Array's element is J89-3's key sort, `_js_sort_by_f64`, or the general one.)
            (Expression::ComputedMemberExpression(x), Expression::ComputedMemberExpression(y)) => {
                !x.optional
                    && !y.optional
                    && self.typed_array(&x.object).is_none()
                    && self.swapped(&x.object, &y.object, a, b)
                    && self.swapped(&x.expression, &y.expression, a, b)
            }
            (Expression::CallExpression(x), Expression::CallExpression(y)) => {
                fn get<'b, 'a>(
                    c: &'b CallExpression<'a>,
                ) -> Option<(&'b Expression<'a>, &'b Expression<'a>)> {
                    match strip(&c.callee) {
                        Expression::StaticMemberExpression(m)
                            if !c.optional && !m.optional && m.property.name == "get" =>
                        {
                            match c.arguments.as_slice() {
                                [arg] => arg.as_expression().map(|e| (&m.object, e)),
                                _ => None,
                            }
                        }
                        _ => None,
                    }
                }
                let (Some((xo, xa)), Some((yo, ya))) = (get(x), get(y)) else {
                    return false;
                };
                !self.ctx.class_methods.contains("get")
                    && !self.imported_methods.contains("get")
                    && self.swapped(xo, yo, a, b)
                    && self.swapped(xa, ya, a, b)
            }
            _ => false,
        }
    }

    /// J90-P: `lambda <a>, *_: <k(a)>`, `k(a)` lowered in a scope of the comparator's first
    /// parameter alone (as the comparator's own lowering binds it).
    /// J90-PF: the lowered `xs` of an array literal `[...new Set(xs)]` (one spread element, `Set`
    /// the builtin, one plain argument) whose lowering `code` is exactly `[*_JsSet(<xs>)]` (the class
    /// `global.Set.new` names, J105-LM2); None for any other array or text.
    pub(super) fn set_spread(&self, object: &Expression<'_>, code: &str) -> Option<String> {
        let Expression::ArrayExpression(array) = strip(object) else {
            return None;
        };
        let [ArrayExpressionElement::SpreadElement(spread)] = array.elements.as_slice() else {
            return None;
        };
        let Expression::NewExpression(n) = strip(&spread.argument) else {
            return None;
        };
        let builtin = matches!(strip(&n.callee), Expression::Identifier(id)
            if id.name == "Set" && self.names_global("Set"));
        if !builtin
            || n.arguments.len() != 1
            || matches!(n.arguments[0], Argument::SpreadElement(_))
        {
            return None;
        }
        let set = self.new_row("Set", 1)?.helper();
        let inner = code
            .strip_prefix("[*")?
            .strip_prefix(set)?
            .strip_prefix('(')?
            .strip_suffix(")]")?;
        one_expression(inner).then(|| inner.to_string())
    }

    /// J94-5P (G6-12): the `o` and `k` of `Object.hasOwn(o, k) ? o[k] : undefined`, `Object` and
    /// `undefined` the builtins (not a local, not a class), `o` the same name in the test and the
    /// read, and `k` the same name or the same string literal: nothing in the expression runs code
    /// between the test and the read, so reading `o` and `k` once each is the same. J105-LM9 (M30):
    /// the test is the `object.hasOwn` row's, which the fused read (`_js_own_get`) records.
    pub(super) fn own_read<'b, 'c>(
        &mut self,
        c: &'b ConditionalExpression<'c>,
    ) -> Option<(&'b Expression<'c>, &'b Expression<'c>)> {
        let Expression::CallExpression(call) = strip(&c.test) else {
            return None;
        };
        let Expression::StaticMemberExpression(callee) = strip(&call.callee) else {
            return None;
        };
        let builtin = matches!(strip(&callee.object), Expression::Identifier(id)
            if id.name == "Object" && self.names_global("Object"));
        if !builtin || call.optional || callee.optional || callee.property.name != "hasOwn" {
            return None;
        }
        let row = object_has_own(&call.arguments)?;
        let object = call.arguments[0].as_expression()?;
        let key = call.arguments[1].as_expression()?;
        let Expression::ComputedMemberExpression(read) = strip(&c.consequent) else {
            return None;
        };
        let undefined =
            matches!(strip(&c.alternate), Expression::Identifier(u) if self.is_undefined(u));
        let same_name = |a: &Expression<'_>, b: &Expression<'_>| matches!((strip(a), strip(b)), (Expression::Identifier(x), Expression::Identifier(y)) if x.name == y.name);
        let same_key = same_name(key, &read.expression)
            || matches!((strip(key), strip(&read.expression)),
                (Expression::StringLiteral(x), Expression::StringLiteral(y)) if x.value == y.value);
        if !(undefined && !read.optional && same_name(object, &read.object) && same_key) {
            return None;
        }
        self.rows.chose(call.span, row);
        Some((object, key))
    }

    /// J94-4P: `Object.keys(e)` of the builtin `Object` (not a local, not a class), one argument
    /// and no spread, lowered to `code`: the text of `e` (`_js_object_keys(<e>)`). J105-LM9 (M30): the
    /// helper and the count are the `object.keys` row's.
    pub(super) fn object_keys_of(&self, object: &Expression<'_>, code: &str) -> Option<String> {
        let Expression::CallExpression(call) = strip(object) else {
            return None;
        };
        let Expression::StaticMemberExpression(callee) = strip(&call.callee) else {
            return None;
        };
        let builtin = matches!(strip(&callee.object), Expression::Identifier(id)
            if id.name == "Object" && self.names_global("Object"));
        if !builtin || callee.property.name != "keys" {
            return None;
        }
        let keys = rows::fused_row(
            "Object.keys",
            "object.keys",
            Position::Call,
            &call.arguments,
        )?;
        let inner = code
            .strip_prefix(keys.helper())?
            .strip_prefix('(')?
            .strip_suffix(')')?;
        one_expression(inner).then(|| inner.to_string())
    }

    pub(super) fn key_lambda(
        &mut self,
        arrow: &ArrowFunctionExpression<'_>,
        key: &Expression<'_>,
        element: Fact,
    ) -> String {
        let BindingPattern::BindingIdentifier(id) = &arrow.params.items[0].pattern else {
            unreachable!("keyed_comparator matched a plain parameter")
        };
        let py = self.claim_local(id.name.as_str(), id.span);
        let mut scope = HashSet::new();
        scope.insert(id.name.to_string());
        self.open_lambda(arrow.span.start);
        self.push_scope(scope, arrow.span.start);
        // J103-U3: an element of the receiver (`element_param`).
        self.bind(id.name.as_str(), element);
        self.rets.push(None);
        self.in_callback += 1;
        let value = self.expr(key);
        self.in_callback -= 1;
        self.rets.pop();
        self.pop_scope();
        // J93-PF: a generator expression's variable the key reads, keyword-only after `*_`.
        let binds: String = self
            .lambda_binds()
            .iter()
            .map(|b| format!(", {b}"))
            .collect();
        // J105-SCX (EXR B2): the extras never take a source binding's spelling `_`.
        let extra = if py == "_" || self.is_local("_") {
            "*_js_extra"
        } else {
            "*_"
        };
        format!("lambda {py}, {extra}{binds}: {}", value.at(TERNARY))
    }

    /// J105-RF1 (object model 2.3): `Object.defineProperty(o, k, { value: v, writable: true,
    /// enumerable: true, configurable: true })`, `k` a string or number literal (or proven one):
    /// `_js_define_data(o, k, v)`, exactly that descriptor on any receiver, never a promotion.
    fn define_data(&mut self, object: &str, method: &str, c: &CallExpression<'_>) -> Option<Py> {
        if object != "Object"
            || method != "defineProperty"
            || c.arguments.len() != 3
            || !rows::core_only("Object.defineProperty")
        {
            return None;
        }
        self.note_defining_call(method, c); // J105-LM7c
        let args: Vec<&Expression<'_>> = c
            .arguments
            .iter()
            .map(|a| a.as_expression())
            .collect::<Option<_>>()?;
        let Expression::ObjectExpression(d) = strip(args[2]) else {
            return None;
        };
        let mut value = None;
        let mut flags = 0;
        for p in &d.properties {
            let ObjectPropertyKind::ObjectProperty(p) = p else {
                return None;
            };
            if p.computed || p.method || p.kind != PropertyKind::Init {
                return None;
            }
            let PropertyKey::StaticIdentifier(k) = &p.key else {
                return None;
            };
            match k.name.as_str() {
                "value" if value.is_none() => value = Some(&p.value),
                "writable" | "enumerable" | "configurable" if matches!(strip(&p.value), Expression::BooleanLiteral(b) if b.value) =>
                {
                    flags += 1;
                }
                _ => return None,
            }
        }
        let value = value?;
        if flags != 3 {
            return None;
        }
        let literal_key = matches!(
            strip(args[1]),
            Expression::StringLiteral(_) | Expression::NumericLiteral(_)
        );
        let key_fact = self.peek(args[1]);
        if !(literal_key || key_fact.is_str || key_fact.is_num) {
            return None;
        }
        let o = self.expr(args[0]);
        let k = self.expr(args[1]);
        let v = self.exit_expr(value);
        Some(Py::atom(format!(
            "_js_define_data({}, {}, {})",
            o.code, k.code, v.code
        )))
    }

    /// J88-2: `Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, ms)`, the one spelling of
    /// a synchronous sleep: nothing can notify that fresh buffer. J105-LM9 (M20): the `atomics.wait.sleep`
    /// row's helper, given `ms` alone; the row's guard says the count and the two zeros, the fresh
    /// buffer is tested here, so the row (or a host's in its place, J105-LMF1) is taken by id and never by
    /// `pick`. Any other wait is refused in the `atomics.wait` row's words; so is one where `Int32Array` or `SharedArrayBuffer`
    /// is not the global (J105-LM9b: Node throws a TypeError for a module class of the name).
    fn atomics_wait(&mut self, c: &CallExpression<'_>) -> Option<Py> {
        if !self.names_global("Atomics") {
            return Some(self.refuse(c.span, "builtin call Atomics.wait"));
        }
        let made_by = |a: &Argument<'_>, name: &str| match a.as_expression().map(strip) {
            Some(Expression::NewExpression(n)) => {
                matches!(strip(&n.callee), Expression::Identifier(i) if i.name == name)
                    && self.names_global(name)
            }
            _ => false,
        };
        let fresh = c.arguments.first().is_some_and(|a| {
            made_by(a, "Int32Array")
                && matches!(a.as_expression().map(strip), Some(Expression::NewExpression(n))
                    if matches!(n.arguments.as_slice(), [b] if made_by(b, "SharedArrayBuffer")
                        && matches!(b.as_expression().map(strip), Some(Expression::NewExpression(s))
                            if whole_words(&s.arguments))))
        });
        let row = rows::row_at("Atomics.wait", Position::Call, &c.arguments, |row| {
            fresh || row.id != "atomics.wait.sleep"
        })?;
        self.rows.chose(c.span, row);
        if row.status == Status::Refuse {
            return Some(self.refuse(c.span, row.why.clone()));
        }
        let args = if row.id == "atomics.wait.sleep" {
            vec![self.expr(c.arguments.last()?.as_expression()?)]
        } else {
            let (min, max) = row.min_max();
            if !(min..=max).contains(&c.arguments.len()) {
                return Some(self.refuse(c.span, "argument count for Atomics.wait"));
            }
            match self.args_py(&c.arguments, row.callback, false) {
                Some(args) => args,
                None => return Some(Py::atom("None")),
            }
        };
        let mut all = row.bind.clone();
        all.extend(args.into_iter().map(|a| a.code));
        let code = format!("{}({})", row.helper(), all.join(", "));
        Some(returned(ret_of(row.returns), code))
    }

    /// J105-LM3 (M18): the guarded row of `<object>.<method>(...)` that holds with a spread argument
    /// counted as one, where the site has one (`args_py` refuses the spread itself).
    fn counted_row(
        &self,
        object: &str,
        method: &str,
        c: &CallExpression<'_>,
    ) -> Option<&'static Meaning> {
        let spread = |a: &Argument<'_>| matches!(a, Argument::SpreadElement(_));
        if !c.arguments.iter().any(spread) {
            return None;
        }
        let unknown = ArgSite {
            values: V_ALL,
            literal: None,
        };
        let site = Site {
            position: self.call_position(c.span),
            receiver: V_ALL,
            args: vec![unknown; c.arguments.len()],
            spread: false,
            right: None,
        };
        dictionary::active()
            .select(&format!("{object}.{method}"), &site)
            .filter(|row| row.guarded)
    }

    pub(super) fn static_call(&mut self, object: &str, method: &str, c: &CallExpression<'_>) -> Py {
        // J105-RF1 (object model 2.3): a reflective write's receiver noted for rule P; a
        // compile-time default descriptor is `_js_define_data`, which never promotes.
        if matches!(object, "Object" | "Reflect") && self.is_host_global(object) {
            if let Some(py) = self.define_data(object, method, c) {
                return py;
            }
            self.note_reflective_call(object, method, c);
            // J105-RF2 (object model 5.4): `Object.create(null)` is a null-prototype object, a
            // `_JsObj` with no prototype when rule P promotes the site.
            if object == "Object"
                && method == "create"
                && self.is_object_create_null(c)
                && let Some(row) = rows::fused_row(
                    "Object.create",
                    "object.create",
                    self.call_position(c.span),
                    &c.arguments,
                )
            {
                // J105-PMX: the `object.create` row's meaning for a `null` literal, written as this
                // allocation site (rule P); the row's proofs see it selected here.
                self.rows.chose(c.span, row);
                return Py::atom(if self.ctx.reflect.promotes(&self.ctx.path, c.span.start) {
                    "_js_ob_null_proto()".to_string()
                } else {
                    "_JsNullProto()".to_string()
                });
            }
            // J105-G1CXd: `Object.create(p)` with any other prototype: its row's answer, which is a
            // `dict` when `p` is `Object.prototype`; promoted, `Object.create(p, {})`, which means the
            // same and always answers a `_JsObj` (or the class's instance).
            if object == "Object" && method == "create" && c.arguments.len() == 1 {
                let py = self.static_row_call(object, method, c);
                let site = (self.ctx.path.clone(), c.span.start);
                let promoted = self.ctx.reflect.creates.contains(&site);
                return match py.code.strip_prefix("_js_ob_create(") {
                    Some(args) if promoted && !args.starts_with('*') => {
                        let args = args.strip_suffix(')').unwrap_or(args);
                        Py::atom(format!("_js_ob_create({args}, {{}})"))
                    }
                    _ => py,
                };
            }
            // J105-G1CXa (M3): so is `Object.fromEntries(...)`: its row's answer.
            if object == "Object" && method == "fromEntries" {
                let py = self.static_row_call(object, method, c);
                return self.allocated(c.span.start, py);
            }
        }
        let py = self.static_row_call(object, method, c);
        if object == "JSON" && method == "parse" && self.is_host_global(object) {
            return self.parsed(c.span.start, py);
        }
        py
    }

    /// `static_call` once rule P has seen the call.
    fn static_row_call(&mut self, object: &str, method: &str, c: &CallExpression<'_>) -> Py {
        if object == "JSON" && method == "parse" && self.is_host_global(object) {
            self.note_parsed_text(c);
        }
        // J105-RF2 (object model 7.1): the target of `Proxy.revocable(target, handler)`, noted for rule P; the call
        // is the row `proxy.revocable` (J105-LM2c).
        if object == "Proxy"
            && method == "revocable"
            && c.arguments.len() <= 2
            && self.is_host_global(object)
            && let Some(target) = c.arguments.first().and_then(|a| a.as_expression())
        {
            let recv = self.reflect_recv(target);
            self.note_site(recv, c.span);
        }
        // J88-2: a function of a namespace-imported Node module, or a Node global's static
        // (`Buffer.from`): its adapter row, called with the arguments as given.
        let adapter = match self.namespaces.get(object) {
            Some(module) => {
                let module = module.clone();
                match self.ctx.adapters.import(&module, method) {
                    Some(a) if a.kind == AdapterKind::Function => Some(a),
                    _ => {
                        let construct = format!("{module} function {method}: no declared adapter");
                        return self.refuse(c.span, construct);
                    }
                }
            }
            None => self
                .ctx
                .adapters
                .global(&format!("{object}.{method}"))
                .filter(|a| a.kind == AdapterKind::Function),
        };
        if let Some(adapter) = adapter {
            let host = self.host_row(&adapter.py_name);
            let Some(args) = self.args(&c.arguments, None, false) else {
                return Py::atom("None");
            };
            if args.iter().any(|a| a.starts_with('*')) {
                let takes = self.ctx.adapters.arities.get(&adapter.py_name).copied();
                return Py::atom(Self::host_spread(&host, takes, &args));
            }
            return Py::atom(format!("{host}({})", args.join(", ")));
        }
        if object == "Atomics"
            && method == "wait"
            && let Some(py) = self.atomics_wait(c)
        {
            return py;
        }
        // J105-GE1: the phrase's rows (`rows.rs`); its unguarded row is written below.
        let call = rows::RowCall {
            phrase: rows::Phrase::Static(object, method),
            position: self.call_position(c.span),
            receiver: None,
            args: &c.arguments,
            span: c.span,
            callee: None,
        };
        let picked = match self.pick(&call) {
            rows::Pick::Done(py) => return py,
            rows::Pick::Base(row) => Some(row),
            rows::Pick::None => None,
        };
        let Some(row) = picked else {
            let construct = format!("builtin call {object}.{method}");
            return self.refuse(c.span, construct);
        };
        let (helper, (min, max), ret) = (row.helper(), row.min_max(), ret_of(row.returns));
        if c.arguments.len() < min || c.arguments.len() > max {
            // J105-LM3 (M18): a spread site meets no `arity` guard, so a row that takes this many written
            // arguments (`json.stringify.with`) was not chosen: the refusal is that row's.
            if let Some(row) = self.counted_row(object, method, c) {
                if row.status == Status::Refuse {
                    return self.refuse(c.span, row.why.clone());
                }
                if self.args_py(&c.arguments, row.callback, false).is_none() {
                    return Py::atom("None");
                }
            }
            let construct = format!("argument count for {object}.{method}");
            return self.refuse(c.span, construct);
        }
        // J87-3: `Math.max(...xs)` / `Math.min(...xs)` spread an array PROVEN to be a list (a
        // Python `*` over anything else, a dict's keys say, is not JS's iterator).
        if object == "Math" && (method == "max" || method == "min") {
            let mut codes = Vec::new();
            // J105-TF2: every argument never a float `_js_double_out` would change, the answer is
            // one of them or `_js_extreme`'s (through `_js_num` and `_js_double_out`): no wrap
            // where it leaves (`maybe_float_out`). A spread may hold anything.
            let mut exact = row.is_cores_own();
            for arg in &c.arguments {
                match arg {
                    Argument::SpreadElement(spread) => {
                        // ADLC B3 (#27), R2.14: any iterable, as `_js_spread_args` reads it.
                        self.generator_call_ok =
                            matches!(strip(&spread.argument), Expression::CallExpression(_))
                                && !calls_a_choice(&spread.argument);
                        let value = self.spread_value(&spread.argument);
                        self.generator_call_ok = false;
                        let text = callee_text(&spread.argument)
                            .map_or("None".to_string(), |t| py_str(&t));
                        let last = if std::ptr::eq(arg, c.arguments.last().expect("one")) {
                            "True"
                        } else {
                            "False"
                        };
                        codes.push(format!("*_js_spread_args({}, {text}, {last})", value.code));
                        exact = false;
                    }
                    other => {
                        let e = other.as_expression().expect("not a spread");
                        let value = self.expr(e);
                        exact &= value.exact();
                        codes.push(value.code);
                    }
                }
            }
            return Py {
                canon: exact,
                ..returned(ret, format!("{helper}({})", codes.join(", ")))
            };
        }
        // J103-UX3 (review 2, M3): `Array.from(items, mapFn)`'s mapFn is a callback as `.map`'s
        // is: an inline arrow or a module function by name, called with as many of (value,
        // index) as it declares (JS ignores the rest); any other value is refused, as there.
        // J105-DX2: the row's `callback` (`array.from`: 1).
        let callback = row.callback;
        // J105-NG1, J105-GY2: a row of any number of arguments (`console.error('X', ...args)`, `Object.assign({}, ...xs)`)
        // takes a spread one too, iterated as JS iterates it (`_js_spread_args`).
        let Some(args) = self.args_py(&c.arguments, callback, max == usize::MAX) else {
            return Py::atom("None");
        };
        // J103-U2: under a fact the argument's type proves (a `typeof x === 'number'` split,
        // RULES.md *J103-U2*), the helper's own first answer: a safe int (`int_`) is finite,
        // integral and its own `Math.trunc`; a float (`f64`) is finite exactly when
        // `math.isfinite` says so. Not for an optimistic argument, nor a spread.
        if let [x] = args.as_slice()
            && !x.top
            && x.is_num
            && x.is_double
            && !x.code.starts_with('*')
        {
            match helper {
                "_js_number_is_finite" | "_js_number_is_integer" if x.is_int && x.pure => {
                    return Py::boolean("True", ATOM);
                }
                "_js_number_is_finite" if x.is_f64 => {
                    return Py::boolean(format!("_js_math.isfinite({})", x.code), ATOM);
                }
                "_js_trunc" if x.is_int => {
                    return Py {
                        is_num: true,
                        is_double: true,
                        is_int: true,
                        pure: x.pure,
                        ..Py::new(x.code.clone(), x.prec)
                    };
                }
                _ => {}
            }
        }
        let args: Vec<String> = args.into_iter().map(|a| a.code).collect();
        // J90-P3: `Array.isArray(x)` is `_js_is_array`'s own test, inline (no call).
        // J105-RFX (RFR B4): not where a file of the compile can make a Proxy (J105-LM8b): a proxy is not a `list`, and a
        // revoked one throws (`_js_is_array`).
        if helper == "_js_is_array" && args.len() == 1 && !self.ctx.proxies {
            return Py::boolean(format!("isinstance({}, list)", args[0]), ATOM);
        }
        // J90-P3: `Number.isInteger(x)`, `x` a name or an element read: a plain int a double holds
        // exactly is `_js_number_is_integer`'s first answer (True), inline; anything else asks it.
        // J105-LMF2: an element read may run a getter or a proxy's trap, so it is bound where `:=`
        // can stand, and asks the helper elsewhere.
        if helper == "_js_number_is_integer"
            && args.len() == 1
            && let Some(e) = c.arguments[0].as_expression()
            && let Some((first, x)) = self.read_once(e, &args[0])
        {
            return Py::boolean(
                format!(
                    "(type({first}) is int and -2**53 <= {x} <= 2**53 or _js_number_is_integer({x}))"
                ),
                ATOM,
            );
        }
        // J103-UX2 (row c): `Object.hasOwn(x, 'k')`, `x` a name (read twice, no effect), `'k'` a
        // string literal: a plain object (`dict`) owns exactly its keys, `_js_object_has_own`'s
        // own answer for a `dict` and a `str` key, inline; anything else asks it.
        if helper == "_js_object_has_own"
            && args.len() == 2
            && is_name(&args[0])
            && c.arguments[1]
                .as_expression()
                .is_some_and(|e| matches!(strip(e), Expression::StringLiteral(_)))
        {
            let (x, k) = (&args[0], &args[1]);
            return Py::boolean(
                format!("({k} in {x} if type({x}) is dict else _js_object_has_own({x}, {k}))"),
                ATOM,
            );
        }
        returned(ret, format!("{helper}({})", args.join(", ")))
    }

    /// J90-P: the `x` of `Object.entries(x)` (`Object` the global), or of `f(x)` where `f` is a
    /// module `const` arrow `(v) => Object.entries(v)` no scope shadows. J105-LM9 (M30): the call the
    /// `object.entries` row answers, which the phrase that fuses it (`_js_map_entries`) records.
    pub(super) fn entries_source<'b, 'a>(
        &mut self,
        e: &'b Expression<'a>,
    ) -> Option<&'b Expression<'a>> {
        let Expression::CallExpression(c) = strip(e) else {
            return None;
        };
        let row = rows::fused_row(
            "Object.entries",
            "object.entries",
            Position::Call,
            &c.arguments,
        )?;
        let arg = c.arguments.first()?.as_expression()?;
        if c.optional {
            return None;
        }
        let ok = match strip(&c.callee) {
            Expression::StaticMemberExpression(m) => {
                !m.optional
                    && m.property.name == "entries"
                    && matches!(strip(&m.object), Expression::Identifier(o)
                        if o.name == "Object" && self.names_global("Object"))
            }
            Expression::Identifier(f) => {
                self.entries_aliases.contains(f.name.as_str())
                    && !self.is_scoped(f.name.as_str())
                    && self.names_global("Object")
            }
            _ => false,
        };
        if !ok {
            return None;
        }
        self.rows.chose(c.span, row);
        Some(arg)
    }
}

/// J105-LMF2: the byte length of a shared buffer that holds at least one whole Int32, written as a
/// literal: any other is evaluated, and may be Node's RangeError.
fn whole_words(args: &[Argument<'_>]) -> bool {
    matches!(args, [n] if matches!(n.as_expression().map(strip), Some(Expression::NumericLiteral(n))
        if n.value >= 4.0 && n.value % 4.0 == 0.0 && n.value <= f64::from(u16::MAX)))
}

/// J105-LM9 (M30): the row of `new Array(n)` or `Array(n)`, one argument: the holey array.
fn array_of_length(position: Position, args: &[Argument<'_>]) -> Option<&'static Meaning> {
    let id = match position {
        Position::New => "global.Array.new.one",
        _ => "global.Array.call.one",
    };
    rows::fused_row("Array", id, position, args)
}

/// J105-LM9 (M30): the row of `Object.hasOwn(o, k)`, for a phrase that means or contains it.
fn object_has_own(args: &[Argument<'_>]) -> Option<&'static Meaning> {
    rows::fused_row("Object.hasOwn", "object.hasOwn", Position::Call, args)
}

/// J90-P: `(v) => Object.entries(v)` (casts allowed): one plain parameter, an expression body
/// that is exactly that call of it.
pub(super) fn is_entries_alias(a: &ArrowFunctionExpression<'_>) -> bool {
    // J105-LMF2: an async arrow answers a promise, a default is another answer, and a parameter
    // named `Object` is not the global.
    if a.r#async
        || a.params.items.len() != 1
        || a.params.items[0].initializer.is_some()
        || a.params.rest.is_some()
    {
        return false;
    }
    let BindingPattern::BindingIdentifier(param) = &a.params.items[0].pattern else {
        return false;
    };
    if param.name == "Object" {
        return false;
    }
    if matches!(&a.body, ArrowFunctionBody::FunctionBody(_)) {
        return false;
    }
    let Some(body) = a.body.as_expression() else {
        return false;
    };
    let Expression::CallExpression(c) = strip(body) else {
        return false;
    };
    !c.optional
        && matches!(strip(&c.callee), Expression::StaticMemberExpression(m)
            if !m.optional && m.property.name == "entries"
                && matches!(strip(&m.object), Expression::Identifier(o) if o.name == "Object"))
        && matches!(c.arguments.as_slice(), [arg]
            if matches!(arg.as_expression().map(strip), Some(Expression::Identifier(x)) if x.name == param.name))
}

pub(super) fn is_entries_call(e: &Expression<'_>) -> bool {
    matches!(strip(e), Expression::CallExpression(c)
        if c.arguments.is_empty()
            && matches!(strip(&c.callee), Expression::StaticMemberExpression(m) if m.property.name == "entries"))
}

pub(super) fn is_array_index(key: &str) -> bool {
    !key.is_empty()
        && key.bytes().all(|b| b.is_ascii_digit())
        && (key == "0" || !key.starts_with('0'))
}

impl Lowerer<'_> {
    /// J105-LM7: what `s.replace(<arg>, '')` takes off the ends of `s`, `arg` a regex literal
    /// (`strip_class`): `str`'s method and its characters.
    pub(super) fn strip_run(&self, arg: Option<&Argument<'_>>) -> Option<(&'static str, String)> {
        let (pattern, global) = self.regex_pattern(arg)?;
        strip_class(&pattern, global)
    }
}

/// J94-4P: `^[C]+` as `("lstrip", C)` and `[C]+$` as `("rstrip", C)`, for a class `C` that lists
/// characters one by one: a space, a printable ASCII character other than `\\ ] [ ^ -`, or one of
/// the escapes `\\t \\n \\r \\f \\v`. Anything else (a range, a negation, a class escape, an empty
/// class, another quantifier) is None.
/// J94-7P (G6-16): with the `g` flag, only `^[C]+|[C]+$` (the same `C` twice) is taken, as
/// `("strip", C)`; a one-sided form keeps G6-5's no-flag condition.
fn strip_class(pattern: &str, global: bool) -> Option<(&'static str, String)> {
    let (side, class) = if global {
        let (left, right) = pattern.split_once("]+|[")?;
        let class = left.strip_prefix("^[")?;
        (class == right.strip_suffix("]+$")?).then_some(())?;
        ("strip", class)
    } else if let Some(rest) = pattern.strip_prefix("^[") {
        ("lstrip", rest.strip_suffix("]+")?)
    } else {
        ("rstrip", pattern.strip_prefix('[')?.strip_suffix("]+$")?)
    };
    let mut chars = String::new();
    let mut it = class.chars();
    while let Some(c) = it.next() {
        let ch = match c {
            '\\' => match it.next()? {
                't' => '\t',
                'n' => '\n',
                'r' => '\r',
                'f' => '\u{0c}',
                'v' => '\u{0b}',
                _ => return None,
            },
            ' ' => ' ',
            c if c.is_ascii_graphic() && !"\\][^-".contains(c) => c,
            _ => return None,
        };
        chars.push(ch);
    }
    (!chars.is_empty()).then_some((side, chars))
}

/// The text between a call's parentheses is one balanced expression (no `), (` splitting it
/// into two), and not empty.
pub(super) fn one_expression(inner: &str) -> bool {
    let mut depth = 0i32;
    let mut quote: Option<char> = None;
    let mut escaped = false;
    for ch in inner.chars() {
        if let Some(q) = quote {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == q {
                quote = None;
            }
            continue;
        }
        match ch {
            '"' | '\'' => quote = Some(ch),
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => {
                depth -= 1;
                if depth < 0 {
                    return false;
                }
            }
            _ => {}
        }
    }
    depth == 0 && quote.is_none() && !inner.is_empty()
}

/// J94-4P: an object literal whose every property is `key: value` (or the shorthand) for an
/// identifier or string key other than `__proto__`: no spread, method, accessor or computed key,
/// so it builds a plain object whose prototype is `Object.prototype`, a `dict` in Python.
pub(super) fn plain_object(o: &ObjectExpression<'_>) -> bool {
    o.properties.iter().all(|p| {
        let ObjectPropertyKind::ObjectProperty(p) = p else {
            return false;
        };
        if p.computed || p.method || p.kind != PropertyKind::Init {
            return false;
        }
        match &p.key {
            PropertyKey::StaticIdentifier(key) => key.name != "__proto__",
            PropertyKey::StringLiteral(key) => key.value != "__proto__",
            _ => false,
        }
    })
}

/// J94-4 (#316 G6): an object literal whose every property is `key: name` (or the shorthand
/// `name`) for an identifier key other than `__proto__` and an identifier value: each key and the
/// name it holds. `None` for anything else (a spread, a computed or quoted key, a method, any
/// other value), so only a plain table of functions is a `fn_objects` entry.
pub(super) fn fn_table(o: &ObjectExpression<'_>) -> Option<HashMap<String, String>> {
    let mut table = HashMap::new();
    for p in &o.properties {
        let ObjectPropertyKind::ObjectProperty(p) = p else {
            return None;
        };
        if p.computed || p.method || p.kind != PropertyKind::Init {
            return None;
        }
        let PropertyKey::StaticIdentifier(key) = &p.key else {
            return None;
        };
        if key.name == "__proto__" {
            return None;
        }
        let Expression::Identifier(value) = &p.value else {
            return None;
        };
        table.insert(key.name.to_string(), value.name.to_string());
    }
    if table.is_empty() { None } else { Some(table) }
}

/// J105-FM3 (FM1 spec 3.2): the callback methods whose last argument is the callback's `this`.
pub(super) fn takes_this_arg(method: &str) -> bool {
    dictionary::active().is_listed(dictionary::NamesKind::ThisArgCallbacks, method)
}

/// J105-FM3: `String.prototype`'s legacy HTML methods (Annex B), which no other builtin
/// prototype of the subset has.
pub(super) fn is_legacy_html_method(name: &str) -> bool {
    dictionary::active().is_listed(dictionary::NamesKind::LegacyHtml, name)
}

/// J105-OC1: a concise body that assigns a name (`(x) => (t += x)`, `() => n++`), or names by a pattern, itself or
/// in an operand. J105-GY3: or that makes an object with a method or an accessor, which is a `def` before the
/// statement. A form not listed here is no error: the assignment or the method in it stays refused.
fn needs_def(body: &Expression<'_>) -> bool {
    match strip(body) {
        Expression::AssignmentExpression(a) => {
            matches!(
                &a.left,
                AssignmentTarget::AssignmentTargetIdentifier(_)
                    | AssignmentTarget::ArrayAssignmentTarget(_)
                    | AssignmentTarget::ObjectAssignmentTarget(_)
            ) || needs_def(&a.right)
        }
        Expression::UpdateExpression(u) => matches!(
            &u.argument,
            SimpleAssignmentTarget::AssignmentTargetIdentifier(_)
        ),
        Expression::LogicalExpression(l) => needs_def(&l.left) || needs_def(&l.right),
        Expression::BinaryExpression(b) => needs_def(&b.left) || needs_def(&b.right),
        Expression::ConditionalExpression(c) => [&c.test, &c.consequent, &c.alternate]
            .into_iter()
            .any(needs_def),
        Expression::SequenceExpression(s) => s.expressions.iter().any(needs_def),
        Expression::UnaryExpression(u) => needs_def(&u.argument),
        Expression::ObjectExpression(o) => o.properties.iter().any(|p| match p {
            ObjectPropertyKind::ObjectProperty(p) => {
                p.method || p.kind != PropertyKind::Init || needs_def(&p.value)
            }
            ObjectPropertyKind::SpreadProperty(s) => needs_def(&s.argument),
        }),
        Expression::TemplateLiteral(t) => t.expressions.iter().any(needs_def),
        Expression::ArrayExpression(a) => a
            .elements
            .iter()
            .filter_map(|e| e.as_expression())
            .any(needs_def),
        Expression::CallExpression(c) => c
            .arguments
            .iter()
            .filter_map(Argument::as_expression)
            .any(needs_def),
        _ => false,
    }
}

/// J105-GY2: what a lambda's head can bind: names, array patterns of names and holes, a rest that is a name. A
/// default, an object pattern, a nested one or one with a rest is unpacked by statements.
fn lambda_params(params: &FormalParameters<'_>) -> bool {
    params.items.iter().all(|p| {
        p.initializer.is_none()
            && match &p.pattern {
                BindingPattern::BindingIdentifier(_) => true,
                BindingPattern::ArrayPattern(a) => {
                    a.rest.is_none()
                        && a.elements
                            .iter()
                            .flatten()
                            .all(|e| matches!(e, BindingPattern::BindingIdentifier(_)))
                }
                _ => false,
            }
    }) && params
        .rest
        .as_ref()
        .is_none_or(|r| matches!(r.rest.argument, BindingPattern::BindingIdentifier(_)))
}

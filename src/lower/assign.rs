//! assignments, updates and declarations of variables (split out of `src/lower.rs` by J105-LS; no logic changed).

use super::members::HostOf;
use super::*;

impl<'s> Lowerer<'s> {
    /// J89-2: `x++`, `++x`, `x--` or `--x` whose value is unused, `x` a local name: `x` becomes
    /// `_js_inc(x)` / `_js_dec(x)` (ToNumeric, then plus or minus one: a string `"1"` becomes 2,
    /// where `x += 1` would concatenate), or `_js_num(x + 1)` when `x` is proven a number.
    pub(super) fn update_stmt(
        &mut self,
        u: &UpdateExpression<'_>,
        indent: usize,
        out: &mut Vec<String>,
    ) {
        // J105-SY1 (row 3): `this.#n++;`.
        if let Some(code) = self.private_update(u, true) {
            out.push(format!("{}{}", pad(indent), code.code));
            return;
        }
        if let Some(code) = self.update_element(u) {
            out.push(format!("{}{code}", pad(indent)));
            return;
        }
        if let Some(code) = self.update_property(u) {
            out.push(format!("{}{code}", pad(indent)));
            return;
        }
        let SimpleAssignmentTarget::AssignmentTargetIdentifier(id) = &u.argument else {
            self.refuse(
                u.span,
                "update of anything but a local name or an element of a local",
            );
            return;
        };
        let target = self.local_target(id.name.as_str(), id.span);
        if let Some(check) = self.early_check(id.name.as_str(), id.span.start) {
            out.push(format!("{}{check}", pad(indent)));
        }
        if !target.is_num {
            self.check_carried(id.name.as_str(), &target);
        }
        let plus = u.operator == UpdateOperator::Increment;
        let (code, fact) = if target.is_num {
            operators::updated(&target.code, &target, plus)
        } else {
            let helper = if plus { "_js_inc" } else { "_js_dec" };
            (format!("{helper}({})", target.code), Fact::default())
        };
        // ADLC B3 (#27): the binding now holds a number that may leave the binding's former range
        // (`i--` below an index's 0): bound as any assignment is, so no index fact outlives it
        // (else a guard dropping `0 <=` read `xs[-1]` as Python's last element). A target not
        // proven a number may be a BigInt: nothing is known of it.
        self.bind(id.name.as_str(), fact);
        out.push(format!("{}{} = {code}", pad(indent), target.code));
    }

    /// ADLC B3 (#27), R2.11: an identifier assignment used as a value, lowered with an assignment
    /// expression (`:=`): `x = e` is `(x := e)`, `x op= e` is `(x := <x op e>)`, and the logical
    /// forms keep their short circuit: `x ??= e` is `(x if not _js_is_nullish(x) else (x := e))`,
    /// `x ||= e` is `(x if _js_truthy(x) else (x := e))`, `x &&= e` is
    /// `((x := e) if _js_truthy(x) else x)`. The value is the right-hand side (or the unchanged
    /// `x`), never a re-read. Python binds a walrus in the enclosing function, so it is refused
    /// wherever that is not the scope JS assigns: inside a lambda, callback, comprehension or
    /// generator expression, and for a name that is neither a local of the function being lowered
    /// nor a module-level `let` it writes (declared `global` there; J105-OP2). Every compound
    /// operator is `compound`'s (J105-OP2). A member target is `member_assign_expr`'s (J105-OP2,
    /// `lower/temps.rs`); destructuring is the statement form. The value is impure, so no expansion
    /// reads it twice, and `local_target` records the write (nonlocal, loop closures, hoisted
    /// views, facts).
    /// J105-FMX (M2): `await value` of a value that may be a thenable, erased: `_js_adopt`, after
    /// an inline test that answers a value no `await` adopts (a dict without a `then` key, a
    /// primitive, a list) as it is, at the cost of a type test. The value is bound by `:=` where
    /// one may stand, else the call alone.
    pub(super) fn adopt(&mut self, value: Py) -> Py {
        let (bind, name) = if is_name(&value.code) {
            (value.code.clone(), value.code.clone())
        } else if !self.scopes.is_empty() && self.walrus_ok() {
            self.hot_tmp += 1;
            let t = format!("_js_h{}", self.hot_tmp);
            (format!("({t} := {})", value.code), t)
        } else {
            return Py::atom(format!("_js_adopt({})", value.code));
        };
        // A proven plain object needs only the key test.
        let test = if value.fact().dict_ && !value.fact().top {
            format!("\"then\" not in {bind}")
        } else {
            format!(
                "type({bind}) is dict and \"then\" not in {name} or type({name}) in _JS_NO_THEN"
            )
        };
        Py::new(format!("({name} if {test} else _js_adopt({name}))"), ATOM)
    }

    pub(super) fn walrus_ok(&self) -> bool {
        self.no_walrus == 0
            && self.hot_comp == 0
            && self.in_callback == 0
            && self.lambda_caps.is_empty()
            && self.genexp_scopes.is_empty()
    }

    /// ADLC B3 (#27): the comma operator as a value: `(e1, ..., en)[-1]`. Python evaluates a
    /// tuple's elements left to right, so every operand runs (an impure or throwing one included,
    /// its value discarded) and the last is the value; the lowering reads the operands in the same
    /// order, so a binding or fact one assigns is what the next sees. Only the last operand's fact
    /// is the value's. An assignment operand follows the walrus rules of `assign_expr`.
    pub(super) fn sequence(&mut self, s: &SequenceExpression<'_>) -> Py {
        let mut codes = Vec::with_capacity(s.expressions.len());
        let mut last = Py::default();
        for e in &s.expressions {
            // An update operand names its variable once in its own span; every other mention in
            // the statement lies in this sequence, whose operands run in source order, so the
            // update may stand where `alone` (a statement naming the variable once) would refuse.
            let mut pushed = false;
            if let Expression::UpdateExpression(u) = strip(e) {
                let name = match &u.argument {
                    SimpleAssignmentTarget::AssignmentTargetIdentifier(id) => {
                        Some(id.name.as_str())
                    }
                    SimpleAssignmentTarget::ComputedMemberExpression(m) => match strip(&m.object) {
                        Expression::Identifier(o) => Some(o.name.as_str()),
                        _ => None,
                    },
                    _ => None,
                };
                if let (Some(name), Some((outer, true))) = (name, self.stmt_spans.last().copied()) {
                    let text = |span: Span| &self.src[span.start as usize..span.end as usize];
                    if word_count(text(outer), name) == word_count(text(s.span), name)
                        && word_count(text(e.span()), name) == 1
                    {
                        self.stmt_spans.push((e.span(), true));
                        pushed = true;
                    }
                }
            }
            last = self.expr(e);
            if pushed {
                self.stmt_spans.pop();
            }
            codes.push(last.code.clone());
        }
        Py {
            code: format!("({})[-1]", codes.join(", ")),
            prec: ATOM,
            pure: false,
            ..last
        }
    }

    pub(super) fn assign_expr(&mut self, a: &AssignmentExpression<'_>) -> Py {
        // J105-LMX2: every operator but `=` reads the name first.
        let check = match &a.left {
            AssignmentTarget::AssignmentTargetIdentifier(id)
                if a.operator != AssignmentOperator::Assign =>
            {
                self.early_check(id.name.as_str(), id.span.start)
            }
            _ => None,
        };
        checked_first(check, self.assign_value(a))
    }

    fn assign_value(&mut self, a: &AssignmentExpression<'_>) -> Py {
        const REFUSAL: &str = "assignment inside an expression";
        self.note_assign_binds(a);
        // J105-SY1 (row 3): an assignment to a private member, used as a value.
        if let AssignmentTarget::PrivateFieldExpression(m) = &a.left {
            return self.private_assign_value(a, m);
        }
        // J105-EX1: a destructuring pattern used as a value: the right side's value.
        if a.operator == AssignmentOperator::Assign
            && matches!(
                &a.left,
                AssignmentTarget::ArrayAssignmentTarget(_)
                    | AssignmentTarget::ObjectAssignmentTarget(_)
            )
        {
            return self.destructure_expr(a);
        }
        let AssignmentTarget::AssignmentTargetIdentifier(id) = &a.left else {
            // J105-OP2: a member target (`f(out[k] = [])`, `a.x = b.y = v`, `(o[k] += 1)`,
            // `(o.k ??= v)`), `!` erased: the value assigned (`_js_set`).
            return match self.member_assign_expr(a) {
                Some(value) => value,
                None => self.refuse(a.span, REFUSAL),
            };
        };
        let name = id.name.as_str();
        // J105-OP2: a module-level `let` assigned in a function (declared `global` there, as the
        // statement form does: `local_target`); a walrus honours the declaration.
        let module_let = !self.is_scoped(name)
            && self.module_lets.contains(name)
            && (!self.def_globals.is_empty() || !self.global_writes.is_empty());
        if !(self.walrus_ok() && (self.is_scoped(name) || module_let)) {
            self.wants_def |= self.in_callback > 0;
            return self.refuse(a.span, REFUSAL);
        }
        // J103-CX: a binding annotated Promise-callable may be assigned one.
        if a.operator == AssignmentOperator::Assign && self.is_async_local(id) {
            self.allow_async_read(&a.right);
        }
        // J105-OP2: every compound operator (`compound`).
        let op = compound_op(a.operator);
        let target = self.local_target(name, id.span);
        let x = target.code.clone();
        // J105-SCX (SCR M4): in the dead zone, `x = v` evaluates `v` and throws; any other
        // operator reads `x` first and throws (a walrus cannot bind `_JS_TDZ[...]`).
        if x == tdz_target(name) {
            if a.operator == AssignmentOperator::Assign {
                let right = self.expr(&a.right);
                return Py::atom(format!("_js_tdz_after({}, {})", right.code, py_str(name)));
            }
            return Py::atom(format!("_js_tdz({})", py_str(name)));
        }
        let combined = match a.operator {
            AssignmentOperator::Assign => self.expr(&a.right),
            AssignmentOperator::LogicalNullish
            | AssignmentOperator::LogicalOr
            | AssignmentOperator::LogicalAnd => {
                // The right side runs only where the target is not kept: it is lowered inline (a
                // conditional expression), so its own walrus binds this function's scope.
                let LogicalRight { value: right, by } = self.logical_right(a, &target, false);
                if let Some(by) = by {
                    let value = self.logical_by(by, &x, &right.code, a);
                    self.check_carried(name, &value);
                    self.note_float(name, &a.right, &value);
                    self.bind(name, value.fact().shallow());
                    return Py::atom(format!("({x} := {})", value.code));
                }
                self.check_carried(name, &right);
                self.note_float(name, &a.right, &right);
                self.bind(name, right.fact().shallow());
                let write = format!("({x} := {})", right.code);
                return Py::atom(self.kept_or(a, &target, &x, &x, &write));
            }
            _ => {
                let right = self.expr(&a.right);
                self.compound(op.expect("compound operator"), target, right, a)
            }
        };
        self.check_carried(name, &combined);
        self.note_float(name, &a.right, &combined);
        // The binding keeps the flags only (its array may be mutated after this point), and so
        // does the value: it is what `x` holds, reachable through `x` from here on.
        self.bind(name, combined.fact().shallow());
        let written = if a.operator == AssignmentOperator::Assign {
            self.tdz_put(id, &a.right, combined.code.clone())
        } else {
            combined.code.clone()
        };
        Py {
            code: format!("({x} := {written})"),
            prec: ATOM,
            pure: false,
            own: false,
            tuple: None,
            elem: None,
            returns: None,
            ..combined
        }
    }

    /// ADLC B3 (#27): `i++` / `i--` (the old value) or `++i` / `--i` (the new value) used as a
    /// value, `i` a local: `((t := i), (i := _js_num(t + 1)))[0]` or `(i := _js_num(i + 1))` when
    /// `i` is proven a number, else `((t := _js_to_numeric(i)), (i := _js_inc(t)))[0]` (ToNumeric
    /// once, as JS; a BigInt raises `_js_inc`'s subset error, as `i++;` does) or `(i := _js_inc(i))`.
    /// Python evaluates the walrus where JS evaluates the update, so the
    /// order of every effect and exception is kept. J105-OP2: anywhere in a statement (a loop's
    /// test included), the name read elsewhere in it too, since every other read is evaluated in
    /// its place, left to right; refused inside a lambda, callback or comprehension, where `:=`
    /// binds another scope or is a SyntaxError. The value is impure, so no expansion reads it
    /// twice.
    pub(super) fn update_expr(&mut self, u: &UpdateExpression<'_>) -> Py {
        let check = match &u.argument {
            SimpleAssignmentTarget::AssignmentTargetIdentifier(id) => {
                self.early_check(id.name.as_str(), id.span.start)
            }
            _ => None,
        };
        checked_first(check, self.update_value(u))
    }

    fn update_value(&mut self, u: &UpdateExpression<'_>) -> Py {
        const REFUSAL: &str = "update expression (++/--) used as a value, other than of a local name named nowhere else in its expression, declaration, return or throw statement, outside any callback, lambda or comprehension";
        // J105-SY1 (row 3): `this.#n++` used as a value.
        if let Some(value) = self.private_update(u, false) {
            return value;
        }
        // ADLC B3 (#27): `--o[k]` / `o[k]++` as a value: one call where JS evaluates the update.
        // J105-OP2: any receiver and key, each evaluated once by the call (`!` erased), wherever
        // the call stands: Python evaluates it where JS evaluates the update.
        if let Some(code) = self.update_element(u) {
            return Py {
                code,
                prec: ATOM,
                is_num: true,
                pure: false,
                ..Py::default()
            };
        }
        if matches!(simple_place(&u.argument), Place::Computed(_)) {
            return self.refuse(u.span, REFUSAL);
        }
        if let Some(code) = self.update_property(u) {
            return Py {
                code,
                prec: ATOM,
                is_num: true,
                pure: false,
                ..Py::default()
            };
        }
        let SimpleAssignmentTarget::AssignmentTargetIdentifier(id) = &u.argument else {
            return self.refuse(u.span, REFUSAL);
        };
        let name = id.name.as_str();
        // J105-OP2: anywhere a walrus binds the scope JS assigns (`walrus_ok`), the name read
        // elsewhere in the statement too (`i = i++ + ++i`, `a[i++] = i`): Python evaluates the
        // walrus where JS evaluates the update, and every other read in its place, left to right.
        if !self.walrus_ok() {
            self.wants_def |= self.in_callback > 0;
            return self.refuse(u.span, REFUSAL);
        }
        let target = self.local_target(name, id.span);
        let plus = u.operator == UpdateOperator::Increment;
        let i = target.code.clone();
        if i == tdz_target(name) {
            return Py::atom(format!("_js_tdz({})", py_str(name)));
        }
        if !target.is_num {
            self.check_carried(name, &target);
            // `_js_inc` / `_js_dec` returns a number or raises, as in `update_stmt`.
            self.bind(name, Fact::num());
            let helper = if plus { "_js_inc" } else { "_js_dec" };
            let code = if u.prefix {
                format!("({i} := {helper}({i}))")
            } else {
                self.hot_tmp += 1;
                let t = format!("_js_u{}", self.hot_tmp);
                format!("(({t} := _js_to_numeric({i})), ({i} := {helper}({t})))[0]")
            };
            return Py {
                code,
                prec: ATOM,
                is_num: true,
                pure: false,
                ..Py::default()
            };
        }
        // As `update_stmt`.
        if u.prefix {
            let (sum, fact) = operators::updated(&i, &target, plus);
            self.bind(name, fact.clone());
            Py {
                code: format!("({i} := {sum})"),
                prec: ATOM,
                pure: false,
                ..Py::default()
            }
            .with_fact(Some(&fact))
        } else {
            self.hot_tmp += 1;
            let t = format!("_js_u{}", self.hot_tmp);
            let (sum, fact) = operators::updated(&t, &target, plus);
            self.bind(name, fact);
            Py {
                code: format!("(({t} := {i}), ({i} := {sum}))[0]"),
                prec: ATOM,
                pure: false,
                ..target
            }
        }
    }

    /// ADLC B3 (#27): `chain.k++` / `--chain.k` / ..., any receiver (J105-OP2; `!` erased), which
    /// the call evaluates once: `_js_prop_update(chain,
    /// "k", ±1, prefix)` reads the property once, ToNumeric once, writes the number back with
    /// `_js_put` (frozen guard, key order and class-instance rules included) and answers the new
    /// value (prefix) or the old one as a number. `None` for any other target.
    fn update_property(&mut self, u: &UpdateExpression<'_>) -> Option<String> {
        // J105-OP2: any receiver (the call evaluates it once), `!` erased.
        let Place::Static(m) = simple_place(&u.argument) else {
            return None;
        };
        if m.optional {
            return None;
        }
        let object = self.expr(&m.object);
        let delta = if u.operator == UpdateOperator::Increment {
            "1"
        } else {
            "-1"
        };
        let prefix = if u.prefix { "True" } else { "False" };
        let helper = self.write_helper("_js_prop_update", u.span.start);
        Some(format!(
            "{helper}({}, {}, {delta}, {prefix})",
            object.code,
            py_str(m.property.name.as_str())
        ))
    }

    /// ADLC B3 (#27): `o[k]++` / `++o[k]` / `o[k]--` / `--o[k]`, any receiver and key (J105-OP2;
    /// `!` erased), each evaluated once by the call: `_js_update_at(o, k, ±1, prefix)` reads the
    /// element, ToNumeric
    /// once (a BigInt is outside the subset, as for `x++`), puts the number plus or minus one back
    /// (`_js_put`: an array element in range or an append, never a hole) and answers the new
    /// value (prefix) or the old one (postfix). `None` for any other target.
    fn update_element(&mut self, u: &UpdateExpression<'_>) -> Option<String> {
        // J105-OP2: any receiver and key (the call evaluates each once), `!` erased; not `this[k]`
        // nor a Float64Array's element.
        let Place::Computed(m) = simple_place(&u.argument) else {
            return None;
        };
        // J105-EX1: `this[k]` too (`_js_update_at(self, k, ...)`, as `this[k] = v` is `_js_put`).
        if m.optional {
            return None;
        }
        self.note_keyed_write(m, u.span, false);
        let delta = if u.operator == UpdateOperator::Increment {
            "1"
        } else {
            "-1"
        };
        let prefix = if u.prefix { "True" } else { "False" };
        // J105-EX1: a Float64Array element: read (`undefined` past the end is NaN), ToNumeric,
        // store the converted number at a valid index (`_js_ta_update`).
        if let Some(name) = self.typed_array(&m.object) {
            let py = self.local_py(&name);
            let key = self.expr(&m.expression);
            return Some(format!(
                "_js_ta_update({py}, {}, {delta}, {prefix})",
                key.code
            ));
        }
        let object = self.expr(&m.object);
        let key = self.expr(&m.expression);
        let helper = self.write_helper("_js_update_at", u.span.start);
        Some(format!(
            "{helper}({}, {}, {delta}, {prefix})",
            object.code, key.code
        ))
    }

    /// J105-MS1: `var x = v` is an assignment to the function's (or the module's) `var`, bound to
    /// `undefined` before (`block`, `module_vars`); `var x;` emits nothing. It proves nothing of
    /// the binding (a read before the assignment is `undefined`).
    fn var_assign(&mut self, v: &VariableDeclaration<'_>, indent: usize, out: &mut Vec<String>) {
        self.note_decl_binds(v);
        let p = pad(indent);
        for d in &v.declarations {
            let BindingPattern::BindingIdentifier(id) = &d.id else {
                self.note_var_writes(&d.id);
                let source = PatternSource::Init(d.init.as_ref());
                self.held_pattern(&d.id, source, Hold::Var, indent, out);
                continue;
            };
            let Some(init) = &d.init else { continue };
            let mark = self.pre.len();
            let value = self.expr(init);
            out.extend(self.take_pre(mark, indent));
            let target = self.local_target(id.name.as_str(), id.span);
            if self.is_scoped(id.name.as_str()) {
                self.bind(id.name.as_str(), Fact::default());
            }
            out.push(format!("{p}{} = {}", target.code, value.code));
        }
    }

    /// J105-GY5: the bindings a `var` pattern writes, as `local_target` notes one (`global` at module level).
    pub(super) fn note_var_writes(&mut self, pattern: &BindingPattern<'_>) {
        let mut ids = Vec::new();
        pattern_idents(pattern, &mut ids);
        for id in ids {
            self.local_target(id.name.as_str(), id.span);
        }
    }

    /// `const` / `let` declarations (a statement, or the init of a C-style `for`, J87-3).
    pub(super) fn var_decl(
        &mut self,
        v: &VariableDeclaration<'_>,
        indent: usize,
        out: &mut Vec<String>,
    ) {
        let p = pad(indent);
        if v.kind != VariableDeclarationKind::Var {
            self.note_decl_binds(v);
        }
        if v.kind == VariableDeclarationKind::Var {
            self.var_assign(v, indent, out);
            return;
        } else if !matches!(
            v.kind,
            VariableDeclarationKind::Let | VariableDeclarationKind::Const
        ) {
            self.refuse(v.span, "using declaration");
        }
        // J105-MA2: a block declaration with its own Python local is lowered with it in force
        // (`block`); were it not, two bindings would share one local, so the program is refused.
        for d in &v.declarations {
            let mut ids = Vec::new();
            binding_ids(&d.id, &mut ids);
            for (at, name) in ids {
                if let Some(py) = self.renamed_at.get(&at)
                    && self.local_base(&name) != *py
                {
                    self.refuse(
                        Span::new(at, at),
                        format!("block declaration of `{name}` lowered outside its block"),
                    );
                }
                // J105-SCX (SCR M2): each run of the declaration makes the iteration's own cell.
                let py = self.local_base(&name);
                if self.cell_py.contains(&py) {
                    out.push(format!("{}{py} = [_JS_UNDEFINED]", pad(indent)));
                }
            }
        }
        for d in &v.declarations {
            if let (BindingPattern::BindingIdentifier(id), Some(init)) = (&d.id, &d.init)
                && matches!(strip(init), Expression::ClassExpression(_))
            {
                self.class_name_ctx = Some(id.name.to_string());
            }
            if !matches!(d.id, BindingPattern::BindingIdentifier(_)) {
                self.pattern_ids.clear();
                binding_ids(&d.id, &mut self.pattern_ids);
            }
            let id = match &d.id {
                BindingPattern::BindingIdentifier(id) => id,
                BindingPattern::ArrayPattern(a) => {
                    self.array_pattern_decl(
                        a,
                        PatternSource::Init(d.init.as_ref()),
                        d.span,
                        indent,
                        out,
                    );
                    continue;
                }
                BindingPattern::ObjectPattern(o) => {
                    self.object_pattern_decl(
                        o,
                        PatternSource::Init(d.init.as_ref()),
                        d.span,
                        indent,
                        out,
                    );
                    continue;
                }
                _ => {
                    self.refuse(d.span, "destructuring declaration");
                    continue;
                }
            };
            let name = self.local_py(id.name.as_str());
            // J105-LM7b: what this declaration alone proves is kept under it (`binding_at`).
            let binding = self.binding_at(id.name.as_str(), id.span.start);
            self.declare_annotation(id, d.type_annotation.as_deref());
            // J103-U5: an unannotated binding is declared what its initializer declares.
            if d.type_annotation.is_none()
                && let Some(init) = &d.init
            {
                let mut decl = self.decl_of(init);
                decl.bytes |= self.makes_bytes(init);
                self.declare_decl(id, decl);
                // J105-PT94: `const n = root.find('b')`, of a host row's class.
                if let HostOf::Row(row) = self.host_of(init) {
                    self.declare_host(id, row);
                }
            }
            // J105-PT3: `const ask = options.fetch ?? fetchIndex`: every call of `ask` is awaited.
            if d.type_annotation.is_none()
                && let Some(init) = &d.init
                && self.makes_async_value(init)
            {
                self.hold_async_value(id);
            }
            // J103-CX: a binding annotated Promise-callable may be bound to one.
            if self.async_locals.contains(&self.decl_key(id))
                && let Some(init) = &d.init
            {
                self.allow_async_read(init);
            }
            if v.kind == VariableDeclarationKind::Const
                && let Some(key) = self.var_key(id.name.as_str())
            {
                // J105-FM4: `const A = Array`: `A` carries the builtin's facts.
                if let Some(Expression::Identifier(init)) = d.init.as_ref().map(strip)
                    && init.name != id.name
                    && let Some(builtin) = self.builtin_named(init.name.as_str(), init.span.start)
                    && let Some(binding) = &binding
                {
                    self.builtin_aliases.insert(binding.clone(), builtin);
                }
                self.consts.insert(key);
            }
            // J89-3: `const t = new Float64Array(n)`: a list of floats (SUBSET.md, *Typed arrays*).
            if let Some(Expression::NewExpression(n)) = d.init.as_ref().map(strip)
                && matches!(strip(&n.callee), Expression::Identifier(c) if c.name == "Float64Array")
                && self.names_global("Float64Array")
            {
                if v.kind != VariableDeclarationKind::Const {
                    self.refuse(d.span, "a Float64Array bound by anything but a const");
                    continue;
                }
                if matches!(n.arguments.as_slice(), [Argument::SpreadElement(_)]) {
                    self.refuse(n.span, "new Float64Array of a spread");
                    continue;
                }
                // J105-LM2c: the count refusals and the helper are the rows'; a host's row is `new_expr`'s.
                if self.refused_new("Float64Array", n).is_some() {
                    continue;
                }
                if let Some(row) = rows::fused_row(
                    "Float64Array",
                    "global.Float64Array.new.length",
                    dictionary::Position::New,
                    &n.arguments,
                ) && let Some(length) = n.arguments.first().and_then(|a| a.as_expression())
                {
                    let length = self.expr(length);
                    self.rows.selected.push((n.span, row.id.clone()));
                    if let Some(binding) = binding {
                        self.typed_arrays.insert(binding);
                    }
                    self.bind_decl(id.name.as_str(), Fact::default());
                    out.push(format!("{p}{name} = {}({})", row.helper(), length.code));
                    continue;
                }
            }
            // J89-3: a `const` of an array literal or of `.slice(...)`'s answer holds an array (or,
            // from `.slice`, a string) that no parameter can alias.
            let fresh = match d.init.as_ref().map(strip) {
                Some(Expression::ArrayExpression(_)) => true,
                Some(Expression::CallExpression(c)) => {
                    matches!(strip(&c.callee), Expression::StaticMemberExpression(m) if m.property.name == "slice")
                }
                _ => false,
            };
            if fresh
                && v.kind == VariableDeclarationKind::Const
                && let Some(binding) = &binding
            {
                self.fresh_arrays.insert(binding.clone());
                self.note_own_array(id, binding);
            }
            // J103-UM2: a kept function's `const p = <promise>`: the promise held (an eager
            // task), observed later in its block.
            if v.kind == VariableDeclarationKind::Const
                && self.in_kept()
                && let Some(init) = &d.init
                && self.is_promise_expr(init)
            {
                self.note_concurrent();
                self.promise_slots.insert(strip(init).span());
                let value = self.expr(init);
                self.bind_decl(id.name.as_str(), Fact::default());
                out.push(format!("{p}{name} = {}", value.code));
                // J103-UX (F3): held in its block's live list until it is observed.
                if let Some(list) = self.live_lists.last().cloned() {
                    out.push(format!("{p}{list}.append({name})"));
                    self.live_of.extend(binding.clone().map(|b| (b, list)));
                }
                if let Some(binding) = binding {
                    self.promise_locals.insert(binding.clone());
                    self.unconsumed.push((binding, indent, d.span));
                }
                continue;
            }
            // J86: `const f = (...) => ...` inside a function is a nested `def` (a closure).
            if let (Some(Expression::ArrowFunctionExpression(a)), VariableDeclarationKind::Const) =
                (&d.init, v.kind)
            {
                // J103-UM2: in a kept function, an async arrow is an `async def` its calls start.
                if a.r#async && self.in_kept() {
                    self.note_concurrent();
                    self.kept_locals.extend(binding.clone());
                } else if a.r#async && self.registers {
                    // J103-UM3: held for a host callback: an `async def` whose reads are policed.
                    self.kept_locals.extend(binding.clone());
                    self.host_arrows.extend(binding.clone());
                    self.host_async = true;
                    self.note_host_concurrent(None);
                } else if a.r#async && !self.ctx.promise_model {
                    self.hold_erased_arrow(id);
                }
                // J91-3 (#341): the nested function's scope is `a.span.start` (`nested_def`).
                if let Some(key) = self.var_key(id.name.as_str()) {
                    self.observed.closures.insert(a.span.start, key);
                }
                self.bind(id.name.as_str(), Fact::default());
                self.nested_def(&name, a, indent, out);
                continue;
            }
            let (value, fact) = match &d.init {
                Some(init) => {
                    let since = self.fact_seq;
                    let mut value = self.expr(init);
                    if v.kind == VariableDeclarationKind::Const {
                        value = self.exec_groups(id.name.as_str(), init, value, since); // J105-PT98
                    }
                    self.note_float(id.name.as_str(), init, &value);
                    let fact = value.fact();
                    (value.code, fact)
                }
                None => ("_JS_UNDEFINED".to_string(), Fact::default()),
            };
            let fact = self.guarded_field(id, fact); // J105-PT103
            // J87: a `const` none of whose reads can let its value escape keeps the
            // contents of a fresh array it was bound to (`peek`).
            let held = v.kind == VariableDeclarationKind::Const
                && self
                    .var_key(id.name.as_str())
                    .is_some_and(|key| !self.assume.escaped_locals.contains(&key));
            // J91-3 (#341): a `const` bound to an `own` list, Map or Set, every read of which is a
            // sealed use (`Seal`), keeps what the value holds (`elem`): every change to it is a
            // `push` / `set` / `add` the compiler meets into the binding (`fill`).
            let sealed = v.kind == VariableDeclarationKind::Const
                && fact.own
                && !fact.top
                && self
                    .var_key(id.name.as_str())
                    .is_some_and(|key| !self.assume.unsealed.contains(&key));
            let own_text = (v.kind != VariableDeclarationKind::Var)
                .then(|| self.text_array(id, &fact, v.kind == VariableDeclarationKind::Const))
                .flatten(); // J105-PT103
            // J103-U3: what an alias `const y = x` of a proven `dict` keeps (below).
            let alias = fact.shallow();
            if held && let Some(key) = self.var_key(id.name.as_str()) {
                self.observed.declared.insert(key.clone());
                self.observed.observe(key, fact);
            } else if sealed && let Some(key) = self.var_key(id.name.as_str()) {
                self.observed.declared.insert(key.clone());
                self.observed.observe(key, sealed_fact(&fact));
            } else if let Some(fact) = own_text
                && let Some(key) = self.var_key(id.name.as_str())
            {
                self.observed.declared.insert(key.clone());
                self.observed.observe(key, fact);
            } else {
                // Shallow, whatever another declaration of the name keeps (`text_arrays.rs`).
                self.bind_decl(id.name.as_str(), fact.shallow());
            }
            out.push(format!("{p}{name} = {value}"));
            self.hoist_line(id, indent, out);
            // J103-U3: `const y = x`, `x` read as a proven `dict` here (in the copy `split_dict`
            // lowers under `x: dict`), `y` a `const` nothing assigns: `y` is that `dict` for the
            // rest of the block. (Its binding's own fact is met with the other copy's.)
            if v.kind == VariableDeclarationKind::Const
                && alias.dict_
                && !alias.top
                && matches!(d.init.as_ref().map(strip), Some(Expression::Identifier(_)))
                && let Some(key) = self.var_key(id.name.as_str())
                && self.narrowable_key(&key)
            {
                self.narrow.push((key, alias));
                if let Some(Expression::Identifier(src)) = d.init.as_ref().map(strip)
                    && self
                        .dict_split_names
                        .contains(&self.local_py(src.name.as_str()))
                {
                    self.dict_split_names.push(name.clone());
                }
            }
        }
    }

    pub(super) fn assignment(
        &mut self,
        a: &AssignmentExpression<'_>,
        indent: usize,
        out: &mut Vec<String>,
    ) {
        // J105-SY1 (row 3): a write to a private member.
        if let AssignmentTarget::PrivateFieldExpression(m) = &a.left {
            self.private_assign_stmt(a, m, indent, out);
            return;
        }
        // J105-SY1 (row 2): `C.x = v` / `C.x += v` as a statement, `C` a class of this module
        // and `x` one of its static fields: the class attribute, as `static_member` reads it.
        if let AssignmentTarget::StaticMemberExpression(m) = &a.left
            && !is_logical(a.operator)
            && let Some((class, known)) = self.static_receiver(&m.object, &m.property.name)
            && known
            && !matches!(m.property.name.as_str(), "name" | "length")
        {
            let key = m.property.name.as_str();
            let value = match compound_op(a.operator) {
                None => self.expr(&a.right),
                op => self.assigned_value(op, Py::atom(static_slot_read(&class, key)), a),
            };
            out.push(format!(
                "{}{}",
                pad(indent),
                static_slot_write(&class, key, &value.code)
            ));
            return;
        }
        let p = pad(indent);
        // J105-PM1 (object model 6.2, 6.7): `F.prototype.m = function ...` and an expando `f.x =
        // ...` are ordinary writes (`_js_put` reaches the function's property table).
        self.note_assign_binds(a);
        if a.operator == AssignmentOperator::Assign
            && let AssignmentTarget::AssignmentTargetIdentifier(id) = &a.left
            && matches!(strip(&a.right), Expression::ClassExpression(_))
        {
            self.class_name_ctx = Some(id.name.to_string());
        }
        // J86: `a = b = v` (identifiers only): one value, every target bound to it.
        // J105-OP2: a chain with a member target is the outer assignment of the inner one's value
        // (`assign_expr`, `_js_set`), so the targets are evaluated left to right and written right
        // to left, as JS does.
        if a.operator == AssignmentOperator::Assign
            && let Expression::AssignmentExpression(_) = &a.right
            && let Some((targets, current)) = name_chain(a)
        {
            let value = self.expr(&current.right);
            let mut names = Vec::new();
            let mut code = value.code.clone();
            for id in &targets {
                names.push(self.local_target(id.name.as_str(), id.span).code);
                self.check_carried(id.name.as_str(), &value);
                self.note_float(id.name.as_str(), &current.right, &value);
                self.bind(id.name.as_str(), value.fact());
            }
            // J105-MOX (MOR M1): JS writes right to left (the innermost target first); each
            // write checks its binding.
            for id in targets.iter().rev() {
                code = self.tdz_put(id, &current.right, code);
            }
            // J105-SCX (SCR M4): JS puts the value right to left; Python's `a = b = v` assigns
            // left to right, which a target in its dead zone (it throws) would show.
            if names.iter().any(|n| n.starts_with("_JS_TDZ[")) {
                let last = names.pop().expect("a chain has targets");
                out.push(format!("{p}{last} = {code}"));
                for name in names.iter().rev() {
                    out.push(format!("{p}{name} = {last}"));
                }
                return;
            }
            out.push(format!("{p}{} = {code}", names.join(" = ")));
            return;
        }
        // J103-CX: a binding or member annotated Promise-callable may be assigned one.
        let declared = match &a.left {
            AssignmentTarget::AssignmentTargetIdentifier(id) => self.is_async_local(id),
            AssignmentTarget::StaticMemberExpression(m) => {
                self.ctx.async_members.contains(m.property.name.as_str())
            }
            _ => false,
        };
        if declared && a.operator == AssignmentOperator::Assign {
            self.allow_async_read(&a.right);
            // J103-UM3: a kept body's Promise-callable binding stored in a member.
            if self.in_kept() && matches!(&a.left, AssignmentTarget::StaticMemberExpression(_)) {
                self.mark_names(&a.right, false);
            }
        }
        // J105-OP2: every compound operator (`compound`); the logical forms short-circuit.
        if is_logical(a.operator) {
            self.logical_assign_stmt(a, indent, out);
            return;
        }
        let op = compound_op(a.operator);
        match place(&a.left) {
            Place::Name(id) => {
                let target = self.local_target(id.name.as_str(), id.span);
                // A compound operator reads the name first.
                if op.is_some()
                    && let Some(check) = self.early_check(id.name.as_str(), id.span.start)
                {
                    out.push(format!("{p}{check}"));
                }
                if op == Some(BinaryOperator::Addition) {
                    let one = self.is_code_point(&a.right);
                    let right = self.expr(&a.right);
                    let value =
                        self.compound(BinaryOperator::Addition, target.clone(), right.clone(), a);
                    let value = self.usual_sum(&target, &right, value);
                    self.check_carried(id.name.as_str(), &value);
                    self.note_float(id.name.as_str(), &a.right, &value);
                    self.bind(id.name.as_str(), value.fact());
                    out.extend(str_append(&p, &target, &right, &value, one));
                    return;
                }
                let value = self.assigned_value(op, target.clone(), a);
                self.check_carried(id.name.as_str(), &value);
                self.note_float(id.name.as_str(), &a.right, &value);
                self.bind(id.name.as_str(), value.fact());
                // J105-MOX (MOR M1): a plain `=` reads nothing first (a compound one reads the
                // binding, which raises in its dead zone).
                let code = if op.is_none() {
                    self.tdz_put(id, &a.right, value.code.clone())
                } else {
                    value.code.clone()
                };
                out.push(format!("{p}{} = {code}", target.code));
            }
            Place::Static(m) if self.class_this(&m.object) && self.static_this.is_none() => {
                let target = self.this_member(m.property.name.as_str(), m.span);
                // J105-FX4: a field a Python caller reads as it stands.
                let value = self.put_value(op, target.clone(), a);
                // J105-CM1: a write to the class's getter-only accessor is Node's strict
                // TypeError (`_js_put`), not Python's AttributeError.
                if self
                    .class_ctx
                    .as_ref()
                    .is_some_and(|class| class.getters.contains(m.property.name.as_str()))
                {
                    out.push(format!(
                        "{p}_js_put(self, {}, {})",
                        py_str(m.property.name.as_str()),
                        value.code
                    ));
                    return;
                }
                // J103-UX (review F2): in a `[[python_args]]` class's own constructor, a Python
                // subclass's `name` (set before `super().__init__`, a class attribute, a property)
                // is its own, as on the v0.40 `Exception` base.
                if op.is_none()
                    && self.python_args_ctor
                    && self.ctor.is_some_and(|(depth, _)| depth == self.rets.len())
                    && let Some(attr) = target.code.strip_prefix("self.")
                    && attr
                        .chars()
                        .all(|ch| ch.is_ascii_alphanumeric() || ch == '_')
                {
                    out.push(format!(
                        "{p}_js_init_own(self, {}, {})",
                        py_str(attr),
                        value.code
                    ));
                    return;
                }
                out.push(format!("{p}{} = {}", target.code, value.code));
            }
            // ADLC DR (#48, DR-T11): `re.lastIndex = v` of a value that plainly is no number. JS runs
            // ToLength on it (and its `valueOf`) at every exec; the subset stores numbers only
            // (`_js_regexp_put` refuses any other at run time), so the write is refused where it
            // is written.
            Place::Static(m)
                if m.property.name == "lastIndex"
                    && op.is_none()
                    && matches!(
                        strip(&a.right),
                        Expression::StringLiteral(_)
                            | Expression::TemplateLiteral(_)
                            | Expression::BooleanLiteral(_)
                            | Expression::NullLiteral(_)
                            | Expression::BigIntLiteral(_)
                            | Expression::ArrayExpression(_)
                            | Expression::ObjectExpression(_)
                    )
                    || (m.property.name == "lastIndex"
                        && op.is_none()
                        && self.is_nullish_literal(&a.right)) =>
            {
                self.refuse(a.span, "assignment of a non-number to lastIndex");
            }
            Place::Static(m) => {
                if let Some(op) = op {
                    // J88-2: `o.k op= v`: read, combine, put back. J105-OP2: any receiver (held in
                    // a temporary unless it is a name: a getter in a chain counts its reads), every
                    // compound operator.
                    if !self.compound_member_stmt(a, op, indent, out) {
                        self.refuse(
                            a.span,
                            "compound assignment to a property of anything but a local",
                        );
                    }
                    return;
                }
                let object = self.expr(&m.object);
                // J105-FX4: a property a Python caller reads as it stands.
                let value = self.store_expr(&a.right);
                let helper = self.write_helper("_js_put", a.span.start);
                out.push(format!(
                    "{p}{helper}({}, {}, {})",
                    object.code,
                    py_str(m.property.name.as_str()),
                    value.code
                ));
            }
            Place::Computed(m) if self.typed_array(&m.object).is_some() => {
                // J89-3: a Float64Array element stores ToNumber of the value, as a float, and only
                // at a valid index (`_js_ta_put`); in the proven copy of a counted loop, at the loop
                // variable, the store itself.
                let name = self.typed_array(&m.object).unwrap();
                let py = self.local_py(&name);
                if let Some(op) = op {
                    // J105-EX1: read, combine, store (converted) at the key held once.
                    self.typed_compound_stmt(a, &m.expression, &py, op, indent, out);
                    return;
                }
                if self.is_fast_index(&m.expression)
                    && self.fast.as_ref().is_some_and(|f| f.typed.contains(&name))
                {
                    let var = self.local_py(&self.fast.as_ref().unwrap().var);
                    let value = self.expr(&a.right);
                    if value.is_f64 && !value.top {
                        out.push(format!("{p}{py}[{var}] = {}", value.code));
                    } else if value.is_num && value.is_double && !value.top {
                        out.push(format!("{p}{py}[{var}] = float({})", value.code));
                    } else {
                        self.tmp += 1;
                        let t = format!("_js_t{}", self.tmp);
                        out.push(format!("{p}{t} = {}", value.code));
                        out.push(format!(
                            "{p}{py}[{var}] = {t} if type({t}) is float else _js_to_f64({t})"
                        ));
                    }
                    return;
                }
                let key = self.expr(&m.expression);
                let value = self.expr(&a.right);
                out.push(format!("{p}_js_ta_put({py}, {}, {})", key.code, value.code));
            }
            Place::Computed(m) => {
                if let Some(op) = op {
                    // J88-2: `o[k] op= v`. J105-OP2: any receiver and key (each held in a
                    // temporary unless it is a name or a literal), every compound operator.
                    if !self.compound_member_stmt(a, op, indent, out) {
                        self.refuse(
                            a.span,
                            "compound assignment to a property of anything but a local",
                        );
                    }
                    return;
                }
                // J89-3: in the proven copy of a counted loop, a fresh array its guard checked long
                // enough, at the loop variable: the store itself. J105-MOX: not in sloppy code,
                // whose write to a frozen array is ignored (`_js_put_sloppy`).
                if !self.sloppy_at(a.span.start)
                    && self.is_fast_index(&m.expression)
                    && let Expression::Identifier(id) = strip(&m.object)
                    && self
                        .fast
                        .as_ref()
                        .is_some_and(|f| f.filled.contains(id.name.as_str()))
                {
                    let py = self.local_py(id.name.as_str());
                    let var = self.local_py(&self.fast.as_ref().unwrap().var);
                    // J105-FX4: an element a Python caller reads as it stands.
                    let mut value = self.store_expr(&a.right);
                    // J105-LMX2: after the value is evaluated, which may throw or do something (a host's function;
                    // J105-LMX3: that is not told apart where the array cannot be frozen).
                    if !self.settled(&a.right) || !self.own_array(id) && self.calls_host(&a.right) {
                        self.tmp += 1;
                        let temp = format!("_js_t{}", self.tmp);
                        out.push(format!("{p}{temp} = {}", value.code));
                        value = Py::atom(temp);
                    }
                    // ADLC B3 (#27): a frozen array raises Node's TypeError before the store.
                    out.push(format!("{p}_JS_FROZEN and _js_frozen_write({py}, {var})"));
                    out.push(format!("{p}{py}[{var}] = {}", value.code));
                    return;
                }
                let since = self.fact_seq;
                let object = self.expr(&m.object);
                let key = self.expr(&m.expression);
                // J105-FX4: an element or a property a Python caller reads as it stands.
                let value = self.store_expr(&a.right);
                let helper = self.write_helper("_js_put", a.span.start);
                let code = format!("{helper}({}, {}, {})", object.code, key.code, value.code);
                match self.hot_stmt(&code, &p, since, Default::default()) {
                    Some(lines) => out.extend(lines),
                    None => out.push(format!("{p}{code}")),
                }
            }
            Place::Other => match &a.left {
                AssignmentTarget::ArrayAssignmentTarget(t) if calls_a_choice(&a.right) => {
                    self.refuse(t.span, CHOICE_ITERATED_REFUSAL);
                }
                // J105-EX1: names and holes keep `array_assignment`'s one unpacking; any other
                // pattern (defaults, members, nesting) and every object pattern step by step.
                // J105-SY2 (merge of EX): so do `this.#a` targets (SYX m3's temporaries there).
                AssignmentTarget::ArrayAssignmentTarget(t)
                    if op.is_none()
                        && t.rest.is_none()
                        && t.elements.iter().all(|e| {
                            matches!(
                                e,
                                None | Some(
                                    AssignmentTargetMaybeDefault::AssignmentTargetIdentifier(_)
                                        | AssignmentTargetMaybeDefault::PrivateFieldExpression(_)
                                )
                            )
                        }) =>
                {
                    self.array_assignment(t, &a.right, indent, out);
                }
                AssignmentTarget::ArrayAssignmentTarget(_)
                | AssignmentTarget::ObjectAssignmentTarget(_)
                    if op.is_none() =>
                {
                    self.destructure_stmt(a, indent, out);
                }
                other => {
                    self.refuse(other.span(), "assignment target");
                }
            },
        }
    }

    /// An assignment target that is a name: it must be a local (a module-level binding is a
    /// `const` or an import, both read-only in JS); one that belongs to an enclosing function is
    /// noted for `nonlocal`.
    pub(super) fn local_target(&mut self, name: &str, span: Span) -> Py {
        // J105-FM2 (FM1 spec 8.3): strict code throws `TypeError: Assignment to constant
        // variable.` there; refused, as any other const binding's assignment is.
        if self.self_name(name).is_some() {
            return self.refuse(span, format!("assignment to the const binding `{name}`"));
        }
        // J105-SCX (SCR m4): a catch binding is written as it is read, through the local that
        // holds what was caught; from a function made in the catch block it is refused (that
        // local is not the function's to rebind).
        if let Some(index) = self.catch_param(name) {
            if self.def_frames.iter().any(|f| index < f.catches) {
                return self.refuse(span, "assignment to a catch binding from a nested function");
            }
            let py = self.catch_params[index].1.clone();
            self.observed.catch_writes.insert(py.clone());
            return Py::atom(py);
        }
        let Some(index) = self.scope_of(name, span.start) else {
            // J89-2: a module-level `let`, assigned from a module function: declared `global`
            // there. J105-MS1: from a nested function (a closure) too, in that `def`.
            if self.module_lets.contains(name) {
                self.observed.closure_writes.extend(self.write_key(name));
                if let Some(globals) = self.def_globals.last_mut() {
                    globals.insert(name.to_string());
                    self.let_writes.insert(name.to_string());
                    return Py::atom(self.globals[name].clone());
                }
                if let Some(writes) = self.global_writes.last_mut() {
                    writes.insert(name.to_string());
                    return Py::atom(self.globals[name].clone());
                }
            }
            return self.refuse(span, "assignment to a module-level name");
        };
        // J105-SC1: a write outside every block that declares a shadowing `const` of the name
        // reaches the binding it shadows (a parameter, an enclosing function's), not a `const`.
        if let Some(sites) = self.scope_const.get(index).and_then(|c| c.get(name))
            && match DeclSite::resolve(sites, span.start) {
                Some(site) => site.konst,
                None => !sites.iter().any(|site| {
                    self.renamed_at
                        .get(&site.at)
                        .is_some_and(|py| self.shadow_py.contains_key(py))
                }),
            }
        {
            return self.refuse(span, format!("assignment to the const binding `{name}`"));
        }
        // J105-SCX (SCR M4): a write in the shadowing declaration's dead zone is Node's
        // ReferenceError once JS puts the value (after evaluating it), or reads the binding (a
        // compound assignment, an update, before): `_JS_TDZ[name]` raises it on either.
        if self.shadow_tdz(name, index, span)
            || self.dead_local(name, index, span.start)
            || self.dead_param(name, index, span.start)
        {
            return Py::atom(tdz_target(name));
        }
        // J105-SCX (SCR M3): JS throws if its clause has not run, after evaluating the value.
        if self.other_clause(name, span) {
            return self.refuse(
                span,
                format!("assignment to `{name}` in another clause of the switch that declares it"),
            );
        }
        self.check_block_capture(name, index, span, false);
        if let Some((start, nonlocals)) = self.defs.last_mut()
            && index < *start
        {
            nonlocals.insert(name.to_string());
            self.observed.closure_writes.extend(self.write_key(name));
        }
        for frame in &mut self.def_frames {
            if index < frame.scope {
                frame.assigns.insert(name.to_string());
            }
        }
        // J105-MA2 (CPR F1): the loop declaration the write reaches, if it reaches one.
        for frame in &mut self.loops {
            if let Some(decl) = frame
                .decls
                .get(name)
                .and_then(|d| LoopDecl::resolve(d, span.start))
            {
                frame.assigned.insert((name.to_string(), decl.end));
                frame
                    .assigned_at
                    .push((name.to_string(), decl.end, span.start));
            }
        }
        // J87: an assignment rebinds the name, so its UTF-16 view may not be hoisted; a compound
        // assignment reads the target first, so it carries the binding's facts.
        if let Some(key) = self.var_key(name) {
            self.observed
                .assign_spans
                .entry(key.clone())
                .or_default()
                .insert(span.start);
            self.observed.assigned.insert(key);
        }
        let target = Py::atom(self.local_py(name));
        self.with_binding_facts(name, target)
    }

    /// J105-FX4: the value a field or property write stores (`assigned_value`), int-when-exact as
    /// an exit value (`exit_expr`): the right side as it stands, or what a compound operator
    /// combines (`this.v += x`, an unproven `_js_add` that may answer `2.0`).
    fn put_value(
        &mut self,
        op: Option<BinaryOperator>,
        target: Py,
        a: &AssignmentExpression<'_>,
    ) -> Py {
        match op {
            None => self.exit_expr(&a.right),
            Some(op) => {
                let value = self.expr(&a.right);
                let value = self.compound(op, target, value, a);
                self.f64_out(&a.right, value)
            }
        }
    }

    /// The value of `target = right` or `target op= right`.
    pub(super) fn assigned_value(
        &mut self,
        op: Option<BinaryOperator>,
        target: Py,
        a: &AssignmentExpression<'_>,
    ) -> Py {
        let value = self.expr(&a.right);
        match op {
            None => value,
            Some(op) => self.compound(op, target, value, a),
        }
    }
}

/// J86: `a = b = ... = v` whose every target is a name: the names, and the innermost assignment
/// (whose right side is the value; a compound one ends the chain: it is the value, `assign_expr`).
/// `None` when a target is not a name (J105-OP2: the chain is then the outer assignment of the
/// inner one's value).
fn name_chain<'b, 'a>(
    a: &'b AssignmentExpression<'a>,
) -> Option<(
    Vec<&'b IdentifierReference<'a>>,
    &'b AssignmentExpression<'a>,
)> {
    let mut targets = Vec::new();
    let mut current = a;
    loop {
        let AssignmentTarget::AssignmentTargetIdentifier(id) = &current.left else {
            return None;
        };
        targets.push(&**id);
        match &current.right {
            Expression::AssignmentExpression(next)
                if next.operator == AssignmentOperator::Assign =>
            {
                current = next;
            }
            // ADLC B3 (#27): a compound assignment ends the chain; it is the value
            // (`assign_expr`), the targets before it take that value.
            _ => break,
        }
    }
    Some((targets, current))
}

/// ADLC B3 (#27): the expression holds an assignment expression (looking through the forms that
/// evaluate their operands in place; a nested function is its own scope and is not entered).
/// J105-EX1: an update expression (`--n`, `i++`) is one too: it writes its target, and as a value
/// it is a walrus, which a thunk would bind in its own scope.
pub(super) fn has_assign(e: &Expression<'_>) -> bool {
    match e {
        Expression::AssignmentExpression(_) | Expression::UpdateExpression(_) => true,
        Expression::ParenthesizedExpression(p) => has_assign(&p.expression),
        Expression::TSAsExpression(x) => has_assign(&x.expression),
        Expression::TSSatisfiesExpression(x) => has_assign(&x.expression),
        Expression::TSNonNullExpression(x) => has_assign(&x.expression),
        Expression::TSTypeAssertion(x) => has_assign(&x.expression),
        Expression::BinaryExpression(b) => has_assign(&b.left) || has_assign(&b.right),
        Expression::LogicalExpression(l) => has_assign(&l.left) || has_assign(&l.right),
        Expression::UnaryExpression(u) => has_assign(&u.argument),
        Expression::AwaitExpression(a) => has_assign(&a.argument),
        Expression::ConditionalExpression(c) => {
            has_assign(&c.test) || has_assign(&c.consequent) || has_assign(&c.alternate)
        }
        Expression::StaticMemberExpression(m) => has_assign(&m.object),
        Expression::ComputedMemberExpression(m) => {
            has_assign(&m.object) || has_assign(&m.expression)
        }
        Expression::CallExpression(c) => {
            has_assign(&c.callee)
                || c.arguments.iter().any(|a| match a {
                    Argument::SpreadElement(s) => has_assign(&s.argument),
                    other => other.as_expression().is_some_and(has_assign),
                })
        }
        Expression::NewExpression(n) => {
            has_assign(&n.callee)
                || n.arguments.iter().any(|a| match a {
                    Argument::SpreadElement(s) => has_assign(&s.argument),
                    other => other.as_expression().is_some_and(has_assign),
                })
        }
        Expression::ChainExpression(c) => match &c.expression {
            ChainElement::CallExpression(call) => {
                has_assign(&call.callee)
                    || call.arguments.iter().any(|a| match a {
                        Argument::SpreadElement(s) => has_assign(&s.argument),
                        other => other.as_expression().is_some_and(has_assign),
                    })
            }
            ChainElement::StaticMemberExpression(m) => has_assign(&m.object),
            ChainElement::ComputedMemberExpression(m) => {
                has_assign(&m.object) || has_assign(&m.expression)
            }
            _ => false,
        },
        Expression::TemplateLiteral(t) => t.expressions.iter().any(has_assign),
        Expression::ArrayExpression(a) => a.elements.iter().any(|el| match el {
            ArrayExpressionElement::SpreadElement(s) => has_assign(&s.argument),
            ArrayExpressionElement::Elision(_) => false,
            other => other.as_expression().is_some_and(has_assign),
        }),
        Expression::ObjectExpression(o) => o.properties.iter().any(|p| match p {
            ObjectPropertyKind::ObjectProperty(p) => has_assign(&p.value),
            ObjectPropertyKind::SpreadProperty(s) => has_assign(&s.argument),
        }),
        Expression::SequenceExpression(s) => s.expressions.iter().any(has_assign),
        _ => false,
    }
}

/// J94-4P: the statement(s) of `t += r` for a local `t`, `value` being `arith`'s `t + r`. Two
/// proven `str`s are appended in place (`t += r`: CPython's and mypyc's append, which may grow `t`
/// where it stands; `t = _js_cat(t, r)` copies `t` on every call, quadratic in a loop). Where
/// `arith` wrote `_js_cat(t, r)` (neither end known safe) and `r` is a name or a literal, `_js_cat`'s
/// own test (a lead surrogate ending `t` and a trail surrogate starting `r`, `t[-1:]` / `r[:1]`
/// being `""` for an empty side, below every bound) chooses between its join and the append, so
/// the answer is `_js_cat`'s; an `r` that is one code point (`one`) is tested as it is. Any other
/// value is `t = value`, as before.
fn str_append(p: &str, target: &Py, right: &Py, value: &Py, one: bool) -> Vec<String> {
    let t = &target.code;
    let r = &right.code;
    if value.is_str && is_name(t) {
        if value.code == format!("_js_cat({t}, {r})") && simple_operand(r) {
            // `r` one code point (`one`: a for-of `const` over a proven `str`) is its own `r[:1]`.
            let first = if one { r.clone() } else { format!("{r}[:1]") };
            return vec![
                format!(
                    "{p}if _JS_TRAIL_MIN <= {first} <= _JS_TRAIL_MAX and _JS_LEAD_MIN <= {t}[-1:] <= _JS_LEAD_MAX:"
                ),
                format!("{p}    {t} = _js_cat({t}, {r})"),
                format!("{p}else:"),
                format!("{p}    {t} += {r}"),
            ];
        }
        if value.code == format!("{} + {}", target.at(ADD), right.at(ADD + 1)) {
            return vec![format!("{p}{t} += {r}")];
        }
    }
    vec![format!("{p}{t} = {}", value.code)]
}

/// `value`, evaluated after `check` (`Lowerer::early_check`), which may throw.
fn checked_first(check: Option<String>, value: Py) -> Py {
    match check {
        None => value,
        Some(check) => Py {
            code: format!("[{check}, {}][1]", value.code),
            prec: ATOM,
            ..value
        },
    }
}

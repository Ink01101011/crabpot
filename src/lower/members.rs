//! member reads: `o.k`, `o[k]`, optional chains (split out of `src/lower.rs` by J105-LS; no logic changed).

use super::*;

impl<'s> Lowerer<'s> {
    /// J87: the object of a member read. A frozen module object read here does not escape.
    fn member_object(&mut self, object: &Expression<'_>) -> Py {
        if let Expression::Identifier(id) = strip_parens(object)
            && self.frozen.contains(id.name.as_str())
            && !self.is_scoped(id.name.as_str())
            && self.frozen_objects.contains(id.name.as_str())
        {
            return self.global_read(id.name.as_str(), id.span, false);
        }
        self.expr(object)
    }

    /// J87: a property of a frozen module object is one of its literal values, or `undefined`.
    fn frozen_member(&self, object: &Py, read: Py) -> Py {
        match &object.elem {
            // J91-3 (#341): an `own` list, Map or Set's `elem` is what it holds, not property values.
            Some(value) if !object.is_list && !object.top && !object.own => Py {
                nn: Some(Box::new(value.shallow())),
                no_null: value.never_null(),
                ..read
            },
            _ => read,
        }
    }

    /// J89-3: the source name of the Float64Array binding `e` names, if it names one.
    pub(super) fn typed_array(&self, e: &Expression<'_>) -> Option<String> {
        let Expression::Identifier(id) = strip(e) else {
            return None;
        };
        let name = id.name.as_str();
        if !self.is_scoped(name) {
            return None;
        }
        let key = self.var_key(name)?;
        self.typed_arrays.contains(&key).then(|| name.to_string())
    }

    /// J89-3: in the proven copy of a counted loop, `e` is its loop variable.
    pub(super) fn is_fast_index(&self, e: &Expression<'_>) -> bool {
        matches!((strip(e), &self.fast), (Expression::Identifier(id), Some(fast)) if id.name == fast.var.as_str())
    }

    /// J90-P3: `e` may be evaluated twice: a local name, or a literal index into one (a read
    /// of a list or a dict element runs no code).
    pub(super) fn twice_safe(&self, e: &Expression<'_>) -> bool {
        match strip(e) {
            Expression::Identifier(id) => self.is_scoped(id.name.as_str()),
            Expression::ComputedMemberExpression(m) => {
                matches!(strip(&m.object), Expression::Identifier(id) if self.is_scoped(id.name.as_str()))
                    && matches!(strip(&m.expression), Expression::NumericLiteral(_))
            }
            _ => false,
        }
    }

    /// J90-P3: `c` when `e` is `var + c` (or `var` itself, 0), `c` a whole-number literal or a
    /// module `const` bound to one.
    pub(super) fn index_offset(&self, e: &Expression<'_>, var: &str) -> Option<u64> {
        match strip(e) {
            Expression::Identifier(id) if id.name == var => Some(0),
            Expression::BinaryExpression(b) if b.operator == BinaryOperator::Addition => {
                if !matches!(strip(&b.left), Expression::Identifier(x) if x.name == var) {
                    return None;
                }
                self.int_literal(&b.right)
            }
            _ => None,
        }
    }

    /// J90-P3: a whole-number literal from 0 to 1024, or a module `const` bound to one.
    pub(super) fn int_literal(&self, e: &Expression<'_>) -> Option<u64> {
        match strip(e) {
            Expression::NumericLiteral(n)
                if n.value >= 0.0 && n.value.fract() == 0.0 && n.value <= 1024.0 =>
            {
                Some(n.value as u64)
            }
            Expression::Identifier(id) if !self.is_scoped(id.name.as_str()) => {
                self.int_consts.get(id.name.as_str()).copied()
            }
            _ => None,
        }
    }

    /// J90-P3: in the proven copy of a counted loop, the offset `c` of an index `i + c` (0 for
    /// `i` itself) into an array the copy reads directly.
    fn fast_offset(&self, e: &Expression<'_>) -> Option<u64> {
        let fast = self.fast.as_ref()?;
        self.index_offset(e, &fast.var)
    }

    pub(super) fn static_member(&mut self, m: &StaticMemberExpression<'_>) -> Py {
        // J105-FM2b (FM1 spec 5.5): `arguments.length`; `arguments.callee` throws V8's TypeError
        // (a strict function's arguments object).
        if !m.optional && self.is_arguments(&m.object) {
            return match m.property.name.as_str() {
                "length" if self.arguments_fn => Py {
                    is_num: true,
                    ..Py::atom("len(_js_args)")
                },
                "callee" if self.arguments_fn => Py::atom("_js_arguments_callee()"),
                _ => self.refuse(m.object.span(), "arguments read as a value"),
            };
        }
        if m.optional && self.substituted(&m.object).is_none() {
            return self.refuse(m.span, "optional chaining");
        }
        // J105-SYX (m2): `super.x` in a static initializer: the base class's `x`, through
        // `_js_get` (a static getter runs with no `this`, as static code has none in the subset).
        if let Expression::Super(_) = &m.object
            && let Some(base) = self.static_super.clone()
        {
            return Py::atom(format!(
                "_js_get({base}, {})",
                py_str(m.property.name.as_str())
            ));
        }
        // J105-SY2: `super.x` in an instance member of a derived class: `x` looked up from the
        // base's prototype on, read with `this` as the receiver (a getter runs on it).
        if let Expression::Super(_) = &m.object
            && let Some(class) = self.instance_super.clone()
        {
            let key = m.property.name.as_str();
            // The nearest class of the base chain that has `key` has it as a getter or a method:
            // Python's `super()` finds the same member and runs the getter on `self`.
            if self.base_member_is_getter_or_method(key) {
                return Py::atom(format!("super({class}, self).{key}"));
            }
            return Py::atom(format!("_js_cls_super_get({class}, self, {})", py_str(key)));
        }
        // J105-SY1 (row 2): `C.x` of a static field of a class this module declares (or `this.x`
        // in its static initializers): the class attribute, `undefined` before its initializer
        // runs. Any other key of a class reads through `_js_get`.
        if !m.optional
            && let Some((class, known)) = self.static_receiver(&m.object)
        {
            let key = m.property.name.as_str();
            if known.contains(key) && !matches!(key, "name" | "length") {
                return Py::atom(static_slot_read(&class, key));
            }
            let static_method = match strip(&m.object) {
                Expression::Identifier(id) => self
                    .class_static_methods
                    .get(id.name.as_str())
                    .is_some_and(|names| names.contains(key)),
                _ => false,
            };
            if !static_method {
                return Py::atom(format!("_js_get({class}, {})", py_str(key)));
            }
        }
        // J103-UM4: a held field is read only in its class's kept methods.
        if let Some(refused) = self.held_read(m) {
            return refused;
        }
        // J103-U4: `new.target.name` in a constructor: the constructing class's name.
        if let Expression::NewTarget(_) = strip(&m.object) {
            if m.property.name == "name"
                && self.ctor.is_some_and(|(depth, _)| depth == self.rets.len())
            {
                return Py {
                    is_str: true,
                    ..Py::atom("_js_new_target_name(self)")
                };
            }
            return self.refuse(
                m.span,
                "new.target other than new.target.name in a constructor",
            );
        }
        // J103-C1: an async member is only ever called (`call` sees every call of it).
        // J103-CX: or read where `allow_async_read` allows it (a `null` or truth test).
        // J105-AS2: in package mode it is an ordinary function value (its call answers a promise).
        if !self.ctx.promise_model
            && self.ctx.async_members.contains(m.property.name.as_str())
            && !self.async_read_ok.contains(&m.span)
            && !self.declared_sync(&m.object, m.property.name.as_str(), false)
        {
            return self.refuse(m.span, ASYNC_MEMBER_REFUSAL);
        }
        // J87-3: `Number.MAX_SAFE_INTEGER`, the constant; `process.env.NAME`, the adapter.
        // ADLC B3 (#27): and the other number constants. J105-LM1 (M01): their rows (`number.toml`).
        if let Expression::Identifier(id) = strip(&m.object)
            && id.name == "Number"
            && !self.is_local("Number")
        {
            let name = m.property.name.as_str();
            // No row's `py` says a negated loanword.
            if name == "NEGATIVE_INFINITY" {
                return Py {
                    pure: true,
                    ..returned(Ret::Num, "(-_JS_INFINITY)".to_string())
                };
            }
            if is_number_constant(name)
                && let Some(py) = self.member_row("Number", name, m.span)
            {
                return py;
            }
        }
        if self.is_process_env(&m.object) {
            let key = py_str(m.property.name.as_str());
            return self.process_env_read(key, m.object.span());
        }
        // J90-3: a constant of a namespace-imported Node module (`path.sep`): its adapter
        // row, read by name. Anything else of the namespace stays refused below.
        if let Expression::Identifier(id) = strip(&m.object)
            && !self.is_scoped(id.name.as_str())
            && let Some(module) = self.namespaces.get(id.name.as_str()).cloned()
            && let Some(adapter) = self.ctx.adapters.import(&module, m.property.name.as_str())
            && adapter.kind == AdapterKind::Constant
        {
            self.imports
                .entry(self.ctx.adapter_module.clone())
                .or_default()
                .insert(adapter.py_name.to_string());
            return Py {
                pure: true,
                ..Py::atom(adapter.py_name.to_string())
            };
        }
        // J89-3: a Float64Array's `.length` (fixed when it is made); nothing else of it.
        if let Some(name) = self.typed_array(&m.object) {
            if m.property.name != "length" {
                let construct = format!("a Float64Array's .{}", m.property.name);
                return self.refuse(m.span, construct);
            }
            let py = self.local_py(&name);
            return Py {
                pure: true,
                ..returned(Ret::Num, format!("len({py})"))
            };
        }
        // J88-2: `process.env` itself as a value (a default parameter): a snapshot of the
        // environment taken where it is read (`process_env_all`), which a read-only use
        // cannot tell from the live object.
        if m.property.name == "env"
            && matches!(strip(&m.object), Expression::Identifier(p) if p.name == "process")
            && !self.is_local("process")
        {
            let Some(adapter) = self.ctx.adapters.global("process.env.all") else {
                // J105-NG1: without a host row, the live view of the environment (`_JsNodeEnv`).
                return self.process_env(m.span);
            };
            self.imports
                .entry(self.ctx.adapter_module.clone())
                .or_default()
                .insert(adapter.py_name.to_string());
            return Py::atom(format!("{}()", adapter.py_name));
        }
        // J88-2: `process.pid`, the adapter.
        if let Expression::Identifier(id) = strip(&m.object)
            && id.name == "process"
            && m.property.name == "pid"
            && !self.is_local("process")
        {
            let Some(adapter) = self.ctx.adapters.global("process.pid") else {
                // J105-NG1: without a host row, the running process's id. J105-LM1 (M03): its row.
                return self
                    .member_row("process", "pid", m.span)
                    .unwrap_or_else(|| self.refuse(id.span, "global process"));
            };
            self.imports
                .entry(self.ctx.adapter_module.clone())
                .or_default()
                .insert(adapter.py_name.to_string());
            return returned(Ret::Num, format!("{}()", adapter.py_name));
        }
        // J105-NGX (Q-NGR-1 = A): `process.argv` declared by the host (`process.argv`, a function row answering
        // the array), as `process.pid` is; without one the core answers it in a compiled program entry only.
        if let Expression::Identifier(id) = strip(&m.object)
            && id.name == "process"
            && m.property.name == "argv"
            && !self.is_local("process")
            && let Some(adapter) = self.ctx.adapters.global("process.argv")
        {
            self.imports
                .entry(self.ctx.adapter_module.clone())
                .or_default()
                .insert(adapter.py_name.to_string());
            return returned(Ret::Any, format!("{}()", adapter.py_name));
        }
        // J105-NG1: a member of `process` the core does not model (`cwd`, `exit`, ...) is refused where it is
        // written, as `process` itself was before; the modelled ones read `_JS_NODE_PROCESS` (the row
        // `global.process.value`). J105-NGX: `argv` / `exitCode` (by mode, Q-NGR-1), `versions` / `release`
        // (pinned, Q-P6-4) are decided at run time.
        if let Expression::Identifier(id) = strip(&m.object)
            && id.name == "process"
            && self.is_host_global("process")
            && !matches!(
                m.property.name.as_str(),
                "env"
                    | "platform"
                    | "stdout"
                    | "stderr"
                    | "pid"
                    | "version"
                    | "emitWarning"
                    | "argv"
                    | "exitCode"
                    | "versions"
                    | "release"
            )
        {
            return self.refuse(id.span, "global process");
        }
        // ADLC B3 (#27, B3-X1F1): `x.constructor.name` is the constructor's JS name
        // (`_js_constructor_name`); the constructor itself is read by the arm below. J105-LM4 (M04): the
        // read of `.constructor` its row answers, fused with the read of its `name`.
        if m.property.name == "name"
            && let Expression::StaticMemberExpression(inner) = strip(&m.object)
            && inner.property.name == "constructor"
            && !inner.optional
            && !self.class_this(&inner.object)
            && let Some(row) = rows::fused_read("constructor", "method.constructor.value")
        {
            let object = self.expr(&inner.object);
            self.rows.selected.push((inner.span, row.id.clone()));
            return Py::atom(format!("_js_constructor_name({})", object.code));
        }
        // J88-2: `x.constructor` as a value: an own data property, else a compiled class; a built-in's
        // constructor is refused at run time. J105-LM4 (M04): its row (`object.toml`).
        if m.property.name == "constructor" && !self.class_this(&m.object) {
            let object = self.expr(&m.object);
            let top = object.top;
            return match self.pick_read(m, object) {
                // Of an optimistic receiver the site claims nothing, not everything.
                Ok(read) if top => Py::atom(read.code),
                Ok(read) => read,
                Err(object) => Py::atom(format!("_js_get({}, \"constructor\")", object.code)),
            };
        }
        // J105-CM1 (row 3): `this.m` where the class assigns a member named like its method `m`:
        // the own value once assigned, else the method read as a value (refused at run time).
        if self.class_this(&m.object)
            && self
                .class_ctx
                .as_ref()
                .is_some_and(|class| class.shadow.contains(m.property.name.as_str()))
        {
            return Py::atom(format!(
                "_js_object_get(self, {})",
                py_str(m.property.name.as_str())
            ));
        }
        // J86-R finding 3: this arm is never a call's callee (`call` takes that member
        // itself), so a callable name here is a method read as a value.
        // J87: unless the receiver's declared type makes the member a data field.
        // B3-T4: a name that no compiled or adapter class defines as a method reads through
        // `_js_get`, which refuses at run time on a receiver whose JS type carries the method.
        if self.is_method_name(&m.object, m.property.name.as_str())
            && (self.class_this(&m.object) || self.is_class_method_name(m.property.name.as_str()))
            && !self.declared_data(&m.object, m.property.name.as_str())
            && !self.declared_sync(&m.object, m.property.name.as_str(), true)
            && !self.match_data(&m.object, m.property.name.as_str())
            && !self.decl_field(&m.object, m.property.name.as_str())
            && self.method_value_refused(&m.object, m.property.name.as_str())
        {
            if let Some(first) = self.method_value_of(&m.object, m.property.name.as_str()) {
                let object = self.expr(&m.object);
                return Py::atom(format!(
                    "_js_method_of({}, {}, {first})",
                    object.code,
                    py_str(m.property.name.as_str())
                ));
            }
            let construct = method_as_value(m.property.name.as_str());
            return self.refuse(m.span, construct);
        }
        // J86: `this.x` is the attribute itself; `Object.prototype` a stand-in compared by
        // identity (`Object.getPrototypeOf(o) === Object.prototype`).
        if self.class_this(&m.object) {
            return self.this_member(m.property.name.as_str(), m.span);
        }
        // J105-FM3 (FM1 spec 7.3): `Object.prototype.toString` as a value tags its `this`.
        // J105-FMX (gate: dequal, qs): `hasOwnProperty` and `propertyIsEnumerable` too, each a
        // function that reads its `this` (`.call(o, k)`). J105-RF2 (object model 5.5):
        // `isPrototypeOf`, `valueOf` and `toLocaleString` are values the run time answers
        // (`_object.py`); the legacy accessors stay J105-PM1's, refused. J105-RF2 (5.5, 7.2):
        // `Function.prototype.toString` is the native-detection method value (`_object.py`).
        // J105-LM1 (M05): each is its row of the path (`object.toml`, `function.toml`); the site
        // claims nothing of the answer.
        let path = if self.is_object_prototype(&m.object) {
            Some("Object.prototype")
        } else if self.is_function_prototype(&m.object) {
            Some("Function.prototype")
        } else {
            None
        };
        if let Some(path) = path
            && let Some(py) = self.member_row(path, m.property.name.as_str(), m.span)
        {
            return Py::atom(py.code);
        }
        // `Function.prototype` is a callable value, `Object.prototype` a stand-in.
        if let Expression::Identifier(id) = strip(&m.object)
            && m.property.name == "prototype"
            && match id.name.as_str() {
                "Function" => self.is_host_global("Function"),
                "Object" => !self.is_local("Object"),
                _ => false,
            }
            && let Some(py) = self.member_row(id.name.as_str(), "prototype", m.span)
        {
            return py;
        }
        // J91-3 (#341): `.length` / `.size` of a local reads it without letting it escape.
        if matches!(m.property.name.as_str(), "length" | "size") {
            self.seal_next(&m.object, Seal::Use);
        }
        // J105-G1B (row 1): `Array.prototype`'s methods read as values (`builtin_values.rs`).
        if let Some(py) = self.array_proto_member(m) {
            return py;
        }
        // J105-GE1: a `position = "value"` row of `Ns.name` (`rows.rs`).
        if !self.arm_row(m)
            && let Some(py) = self.pick_static_value(m)
        {
            return py;
        }
        // J105-FM4 (FM1 spec 7.1): a builtin read as a value answers `name`, `length` and the statics
        // its value rows name; any other member (`Array.prototype.push`, `Symbol.iterator`) keeps
        // the builtin's compile-time refusal.
        if let Expression::Identifier(id) = strip(&m.object)
            && !matches!(m.property.name.as_str(), "name" | "length")
            && let Some(builtin) = self.builtin_named(id.name.as_str())
            && !self.builtin_class_value(&builtin)
        {
            if m.property.name == "prototype"
                && let Some(py) = self.builtin_prototype(&builtin, m.span)
            {
                return py;
            }
            return self.refuse(id.span, format!("global {builtin}"));
        }
        self.str_spread = None;
        let object = self.member_object(&m.object);
        // J94-4P: `[...s].length`, `s` a proven `str`: `len(s)`. Python iterates a `str`
        // by code point, so `[*s]` holds `len(s)` items whatever `s` holds; the list is
        // not built. (JS counts code points too, the J94-3P for-of argument.)
        if let Some(arg) = self.str_spread.take()
            && m.property.name == "length"
            && matches!(strip(&m.object), Expression::ArrayExpression(_))
            && object.code == format!("[*{arg}]")
        {
            return len_idx(returned(Ret::Num, format!("len({arg})")));
        }
        // J105-LM0b (P): a `position = "value"` row of `.k` (`rows.rs`).
        let object = match self.pick_read(m, object) {
            Ok(py) => return py,
            Err(object) => object,
        };
        // J87: a read of an optimistic value is optimistic too (`types::Fact::top`).
        if object.top {
            let read = match m.property.name.as_str() {
                "length" => format!("_js_len({})", object.code),
                prop => format!("_js_get({}, {})", object.code, py_str(prop)),
            };
            return Py::atom(read).with_fact(None);
        }
        match m.property.name.as_str() {
            // A known number only on a known string: on any other receiver `.length` is
            // whatever the object holds (`{length: '1'}`), so it is compared, added and
            // equated through the runtime, as any unknown value is (J85-R2 L1).
            // J87: a proven `str` counts UTF-16 units without the dispatch; a proven list
            // is its Python length.
            "length" if object.is_str => match self.units_of(&m.object, true) {
                Some(units) => len_idx(returned(Ret::Num, format!("len({units})"))),
                None => len_idx(returned(Ret::Num, format!("_js_str_len({})", object.code))),
            },
            // J94-4P: `s.split(sep).length` (the call itself, `_js_m_split(s, sep)`) is
            // `_js_split_len(s, sep)`: the count of `sep`'s units in `s`'s plus one for a
            // non-empty `str` separator of a `str`, else the general call's `len`.
            "length"
                if object.is_list
                    && let Some(inner) = object
                        .code
                        .strip_prefix("_js_m_split(")
                        .and_then(|c| c.strip_suffix(')'))
                        .filter(|i| one_expression(i)) =>
            {
                len_idx(returned(Ret::Num, format!("_js_split_len({inner})")))
            }
            "length" if object.is_list => {
                len_idx(returned(Ret::Num, format!("len({})", object.code)))
            }
            "length" => Py::atom(format!("_js_len({})", object.code)),
            prop => {
                // J103-U3: a receiver proven a `dict` (`dict_read`).
                let read = self.dict_read(&object, prop).unwrap_or_else(|| {
                    Py::atom(format!("_js_get({}, {})", object.code, py_str(prop)))
                });
                self.frozen_member(&object, read)
            }
        }
    }

    /// `o[k]` (lifted out of `expr_inner` for ADLC B3 #27: a link of an optional chain).
    pub(super) fn computed_member(&mut self, m: &ComputedMemberExpression<'_>) -> Py {
        // J105-FM2b (FM1 spec 5.5): `arguments[i]`, an index (anything else stops loudly).
        if !m.optional && self.is_arguments(&m.object) {
            if !self.arguments_fn {
                return self.refuse(m.object.span(), "arguments read as a value");
            }
            let key = self.expr(&m.expression);
            if let Some(read) = self.mapped_index(&key.code) {
                return Py::atom(read);
            }
            return Py::atom(format!(
                "_js_arguments_at({}, {})",
                self.args_now(),
                key.code
            ));
        }
        if m.optional && self.substituted(&m.object).is_none() {
            return self.refuse(m.span, "optional chaining");
        }
        // J87-3: `process.env[name]`, through the adapter.
        if self.is_process_env(&m.object) {
            let key = self.expr(&m.expression);
            return self.process_env_read(key.code, m.object.span());
        }
        // J89-3: an element of a Float64Array: a float, or `undefined` for a key that is
        // not a valid index (`_js_ta_get`); in the proven copy of a counted loop, at the
        // loop variable, the element itself.
        if let Some(name) = self.typed_array(&m.object) {
            let py = self.local_py(&name);
            if self.is_fast_index(&m.expression)
                && self.fast.as_ref().is_some_and(|f| f.typed.contains(&name))
            {
                let var = self.local_py(&self.fast.as_ref().unwrap().var);
                return Py {
                    pure: true,
                    ..Py::atom(format!("{py}[{var}]")).with_fact(Some(&Fact::f64()))
                };
            }
            let key = self.expr(&m.expression);
            return Py::atom(format!("_js_ta_get({py}, {})", key.code))
                .with_fact(Some(&Fact::or_undefined(Fact::f64())));
        }
        // J89-3: in the proven copy of a counted loop, an element of a plain array its guard
        // checked (`_js_doubles`): a proven number. J90-P3: at `i + c` too, and an element
        // of an array the guard only bounds-checked, read as it is (proving nothing).
        if let Some(c) = self.fast_offset(&m.expression)
            && let Expression::Identifier(id) = strip(&m.object)
            && let Some(fast) = self.fast.as_ref()
            && (fast.plain.contains(id.name.as_str()) || fast.pass.contains(id.name.as_str()))
        {
            let fact = if fast.plain.contains(id.name.as_str()) {
                Fact::num()
            } else {
                Fact::default()
            };
            let py = self.local_py(id.name.as_str());
            let var = self.local_py(&fast.var);
            let at = if c == 0 { var } else { format!("{var} + {c}") };
            return Py {
                pure: true,
                ..Py::atom(format!("{py}[{at}]")).with_fact(Some(&fact))
            };
        }
        // A literal key is a name (`xs['map']`); a computed one is checked at run time
        // (`_js_get` raises on a method name the receiver's JS type carries).
        if let Expression::StringLiteral(key) = strip(&m.expression)
            && let Some(name) = key.value.as_str()
            && self.is_method_name(&m.object, name)
            && !self.declared_data(&m.object, name)
            && !self.decl_field(&m.object, name)
            && !self.record_read(&m.object, name)
            && self.method_value_refused(&m.object, name)
        {
            let construct = method_as_value(name);
            return self.refuse(m.span, construct);
        }
        let literal_index = match strip(&m.expression) {
            Expression::NumericLiteral(n) if n.value >= 0.0 && n.value.fract() == 0.0 => {
                Some(n.value as usize)
            }
            _ => None,
        };
        let object = if literal_index.is_some() {
            match strip_parens(&m.object) {
                Expression::Identifier(id) if self.is_scoped(id.name.as_str()) => {
                    self.peek(&m.object)
                }
                _ => self.member_object(&m.object),
            }
        } else {
            self.member_object(&m.object)
        };
        let key = self.expr(&m.expression);
        if object.top || key.top {
            return Py::atom(format!("_js_get({}, {})", object.code, key.code)).with_fact(None);
        }
        // J103-U3: `o['k']`, `o` proven a `dict` (`dict_read`).
        if let Expression::StringLiteral(k) = strip(&m.expression)
            && let Some(k) = k.value.as_str()
            && let Some(read) = self.dict_read(&object, k)
        {
            return self.frozen_member(&object, read);
        }
        // J94-4P: a module `const` bound to a plain object literal (`plain_objects`, a
        // `dict` whatever was done to it) read by a name proven a `str`: the dict's own
        // value or `undefined`, which is `_js_get`'s first branch for that pair, unless the
        // key names an `Object.prototype` member, which `_js_get` itself answers (its own
        // value, or the refusal of the inherited one).
        if key.is_str
            && is_name(&key.code)
            && let Expression::Identifier(id) = strip_parens(&m.object)
            && !self.is_scoped(id.name.as_str())
            && self.plain_objects.contains(id.name.as_str())
        {
            let (o, k) = (&object.code, &key.code);
            // A key that is one code point (a for-of `const` over a proven `str`) names no
            // `Object.prototype` member: each of those names is longer.
            let read = if self.is_code_point(&m.expression) {
                Py::atom(format!("{o}.get({k}, _JS_UNDEFINED)"))
            } else {
                Py::new(
                    format!(
                        "{o}.get({k}, _JS_UNDEFINED) if {k} not in _JS_OBJECT_PROTO_NAMES else _js_get({o}, {k})"
                    ),
                    TERNARY,
                )
            };
            return self.frozen_member(&object, read);
        }
        // J87: an index into a proven `str` is a `str` or `undefined`.
        let unit = |code: Py| Py {
            nn: Some(Box::new(Fact::str_())),
            no_null: true,
            ..code
        };
        // J87: a hoisted view is indexed inline (a simple key) or by `_js_units_at`.
        if let Some(units) = self.units_of(&m.object, object.is_str) {
            if let Some(k) = literal_index {
                return unit(Py::new(
                    format!("{units}[{k}] if len({units}) > {k} else _JS_UNDEFINED"),
                    TERNARY,
                ));
            }
            if key.pure && key.prec == ATOM {
                let k = &key.code;
                return unit(Py::new(
                    format!(
                        "{units}[{k}] if type({k}) is int and 0 <= {k} < len({units}) else _js_str_at({}, {k})",
                        object.code
                    ),
                    TERNARY,
                ));
            }
            return unit(Py::atom(format!(
                "_js_units_at({units}, {}, {})",
                object.code, key.code
            )));
        }
        // J87: an index into a proven `str` or list skips the receiver dispatch.
        if object.is_str {
            return unit(Py::atom(format!(
                "_js_str_at({}, {})",
                object.code, key.code
            )));
        }
        // J87: a literal index into a fresh (or held) array of known length is that element.
        if object.is_list
            && let (Some(k), Some(tuple)) = (literal_index, &object.tuple)
            && let Some(element) = tuple.get(k)
        {
            // Shallow: the element's own array may be mutated through this one.
            let element = element.shallow();
            return Py::atom(format!("{}[{k}]", object.at(ATOM))).with_fact(Some(&element));
        }
        if object.is_list {
            return Py::atom(format!("_js_list_at({}, {})", object.code, key.code));
        }
        // J90-PF: inside a loop body, a read by a key proven a number, of a receiver and a
        // key that are names: the list's element when the receiver is a list and the key
        // an int index inside it (`_js_get`'s own branch for that pair), else `_js_get`.
        let index_literal =
            literal_index.is_some() && is_int_literal(&key.code) && key.code.len() < 16;
        let read = if key.is_num
            && self.hot_here()
            && is_name(&object.code)
            && (is_name(&key.code) || index_literal)
        {
            let (o, k) = (&object.code, &key.code);
            // J91-1 (#341): less the tests a key proven a safe int (or an index) answers.
            // J91-2: an index keeps `type(k) is int`, the test mypyc narrows `k` by (no
            // test is left for a literal, which mypyc already types an int).
            let k_test = if index_literal {
                format!("{k} < len({o})")
            } else if key.is_idx && !key.top {
                format!("type({k}) is int and {k} < len({o})")
            } else {
                // J91-2: a safe int that is not an index keeps every test (its sign
                // test, and `type(k) is int` for mypyc).
                format!("type({k}) is int and 0 <= {k} < len({o})")
            };
            Py::atom(format!(
                "({o}[{k}] if type({o}) is list and {k_test} else _js_get({o}, {k}))"
            ))
        } else {
            Py::atom(format!("_js_get({}, {})", object.code, key.code))
        };
        // J87: element 0 of what `exec` returned is the matched `str` (reading it from
        // `null` is the TypeError JS raises too).
        if object.is_match
            && matches!(strip(&m.expression), Expression::NumericLiteral(n) if n.value == 0.0)
        {
            return Py {
                is_str: true,
                ..read
            };
        }
        self.frozen_member(&object, read)
    }

    /// J87-3: `o?.k` / `o?.[k]`, one optional member read whose object holds no other optional link
    /// (`_js_opt_get`: `undefined` when `o` is null or undefined, else the read). An optional call,
    /// a link after the optional one (`o?.k.j`) and a chain of them stay refused.
    pub(super) fn chain(&mut self, c: &ChainExpression<'_>) -> Py {
        if let Some(general) = self.chain_general(c) {
            return general;
        }
        let (object, key, optional, span) = match &c.expression {
            ChainElement::StaticMemberExpression(m) => {
                let name = m.property.name.as_str();
                if self.is_method_name(&m.object, name)
                    && !self.declared_data(&m.object, name)
                    && self.method_value_refused(&m.object, name)
                {
                    let construct = method_as_value(name);
                    return self.refuse(m.span, construct);
                }
                (&m.object, None, m.optional, m.span)
            }
            ChainElement::ComputedMemberExpression(m) => {
                if let Expression::StringLiteral(key) = strip(&m.expression)
                    && let Some(name) = key.value.as_str()
                    && self.is_method_name(&m.object, name)
                    && !self.declared_data(&m.object, name)
                    && self.method_value_refused(&m.object, name)
                {
                    let construct = method_as_value(name);
                    return self.refuse(m.span, construct);
                }
                (&m.object, Some(&m.expression), m.optional, m.span)
            }
            _ => return self.refuse(c.span, "optional chaining other than one member read"),
        };
        if !optional || has_optional(object) {
            return self.refuse(span, "optional chaining other than one member read");
        }
        let object = self.member_object(object);
        let key = match (key, &c.expression) {
            (Some(e), _) => self.expr(e).code,
            (None, ChainElement::StaticMemberExpression(m)) => py_str(m.property.name.as_str()),
            (None, _) => unreachable!("a static member read"),
        };
        Py::atom(format!("_js_opt_get({}, {key})", object.code))
    }

    /// ADLC B3 (#27): an optional chain `chain` does not lower as one optional member read: links
    /// after the optional one (`o?.k.j`), several optional links (`o?.k?.j`) and a method called
    /// on an optional link (`o?.k?.join(",")`). The object of the outermost optional link is
    /// lowered (itself a chain, when it holds an optional link), and the rest of the chain inside
    /// `_js_opt_then(object, lambda p: rest)`, with `p` standing for that object: `undefined`, and
    /// nothing more evaluated, when the object is null or undefined, as JS short-circuits the
    /// whole chain. An optional call (`f?.()`, `o.f?.()`) is such a link: its callee is the object, and
    /// the arguments are lowered inside the lambda, so a short circuit never evaluates them.
    fn chain_general(&mut self, c: &ChainExpression<'_>) -> Option<Py> {
        let (inner, simple) = match &c.expression {
            ChainElement::StaticMemberExpression(m) => (
                if m.optional {
                    Some(&m.object)
                } else {
                    last_optional(&m.object)
                },
                m.optional && !has_optional(&m.object),
            ),
            ChainElement::ComputedMemberExpression(m) => (
                if m.optional {
                    Some(&m.object)
                } else {
                    last_optional(&m.object)
                },
                m.optional && !has_optional(&m.object),
            ),
            ChainElement::CallExpression(call) => (
                if call.optional {
                    Some(&call.callee)
                } else {
                    last_optional(&call.callee)
                },
                false,
            ),
            _ => return None,
        };
        if simple {
            return None;
        }
        let inner = inner?;
        let object = match &c.expression {
            ChainElement::CallExpression(call) if call.optional => self.opt_callee(&call.callee),
            _ => None,
        };
        let object = match object {
            Some(object) => object,
            None => self.opt_expr(inner),
        };
        let name = format!("_js_c{}", self.tmp);
        self.tmp += 1;
        self.chain_subst
            .push((strip_parens(inner).span(), name.clone()));
        self.in_callback += 1;
        self.chain_lambdas += 1;
        let rest = match &c.expression {
            ChainElement::StaticMemberExpression(m) => self.static_member(m),
            ChainElement::ComputedMemberExpression(m) => self.computed_member(m),
            ChainElement::CallExpression(call) => self.call(call),
            _ => unreachable!("matched above"),
        };
        self.chain_lambdas -= 1;
        self.in_callback -= 1;
        self.chain_subst.pop();
        Some(Py::atom(format!(
            "_js_opt_then({}, lambda {name}: {})",
            object.code,
            rest.at(TERNARY)
        )))
    }

    /// J105-FM3 (FM1 spec 3.2): the callee of an optional call `o.m?.(...)` / `o?.[k]?.(...)`, a
    /// member: its value as a function that gets `o` as `this` (`_js_opt_ref`), `undefined` when
    /// it is null or undefined (or `o` is, past a `?.`). `None` for any other callee, or a member
    /// whose method read stays refused (`optional_call` refuses it).
    fn opt_callee(&mut self, callee: &Expression<'_>) -> Option<Py> {
        let (object, key) = match strip(callee) {
            Expression::StaticMemberExpression(m) => (&m.object, None),
            Expression::ComputedMemberExpression(m) => (&m.object, Some(&m.expression)),
            _ => return None,
        };
        // J105-FMX (B2): `this.f?.()` of a field (or a bag member) holding a function gets the
        // instance as `this`, as `this.f()` does; a declared method stays the class's own path.
        if self.class_this(object)
            && let Expression::StaticMemberExpression(m) = strip(callee)
            && let Some(class) = self.class_ctx.as_ref()
        {
            let name = m.property.name.as_str();
            // A bag or shadowing member is read as its attribute (the method until shadowed).
            if class.bag.contains(name) || class.shadow.contains(name) {
                return Some(Py::atom(format!(
                    "_js_opt_ref(self, {}, getattr)",
                    py_str(name)
                )));
            }
            if !class.methods.contains(name) && class.members.contains(name) {
                return Some(Py::atom(format!("_js_opt_ref(self, {})", py_str(name))));
            }
            return None;
        }
        if self.class_this(object) || matches!(strip(object), Expression::Super(_)) {
            return None;
        }
        if let Expression::StaticMemberExpression(m) = strip(callee)
            && self.is_method_name(object, m.property.name.as_str())
            && !self.declared_data(object, m.property.name.as_str())
            && self.method_value_refused(object, m.property.name.as_str())
        {
            return None;
        }
        let read = |this: &mut Self, at: &str| {
            let key = match (key, strip(callee)) {
                (Some(e), _) => this.expr(e).code,
                (None, Expression::StaticMemberExpression(m)) => py_str(m.property.name.as_str()),
                (None, _) => unreachable!("a static member"),
            };
            format!("_js_opt_ref({at}, {key})")
        };
        // The last `?.` of the callee short-circuits the whole callee (`o?.w.k?.()` is
        // `undefined` for a nullish `o`), as `opt_expr` does for a value.
        let Some(inner) = last_optional(callee) else {
            let receiver = self.expr(object);
            return Some(Py::atom(read(self, &receiver.code)));
        };
        let outer = self.opt_expr(inner);
        let name = format!("_js_c{}", self.tmp);
        self.tmp += 1;
        self.chain_subst
            .push((strip_parens(inner).span(), name.clone()));
        self.in_callback += 1;
        self.chain_lambdas += 1;
        let receiver = self.expr(object);
        let rest = read(self, &receiver.code);
        self.chain_lambdas -= 1;
        self.in_callback -= 1;
        self.chain_subst.pop();
        Some(Py::atom(format!(
            "_js_opt_then({}, lambda {name}: {rest})",
            outer.code
        )))
    }

    /// ADLC B3 (#27): `e`, a link inside an optional chain, as `chain_general` lowers the chain.
    fn opt_expr(&mut self, e: &Expression<'_>) -> Py {
        let Some(inner) = last_optional(e) else {
            return self.expr(e);
        };
        let object = self.opt_expr(inner);
        let name = format!("_js_c{}", self.tmp);
        self.tmp += 1;
        self.chain_subst
            .push((strip_parens(inner).span(), name.clone()));
        self.in_callback += 1;
        self.chain_lambdas += 1;
        let rest = self.expr(e);
        self.chain_lambdas -= 1;
        self.in_callback -= 1;
        self.chain_subst.pop();
        Py::atom(format!(
            "_js_opt_then({}, lambda {name}: {})",
            object.code,
            rest.at(TERNARY)
        ))
    }

    /// ADLC B3 (#27): the lambda parameter standing for `e` inside an optional chain, if any.
    pub(super) fn substituted(&self, e: &Expression<'_>) -> Option<String> {
        if self.chain_subst.is_empty() {
            return None;
        }
        let span = strip_parens(e).span();
        self.chain_subst
            .iter()
            .rev()
            .find(|(s, _)| *s == span)
            .map(|(_, name)| name.clone())
    }

    /// J87-3: `e` is `process.env`, with `process` the Node global (not a binding).
    fn is_process_env(&self, e: &Expression<'_>) -> bool {
        matches!(strip(e), Expression::StaticMemberExpression(env)
            if env.property.name == "env"
                && !env.optional
                && matches!(strip(&env.object), Expression::Identifier(p)
                    if p.name == "process" && !self.is_local("process")))
    }

    /// J105-LM1 (M03): `process.env` without a host adapter: its row, an object.
    fn process_env(&mut self, span: Span) -> Py {
        match self.member_row("process", "env", span) {
            Some(env) => Py {
                no_null: true,
                no_undef: true,
                ..env
            },
            None => self.refuse(span, "global process"),
        }
    }

    /// J87-3: a read of the process environment (`adapters.rs`, `process.env`): a string, or
    /// `undefined` when the variable is unset. J105-NG1: without a host row, the core's live view
    /// of `os.environ` (`_JsNodeEnv`). `span` is the `process.env` read.
    fn process_env_read(&mut self, key: String, span: Span) -> Py {
        let Some(adapter) = self.ctx.adapters.global("process.env") else {
            let env = self.process_env(span);
            return Py {
                no_null: true,
                ..Py::atom(format!("_js_get({}, {key})", env.code))
            };
        };
        self.imports
            .entry(self.ctx.adapter_module.clone())
            .or_default()
            .insert(adapter.py_name.to_string());
        Py {
            no_null: true,
            ..Py::atom(format!("{}({key})", adapter.py_name))
        }
    }
}

/// J105-FM2b: the key of `o.k` / `o?.k` (through parentheses and a chain).
pub(super) fn member_name<'a>(e: &'a Expression<'_>) -> Option<&'a str> {
    match strip(e) {
        Expression::StaticMemberExpression(m) => Some(m.property.name.as_str()),
        Expression::ChainExpression(c) => match &c.expression {
            ChainElement::StaticMemberExpression(m) => Some(m.property.name.as_str()),
            _ => None,
        },
        _ => None,
    }
}

/// An optional link anywhere in the member / call chain `e`.
pub(super) fn has_optional(e: &Expression<'_>) -> bool {
    match strip(e) {
        Expression::StaticMemberExpression(m) => m.optional || has_optional(&m.object),
        Expression::ComputedMemberExpression(m) => m.optional || has_optional(&m.object),
        Expression::CallExpression(call) => call.optional || has_optional(&call.callee),
        _ => false,
    }
}

/// ADLC B3 (#27): the object of the outermost optional link of the member / call chain `e`.
fn last_optional<'b, 'a>(e: &'b Expression<'a>) -> Option<&'b Expression<'a>> {
    match strip(e) {
        Expression::StaticMemberExpression(m) if m.optional => Some(&m.object),
        Expression::StaticMemberExpression(m) => last_optional(&m.object),
        Expression::ComputedMemberExpression(m) if m.optional => Some(&m.object),
        Expression::ComputedMemberExpression(m) => last_optional(&m.object),
        Expression::CallExpression(call) if call.optional => Some(&call.callee),
        Expression::CallExpression(call) => last_optional(&call.callee),
        _ => None,
    }
}

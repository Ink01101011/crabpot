//! member reads: `o.k`, `o[k]`, optional chains (split out of `src/lower.rs` by J105-LS; no logic changed).

use super::text_arrays::held_element;
use super::*;
use crate::adapters::{Plain, PlainIs, PlainNone};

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
        let binding = self.binding_at(name, id.span.start)?;
        self.typed_arrays
            .contains(&binding)
            .then(|| name.to_string())
    }

    /// J89-3: in the proven copy of a counted loop, `e` is its loop variable.
    pub(super) fn is_fast_index(&self, e: &Expression<'_>) -> bool {
        matches!((strip(e), &self.fast), (Expression::Identifier(id), Some(fast)) if id.name == fast.var.as_str())
    }

    /// J90-P3: `e` (lowered to `code`) as a test reads it first and as it reads it again: a local
    /// name twice; J105-LMF2: a literal index into one, bound at its first read (a getter or a
    /// proxy may answer it, once). `None` for anything else, and where `:=` cannot stand.
    pub(super) fn read_once(&mut self, e: &Expression<'_>, code: &str) -> Option<(String, String)> {
        match strip(e) {
            Expression::Identifier(id) if self.is_scoped(id.name.as_str()) => {
                Some((code.to_string(), code.to_string()))
            }
            Expression::ComputedMemberExpression(m)
                if matches!(strip(&m.object), Expression::Identifier(id) if self.is_scoped(id.name.as_str()))
                    && matches!(strip(&m.expression), Expression::NumericLiteral(_))
                    && self.no_walrus == 0
                    && self.in_callback == 0 =>
            {
                let name = self.bound_item();
                Some((format!("{name} := {code}"), name))
            }
            _ => None,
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
        if let Some(read) = self.host_field(m) {
            return read;
        }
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
        if self.global_this_builtin(m)
            && let Some(value) = self.pick_value(
                super::rows::Phrase::Global(m.property.name.as_str()),
                m.span,
            )
        {
            return value;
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
            && let Some((class, known)) = self.static_receiver(&m.object, &m.property.name)
        {
            let key = m.property.name.as_str();
            if known && !matches!(key, "name" | "length") {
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
            && self.names_global("Number")
        {
            let name = m.property.name.as_str();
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
            let host = self.host_row(&adapter.py_name);
            return Py {
                pure: true,
                ..Py::atom(host)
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
            && self.names_global("process")
        {
            let Some(adapter) = self.ctx.adapters.global("process.env.all") else {
                // J105-NG1: without a host row, the live view of the environment (`_JsNodeEnv`).
                return self.process_env(m.span);
            };
            let host = self.host_row(&adapter.py_name);
            return Py::atom(format!("{host}()"));
        }
        // J88-2: `process.pid`, the adapter.
        if let Expression::Identifier(id) = strip(&m.object)
            && id.name == "process"
            && m.property.name == "pid"
            && self.names_global("process")
        {
            let Some(adapter) = self.ctx.adapters.global("process.pid") else {
                // J105-NG1: without a host row, the running process's id. J105-LM1 (M03): its row.
                return self
                    .member_row("process", "pid", m.span)
                    .unwrap_or_else(|| self.refuse(id.span, "global process"));
            };
            let host = self.host_row(&adapter.py_name);
            return returned(Ret::Num, format!("{host}()"));
        }
        // J105-NGX (Q-NGR-1 = A): `process.argv` declared by the host (`process.argv`, a function row answering
        // the array), as `process.pid` is; without one the core answers it in a compiled program entry only.
        if let Expression::Identifier(id) = strip(&m.object)
            && id.name == "process"
            && m.property.name == "argv"
            && self.names_global("process")
            && let Some(adapter) = self.ctx.adapters.global("process.argv")
        {
            let host = self.host_row(&adapter.py_name);
            return returned(Ret::Any, format!("{host}()"));
        }
        // J105-NG1: a member of `process` the core does not model (`cwd`, `exit`, ...) is refused where it is
        // written, as `process` itself was before; the modelled ones read `_JS_NODE_PROCESS` (the row
        // `global.process.value`). J105-NGX: `argv` / `exitCode` (by mode, Q-NGR-1), `versions` / `release`
        // (pinned, Q-P6-4) are decided at run time.
        if let Expression::Identifier(id) = strip(&m.object)
            && id.name == "process"
            && self.names_global("process")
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
            // J105-OC6: `this.m`, a sync method of the class: read of the instance, whose class may be a
            // subclass that has its own `m` (what no method value may be stops there, loudly).
            if self.class_this(&m.object) && self.own_sync_method(m.property.name.as_str()) {
                return Py::atom(format!(
                    "_js_object_get(self, {})",
                    py_str(m.property.name.as_str())
                ));
            }
            let name = m.property.name.as_str();
            let mut construct = method_as_value(name);
            if self.class_this(&m.object) {
                construct.pop();
                construct +=
                    &format!("; `(...a) => this.{name}(...a)` is a function that calls it)");
            }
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
                "Function" => self.names_global("Function"),
                "Object" => self.names_global("Object"),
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
            return self.read_through_alias(m, py);
        }
        // J105-FM4 (FM1 spec 7.1): a builtin read as a value answers `name`, `length` and the statics
        // its value rows name; any other member (`Array.prototype.push`, `Symbol.iterator`) keeps
        // the builtin's compile-time refusal.
        if let Expression::Identifier(id) = strip(&m.object)
            && !matches!(m.property.name.as_str(), "name" | "length")
            && let Some(builtin) = self.builtin_named(id.name.as_str(), id.span.start)
            && !self.builtin_class_value(&builtin)
            // J105-EV2: an Error constructor's value is its class, which holds every static V8 gives it.
            && !builtin.ends_with("Error")
        {
            if m.property.name == "prototype"
                && let Some(py) = self.builtin_prototype(&builtin, m.span)
            {
                return self.alias_first(id, py);
            }
            return self.refuse(id.span, format!("global {builtin}"));
        }
        self.str_spread = None;
        let object = self.member_object(&m.object);
        // J105-LM0b (P): a `position = "value"` row of `.k` (`rows.rs`). J105-LM4 (M06): `.length` and
        // `.size` are core rows. `.length` is a known number only on a known string or list: any
        // other receiver may hold anything under the name (`{length: '1'}`), so it is compared, added
        // and equated through the runtime, as any unknown value is (J85-R2 L1).
        let object = match self.pick_read(m, object) {
            Ok(py) => return py,
            Err(object) => object,
        };
        // J87: a read of an optimistic value is optimistic too (`types::Fact::top`).
        if object.top {
            let read = format!(
                "_js_get({}, {})",
                object.code,
                py_str(m.property.name.as_str())
            );
            return Py::atom(read).with_fact(None);
        }
        // J103-U3: a receiver proven a `dict` (`dict_read`).
        let prop = m.property.name.as_str();
        let read = self
            .dict_read(&object, prop)
            .or_else(|| self.match_attr(&m.object, &object, prop))
            .unwrap_or_else(|| Py::atom(format!("_js_get({}, {})", object.code, py_str(prop))));
        self.frozen_member(&object, read)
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
            let read = Py::atom(format!("_js_list_at({}, {})", object.code, key.code));
            return match held_element(&object).filter(|_| key.is_num) {
                Some(element) => read.with_fact(Some(&element)), // J105-PT103
                None => read,
            };
        }
        // J90-PF: inside a loop body, a read by a key proven a number, of a receiver and a
        // key that are names: the list's element when the receiver is a list and the key
        // an int index inside it (`_js_get`'s own branch for that pair), else `_js_get`.
        let index_literal =
            literal_index.is_some() && is_int_literal(&key.code) && key.code.len() < 16;
        let item = if index_literal {
            self.match_item(&m.object, &object, &key.code)
        } else {
            None
        };
        let read = if let Some(item) = item {
            item
        } else if key.is_num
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

    /// J105-PT91: a literal index into a name that holds a match array or a nullish value: `_js_get`'s own branch
    /// for that pair, without the call. Proven: `null`, `undefined` and an array emptied since are false, and the
    /// bound stays (a pattern has the groups it has, and a program may shorten the array). Only declared
    /// (`DeclTy::match_array`), in a loop: `isinstance`, the test `_js_get` makes.
    fn match_item(&self, object: &Expression<'_>, py: &Py, k: &str) -> Option<Py> {
        let o = &py.code;
        let test = if match_or_nullish(py) {
            match k {
                "0" => o.clone(),
                _ => format!("{o} and {k} < len({o})"),
            }
        } else if self.declared_match(object, py) {
            match k {
                "0" => format!("isinstance({o}, list) and {o}"),
                _ => format!("isinstance({o}, list) and {k} < len({o})"),
            }
        } else {
            return None;
        };
        Some(Py::atom(format!(
            "({o}[{k}] if {test} else _js_get({o}, {k}))"
        )))
    }

    /// J105-PT91: `index` / `input` of such a name: the attribute `_js_get` reads (every match array has both).
    fn match_attr(&self, object: &Expression<'_>, py: &Py, name: &str) -> Option<Py> {
        if !matches!(name, "index" | "input") {
            return None;
        }
        let o = &py.code;
        let test = if match_or_nullish(py) {
            o.clone()
        } else if self.declared_match(object, py) {
            format!("type({o}) is _JsMatchArray")
        } else {
            return None;
        };
        Some(Py::atom(format!(
            "({o}.{name} if {test} else _js_get({o}, {}))",
            py_str(name)
        )))
    }

    /// J105-PT91: in a loop, a name TypeScript declares a match array (a claim, so the read tests it).
    fn declared_match(&self, object: &Expression<'_>, py: &Py) -> bool {
        !py.top && is_name(&py.code) && self.hot_here() && self.decl_of(object).match_array
    }

    /// J105-PT94: the test of a typed twin's guard, an adapter class's by the name this module imports it as.
    pub(super) fn guard_test(&self, fact: &Fact, name: &str) -> String {
        match fact.host.and_then(|row| self.host_class(row)) {
            Some(class) => format!("type({name}) is {class}"),
            None => types::guard_test(fact, name),
        }
    }

    /// J105-PT94: the Python name of the class of adapter row `row` in this module.
    fn host_class(&self, row: u32) -> Option<String> {
        let (local, _) = self.types.hosts.iter().find(|(_, r)| **r == row)?;
        self.classes.get(local).cloned()
    }

    /// J105-PT94: the row's `plain` entry of `name`, a field or a method.
    fn host_entry(&self, row: u32, name: &str, method: bool) -> Option<Plain> {
        let row = self.ctx.adapters.rows.get(row as usize)?;
        let found = row.plain.iter().find(|p| p.name == name)?;
        (found.args.is_some() == method).then(|| found.clone())
    }

    /// J105-PT94: the adapter class `e` may be read as: proven of a binding, or what TypeScript or a row says of it.
    pub(super) fn host_of(&mut self, e: &Expression<'_>) -> HostOf {
        if self.types.hosts.is_empty() {
            return HostOf::No;
        }
        let (object, name, method) = match strip(e) {
            Expression::Identifier(id) => {
                if let Some(key) = self.var_key(id.name.as_str()) {
                    match self.current(&key) {
                        None | Some(Fact { top: true, .. }) => return HostOf::Unseen,
                        Some(fact) => {
                            let nn = fact.nn.as_ref().and_then(|f| f.host);
                            if let Some(row) = fact.host.or(nn) {
                                return HostOf::Row(row);
                            }
                        }
                    }
                }
                return self.host_declared(e).map_or(HostOf::No, HostOf::Row);
            }
            Expression::StaticMemberExpression(m) => (&m.object, m.property.name.as_str(), false),
            Expression::CallExpression(c) if !c.optional => match strip(&c.callee) {
                Expression::StaticMemberExpression(m) => {
                    (&m.object, m.property.name.as_str(), true)
                }
                // A call of a compiled function: its declared answer.
                _ => return self.host_declared(e).map_or(HostOf::No, HostOf::Row),
            },
            Expression::ComputedMemberExpression(m) => {
                return self.host_items(&m.object).map_or(HostOf::No, HostOf::Row);
            }
            _ => return HostOf::No,
        };
        match self.host_of(object) {
            HostOf::Row(row) => match self.host_entry(row, name, method).map(|p| p.is) {
                Some(PlainIs::Class(row)) => HostOf::Row(row),
                _ => HostOf::No,
            },
            _ => HostOf::No,
        }
    }

    /// J105-PT94: the adapter class whose values the list or walk `e` holds, by the row's word: a claim, as `host_of`.
    pub(super) fn host_items(&mut self, e: &Expression<'_>) -> Option<u32> {
        let (object, name, method) = match strip(e) {
            Expression::ConditionalExpression(c) => {
                let one = self.host_items(&c.consequent);
                return one.or_else(|| self.host_items(&c.alternate));
            }
            Expression::StaticMemberExpression(m) => (&m.object, m.property.name.as_str(), false),
            Expression::CallExpression(c) => match strip(&c.callee) {
                Expression::StaticMemberExpression(m) => {
                    (&m.object, m.property.name.as_str(), true)
                }
                _ => return None,
            },
            _ => return None,
        };
        let HostOf::Row(row) = self.host_of(object) else {
            return None;
        };
        match self.host_entry(row, name, method)?.is {
            PlainIs::List(of) | PlainIs::Walk(of) => of,
            _ => None,
        }
    }

    /// J105-PT94: the adapter class TypeScript declares the binding `e` to be, which is a claim.
    fn host_declared(&self, e: &Expression<'_>) -> Option<u32> {
        let classes = self.decl_of(e).classes?;
        let mut keys = classes.iter();
        let (Some(key), None) = (keys.next(), keys.next()) else {
            return None;
        };
        let (module, name) = key.rsplit_once('#')?;
        let rows = &self.ctx.adapters.rows;
        let mut hosts = self.types.hosts.values().copied();
        hosts.find(|r| rows[*r as usize].is(Some(module), name))
    }

    /// J105-PT94: a for-of's binding is declared the class of row `row`, whose member it walks.
    pub(super) fn declare_host(&mut self, id: &BindingIdentifier<'_>, row: u32) {
        let row = &self.ctx.adapters.rows[row as usize];
        let key = format!("{}#{}", row.module.as_deref().unwrap_or(""), row.name);
        let decl = DeclTy {
            classes: Some(BTreeSet::from([key])),
            ..DeclTy::default()
        };
        self.declare_decl(id, decl);
    }

    /// J105-PT94: `o.k`, `k` a declared data field of the adapter class `o` is proven or declared to be.
    fn host_field(&mut self, m: &StaticMemberExpression<'_>) -> Option<Py> {
        if self.types.hosts.is_empty() || !self.host_link(m) {
            return None;
        }
        let name = m.property.name.as_str();
        let HostOf::Row(row) = self.host_of(&m.object) else {
            return None;
        };
        let entry = self.host_entry(row, name, false)?;
        let object = self.expr(&m.object);
        let general = |o: &str| format!("_js_get({o}, {})", py_str(name));
        Some(self.host_read(row, &entry, object, (&[], Vec::new()), &general))
    }

    /// J105-PT94: `o.m(...)`, `m` a declared method of the adapter class `o` is proven or declared to be. The object
    /// and the arguments run once, in order; where a test fails the call is the one made without the row's `plain`.
    pub(super) fn host_call(
        &mut self,
        c: &CallExpression<'_>,
        walked: bool,
        as_statement: bool,
    ) -> Option<Py> {
        if self.types.hosts.is_empty() || self.rows.host_general == Some(c.span) || c.optional {
            return None;
        }
        let Expression::StaticMemberExpression(m) = strip(&c.callee) else {
            return None;
        };
        if !self.host_link(m) {
            return None;
        }
        let name = m.property.name.as_str();
        let row = match self.host_of(&m.object) {
            HostOf::Row(row) => row,
            HostOf::No => return None,
            HostOf::Unseen => {
                // What the binding holds is not known yet, so neither is what the call answers.
                let rows: Vec<u32> = self.types.hosts.values().copied().collect();
                let named = |row: &u32| self.host_entry(*row, name, true).is_some();
                return rows.iter().any(named).then(|| {
                    self.host_general_call(c, walked, as_statement)
                        .with_fact(None)
                });
            }
        };
        let walrus = self.host_walrus();
        let entry = self.host_entry(row, name, true)?;
        let kinds = entry.args.clone()?;
        let walk = matches!(entry.is, PlainIs::Walk(_));
        if c.arguments.len() < entry.required
            || c.arguments.len() > kinds.len()
            || c.arguments.iter().any(|a| a.as_expression().is_none())
            || walk && !walked
        {
            return None;
        }
        let given = c.arguments.iter().filter_map(Argument::as_expression);
        let quiet = given.into_iter().all(quiet_argument);
        // On a name whose class is a claim, the other arm is the whole general call: its arguments are lowered twice.
        let mut general = None;
        if !walrus && !quiet {
            return Some(self.host_general_call(c, walked, as_statement));
        }
        if let Expression::Identifier(id) = strip(&m.object) {
            let key = self.var_key(id.name.as_str());
            let fact = key.and_then(|key| self.current(&key));
            if fact.is_none_or(|f| f.host.is_none()) {
                let call = self.host_general_call(c, walked, as_statement);
                if !quiet {
                    return Some(call);
                }
                general = Some(call.code);
            }
        }
        let object = self.expr(&m.object);
        let mut args = self.args_py(&c.arguments, None, false)?;
        let texts = args.iter().zip(&kinds).all(|(a, text)| !*text || a.is_str);
        if !quiet && !texts && object.host != Some(row) {
            // On `undefined` JS throws before the arguments run; a test of an argument would run it.
            return Some(self.host_general_call(c, walked, as_statement));
        }
        let mut tests = Vec::new();
        for (a, text) in args.iter_mut().zip(&kinds) {
            if !*text || a.is_str {
                continue;
            }
            if quiet {
                tests.push(format!("type({}) is str", a.code));
            } else {
                let v = self.bound_item();
                tests.push(format!("type({v} := {}) is str", a.code));
                a.code = v;
            }
        }
        let codes: Vec<String> = (args.iter().enumerate())
            .map(|(n, a)| a.at(hole_prec(&entry.py, n)))
            .collect();
        let words = callee_text(&c.callee)
            .filter(|t| !t.contains("(...)"))
            .map_or("None".to_string(), |t| py_str(&t));
        let other = |o: &str| {
            let call = general.clone().unwrap_or_else(|| {
                let key = py_str(name);
                let o = match quiet {
                    true => o.to_string(),
                    false => format!(
                        "{o} if {o} is not None and {o} is not _JS_UNDEFINED else _js_get({o}, {key})"
                    ),
                };
                let mut all = vec![o, key];
                all.extend(codes.iter().cloned());
                format!("_js_invoke({})", all.join(", "))
            });
            match walk {
                true => format!("_js_for_of({call}, {words}, True)"),
                false => call,
            }
        };
        Some(self.host_read(row, &entry, object, (&codes, tests), &other))
    }

    /// J105-PT94: `o.k`, or `o?.k` where the chain has bound `o`, which is there neither null nor undefined.
    fn host_link(&self, m: &StaticMemberExpression<'_>) -> bool {
        !m.optional || self.substituted(&m.object).is_some()
    }

    /// J105-PT94: whether `:=` may bind a value here.
    fn host_walrus(&self) -> bool {
        self.no_walrus == 0 && self.in_callback == 0 && !self.scopes.is_empty()
    }

    /// J105-PT94: the call as it is lowered without the row's `plain`.
    fn host_general_call(&mut self, c: &CallExpression<'_>, walked: bool, statement: bool) -> Py {
        let outer = self.rows.host_general.replace(c.span);
        self.generator_call_ok = walked;
        self.statement_call = statement;
        let call = self.call_inner(c);
        self.rows.host_general = outer;
        call
    }

    /// J105-PT94: the Python of `entry` on `object`: as it stands where the class is proven, else under the test
    /// `type(o) is <class>` (a subclass, a Proxy, any stand-in, `null` and `undefined` fail it) with `other`, what the
    /// read or the call was, in the other arm. Only the proven form claims what the row says of the value.
    fn host_read(
        &mut self,
        row: u32,
        entry: &Plain,
        object: Py,
        (args, mut tests): (&[String], Vec<String>),
        other: &dyn Fn(&str) -> String,
    ) -> Py {
        let proven = object.host == Some(row) && !object.top;
        let walrus = self.host_walrus();
        let mut o = object.at(ATOM);
        let mut bound = None;
        if !is_name(&o) && (!proven || !tests.is_empty()) {
            bound = Some(o);
            o = "_js_o".to_string();
        }
        if !proven || bound.is_some() {
            let class = self.host_class(row).unwrap_or_default();
            let value = match &bound {
                Some(code) if walrus => {
                    o = self.bound_item();
                    format!("{o} := {code}")
                }
                _ => o.clone(),
            };
            if walrus {
                bound = None;
            }
            tests.insert(0, format!("type({value}) is {class}"));
        }
        let mut plain = fill_plain(&entry.py, &o, args);
        if entry.args.is_some() && entry.py == format!("{{o}}.{}", entry.name) {
            plain = format!("{plain}({})", args.join(", "));
        } else if plain.contains(' ') {
            plain = format!("({plain})");
        }
        let plain = match entry.none {
            PlainNone::Never | PlainNone::Null => plain,
            PlainNone::EmptyString => format!("({plain} or \"\")"),
            PlainNone::Undefined if walrus => {
                let v = self.bound_item();
                format!("(_JS_UNDEFINED if ({v} := {plain}) is None else {v})")
            }
            PlainNone::Undefined => {
                format!("(lambda _js_p: _JS_UNDEFINED if _js_p is None else _js_p)({plain})")
            }
        };
        let value = match entry.is {
            PlainIs::Str => Fact::str_(),
            PlainIs::Bool => Fact::bool_(),
            PlainIs::Class(row) => Fact::host(row),
            PlainIs::List(of) => Fact {
                own: true,
                elem: of.map(|row| Box::new(Fact::host(row))),
                ..Fact::list()
            },
            PlainIs::Any | PlainIs::Walk(_) => Fact::default(),
        };
        let fact = match entry.none {
            _ if value.is_unknown() => value,
            PlainNone::Never | PlainNone::EmptyString => value,
            PlainNone::Undefined => Fact::or_undefined(value),
            PlainNone::Null => Fact {
                nn: Some(Box::new(value)),
                no_undef: true,
                ..Fact::default()
            },
        };
        let claimed = !tests.is_empty();
        let mut code = match claimed {
            true => format!("({plain} if {} else {})", all_true(&tests), other(&o)),
            false => plain,
        };
        if let Some(object) = bound {
            code = format!("(lambda _js_o: {code})({object})");
        }
        let mut read = Py::atom(code);
        if object.top {
            return read.with_fact(None);
        }
        if let PlainIs::Walk(of) | PlainIs::List(of) = entry.is {
            read.walks = matches!(entry.is, PlainIs::Walk(_));
            if !claimed {
                read.elem = of.map(|row| Box::new(Fact::host(row)));
            }
        }
        if claimed {
            read
        } else {
            read.with_fact(Some(&fact))
        }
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
        let receiver = self.member_object(object);
        let key = match (key, &c.expression) {
            (Some(e), _) => self.expr(e).code,
            (None, ChainElement::StaticMemberExpression(m)) => py_str(m.property.name.as_str()),
            (None, _) => unreachable!("a static member read"),
        };
        if let ChainElement::StaticMemberExpression(m) = &c.expression
            && !self.types.hosts.is_empty()
            && let HostOf::Row(row) = self.host_of(object)
            && let Some(entry) = self.host_entry(row, m.property.name.as_str(), false)
        {
            let other = |o: &str| format!("_js_opt_get({o}, {key})");
            return self.host_read(row, &entry, receiver, (&[], Vec::new()), &other);
        }
        self.opt_get(object, &receiver, &key)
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
                    if p.name == "process" && self.names_global("process")))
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
        let host = self.host_row(&adapter.py_name);
        Py {
            no_null: true,
            ..Py::atom(format!("{host}({key})"))
        }
    }
}

/// J105-PT94: what a value is said to be: an adapter row's class with `plain` members, none, or not known yet.
pub(super) enum HostOf {
    Row(u32),
    No,
    Unseen,
}

/// J105-PT94: every test in one condition; each runs where a later one binds a value (`:=`) the other arm reads.
fn all_true(tests: &[String]) -> String {
    if tests.iter().skip(1).any(|t| t.contains(":=")) {
        return format!("({})", tests.join(") & ("));
    }
    tests.join(" and ")
}

/// J105-PT94: an argument lowering twice changes nothing: names, literals and sums of them.
fn quiet_argument(e: &Expression<'_>) -> bool {
    match strip(e) {
        Expression::Identifier(_)
        | Expression::StringLiteral(_)
        | Expression::NumericLiteral(_) => true,
        Expression::BinaryExpression(b) if b.operator == BinaryOperator::Addition => {
            quiet_argument(&b.left) && quiet_argument(&b.right)
        }
        _ => false,
    }
}

/// J105-PT111: how tight the argument in the hole `{n}` of a row's template must bind: as it stands where the hole is
/// a whole argument, an index or an item (a template without the hole passes it as an argument).
fn hole_prec(py: &str, n: usize) -> u8 {
    let Some((before, after)) = py.split_once(&format!("{{{n}}}")) else {
        return 0;
    };
    let whole = before.ends_with(['(', '[']) || before.ends_with(", ");
    if whole && after.starts_with([')', ']', ',']) {
        0
    } else {
        ATOM
    }
}

/// J105-PT94: a row's template with its object and arguments (`host::plain_template` checked its holes).
fn fill_plain(py: &str, o: &str, args: &[String]) -> String {
    let mut out = String::new();
    let mut rest = py;
    while let Some((before, hole)) = rest.split_once('{') {
        let (name, after) = hole.split_once('}').unwrap_or((hole, ""));
        out.push_str(before);
        out.push_str(match name.parse::<usize>() {
            Ok(n) => args.get(n).map_or("_JS_UNDEFINED", String::as_str),
            Err(_) => o,
        });
        rest = after;
    }
    out.push_str(rest);
    out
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

/// J105-PT91: a name that holds a `_JsMatchArray` itself, `null` or `undefined` (`Fact::match_`, or what a
/// binding declared without a value and then given `exec`'s answer proves: `Fact::nn`).
fn match_or_nullish(object: &Py) -> bool {
    !object.top
        && is_name(&object.code)
        && (object.is_match || object.nn.as_ref().is_some_and(|f| f.match_ && !f.top))
}

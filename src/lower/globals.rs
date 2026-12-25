//! JS and Node globals: which names are globals and how a global is read (split out of `src/lower.rs` by J105-LS; no logic changed).

use super::*;

/// ADLC B3 (#27), F1: a global the lowering maps to a runtime helper or a builtin form. Python has
/// function scope, so a binding of one of these names in a nested block would leak into every
/// use of the global after the block; such a binding is refused where it is declared.
/// J105-NGX (NGR M1): `name` is a global J105-NG1 made mapped (the `scoped-globals` list: rows
/// `global.escape`, `global.unescape`, `global.self.value`, `global.global.value`,
/// `global.navigator.value`); a block binding of one compiled before NG1 and compiles again, unless the
/// module names the global outside the binding's scope.
pub(super) fn is_ng1_scoped_global(name: &str) -> bool {
    dictionary::active().is_listed(dictionary::NamesKind::ScopedGlobals, name)
}

pub(super) fn is_mapped_global(name: &str) -> bool {
    // J105-LM2c: the core dictionary's lists say which names (`reserved-globals`, `scoped-globals`), not its
    // rows: a core row of a global leaves a block free to bind the name, as it was before the row.
    let d = dictionary::active();
    d.is_reserved_global(name) || is_ng1_scoped_global(name) || is_host_row_global(name)
}

/// J105-LM2c: a row of a host file means the global `name` or a member of it.
fn is_host_row_global(name: &str) -> bool {
    use dictionary::Js;
    let d = dictionary::active();
    (d.is_global_row(name) || d.is_namespace(name))
        && d.meanings.iter().any(|row| {
            let core = dictionary::CORE_FILES.iter().any(|(f, _)| *f == row.file);
            !core
                && match &row.js {
                    Js::Global(global) => global == name,
                    Js::Static(ns, _) => ns.split('.').next() == Some(name),
                    _ => false,
                }
        })
}

/// J86-R finding 3 (J105-DX2: the core dictionary's `builtin-methods` lists, formerly
/// `JS_METHOD_NAMES`): every method a builtin prototype the subset can reach carries (String,
/// Array, Map, Set, RegExp, Number, Function, Object.prototype), whether or not `METHODS` can call
/// it. A member with one of these names, or a name a compiled or adapter class declares as a
/// method, is CALLABLE, and may only be named as the callee of a direct call: read as a value it is
/// a function in JS (`this` unbound on a later call, identical on every read) and something else in
/// Python (a fresh bound method, or `undefined`). crabpot has no type checker, so the name decides,
/// on every receiver: a refusal is the side that cannot be wrong. `length` and `size` are data, not
/// here.
pub(super) fn is_js_method_name(name: &str) -> bool {
    dictionary::active().is_builtin_method_name(name)
}

/// J105-DX2: `name` has an unguarded method row (the former `METHODS`).
pub(super) fn is_method_row(name: &str) -> bool {
    dictionary::active().method(name).is_some()
}

/// J103-U3: the runtime's `_JS_OBJECT_PROTO_NAMES` (J105-DX2: the core dictionary's
/// `object-prototype` list): the names a plain object inherits from `Object.prototype`.
pub(super) fn is_object_proto_name(name: &str) -> bool {
    dictionary::active().is_object_proto_name(name)
}

/// J105-LM1 (M01): `Number.<name>` has a row that means a number constant (not a function's value).
pub(super) fn is_number_constant(name: &str) -> bool {
    dictionary::active()
        .rows_of(&format!("Number.{name}"))
        .any(|row| {
            row.returns == Some(dictionary::Returns::Number)
                && row.guard.position() == Some(dictionary::Position::Value)
        })
}

/// J105-LM1 (M02): the global `name` is a constant (`undefined`, `NaN`, `Infinity`): its core value row answers
/// `undefined` or a number without a call.
pub(super) fn is_constant_global(name: &str) -> bool {
    use dictionary::{Emit, Position, Returns};
    dictionary::active().rows_of(name).any(|row| {
        row.file.starts_with("ecma/")
            && row.emit == Emit::Value
            && row.guard.position() == Some(Position::Value)
            && matches!(row.returns, Some(Returns::Undefined | Returns::Number))
    })
}

/// J105-LM1 (M05): the row of `js` (`<Builtin>.prototype`) answers an identity stand-in: it binds the
/// builtin's name.
fn is_stand_in(js: &str) -> bool {
    dictionary::active().rows_of(js).any(|row| {
        row.file.starts_with("ecma/")
            && row.returns == Some(dictionary::Returns::Proto)
            && !row.bind.is_empty()
    })
}

impl<'s> Lowerer<'s> {
    /// J105-SCX (MOR f13): `name` at `pos` is bound only by block declarations of the functions
    /// around it, none in reach (`scope_of`), by nothing at module level, and is no property of
    /// Node's `globalThis` (the `node-globals` list): an unresolvable reference.
    pub(super) fn undeclared_global(&self, name: &str, pos: u32) -> bool {
        self.is_scoped(name)
            && self.scope_of(name, pos).is_none()
            && !self.globals.contains_key(name)
            && !self.node_imports.contains_key(name)
            && !self.catch_params.iter().any(|(n, _)| n == name)
            && !self.renames.iter().any(|(n, _)| n == name)
            && self.self_name(name).is_none()
            && !dictionary::active().is_listed(dictionary::NamesKind::NodeGlobals, name)
    }

    /// A module-level name read as a value. J87: a module function read anywhere but as a direct
    /// callee needs its guarded entry; a frozen array read anywhere but a destructuring `for-of`
    /// escapes; a module value `const` carries what its initializer proved.
    pub(super) fn global_read(&mut self, name: &str, _span: Span, escapes: bool) -> Py {
        let py = self.globals[name].clone();
        if self.sigs.get(name).is_some_and(Sig::typed) {
            self.observed.wrapped.insert(name.to_string());
        }
        if self.sigs.contains_key(name) {
            self.observed.fn_values.insert(name.to_string());
        }
        if escapes && self.frozen.contains(name) {
            self.observed.escaped.insert(name.to_string());
        }
        let read = Py {
            pure: true,
            ..Py::atom(py)
        };
        self.with_binding_facts(name, read)
    }

    /// ADLC B3 (#27), R2.22; J105-LM5c: the global `name` itself is meant here, nothing the program
    /// binds: a local or parameter, a module name, an import (compiled, `node:`, adapter or
    /// namespace), a class, a `catch` parameter, or the own name of the function expression being
    /// lowered. Every reader that compares an identifier with a builtin's name asks this one test.
    pub(super) fn names_global(&self, name: &str) -> bool {
        !self.is_local(name)
            && !self.sigs.contains_key(name)
            && !self.classes.contains_key(name)
            && !self.namespaces.contains_key(name)
            && !self.node_imports.contains_key(name)
            && !self.catch_params.iter().any(|(n, _)| n == name)
            && !self.self_names.iter().any(|(n, _, _)| n == name)
    }

    /// J105-LM5c: `name` is a namespace import (`import * as fs`) nothing nearer shadows.
    pub(super) fn is_namespace(&self, name: &str) -> bool {
        !self.is_local(name)
            && self.namespaces.contains_key(name)
            && self.catch_param(name).is_none()
            && self.self_name(name).is_none()
    }

    /// `names_global`, by its older name.
    pub(super) fn is_host_global(&self, name: &str) -> bool {
        self.names_global(name)
    }

    /// J105-LMF4: `id` is `undefined`, the global, and the core's own row says what it is: a site may take it for the
    /// runtime's one value. With a host's row it is lowered as any other read, so the row answers or refuses.
    pub(super) fn is_undefined(&self, id: &IdentifierReference<'_>) -> bool {
        id.name == "undefined" && self.undefined_is_cores()
    }

    /// The name `undefined` is the global, and every row of it the core's own.
    pub(super) fn undefined_is_cores(&self) -> bool {
        self.names_global("undefined")
            && dictionary::active()
                .rows_of("undefined")
                .all(dictionary::Meaning::is_cores_own)
    }

    /// J105-LM5c: `e` is `null`, or `undefined` meaning the global.
    pub(super) fn is_nullish_literal(&self, e: &Expression<'_>) -> bool {
        match strip(e) {
            Expression::NullLiteral(_) => true,
            Expression::Identifier(id) => self.is_undefined(id),
            _ => false,
        }
    }

    /// J105-FM4 (FM1 spec 7.1): the builtin `name` names at `pos`: the unshadowed global itself when it
    /// has a value row, or the builtin a `const` alias of it was bound to (still unshadowed here).
    pub(super) fn builtin_named(&self, name: &str, pos: u32) -> Option<String> {
        if self.is_host_global(name) {
            return self.builtin_value(name).then(|| name.to_string());
        }
        // J105-LM5c: a nearer binding of the alias's own name (`const M = Map`) is not the alias.
        if self.catch_param(name).is_some() || self.self_name(name).is_some() {
            return None;
        }
        let binding = self.binding_at(name, pos)?;
        let builtin = match self.builtin_aliases.get(&binding) {
            Some(builtin) => builtin,
            None if !self.is_scoped(name) => self.module_builtin_inits.get(name)?,
            None => return None,
        };
        (self.is_host_global(builtin) && self.builtin_value(builtin)).then(|| builtin.clone())
    }

    /// The global `x instanceof name` tests: `name` itself, unshadowed, or the builtin a `const` alias of
    /// it stands for. J105-LM5 (M21): the `op:instanceof` rows say which globals have a meaning there.
    pub(super) fn instanceof_builtin(&self, id: &IdentifierReference<'_>) -> Option<String> {
        let name = id.name.as_str();
        self.builtin_alias(id)
            .or_else(|| self.is_host_global(name).then(|| name.to_string()))
    }

    /// J105-FM4: `<Builtin>.prototype` as a value, only ever compared by identity: a stand-in no
    /// value of the subset is (`Object.prototype` has its own arm). Reading through it is refused
    /// (`_js_get` of a stand-in), so it is written only where it is an operand of `===` / `!==`.
    /// J105-LM1 (M05): its row (`object.toml`), the one that binds the builtin's name.
    pub(super) fn builtin_prototype(&mut self, builtin: &str, span: Span) -> Option<Py> {
        if !self.proto_operand || !is_stand_in(&format!("{builtin}.prototype")) {
            return None;
        }
        let py = self.member_row(builtin, "prototype", span)?;
        Some(Py { pure: true, ..py })
    }

    /// J105-LM1: `<ns>.<name>` read as a value, written by its `position = "value"` row, for an arm
    /// of the lowering that has checked where the phrase stands (shadowing, host adapters).
    pub(super) fn member_row(&mut self, ns: &str, name: &str, span: Span) -> Option<Py> {
        self.value_row(rows::Phrase::Static(ns, name), span)
    }

    fn value_row(&mut self, phrase: rows::Phrase<'_>, span: Span) -> Option<Py> {
        let call = rows::RowCall {
            phrase,
            position: dictionary::Position::Value,
            receiver: None,
            args: &[],
            span,
            callee: None,
        };
        match self.pick(&call) {
            rows::Pick::Done(py) => Some(py),
            rows::Pick::Base(_) | rows::Pick::None => None,
        }
    }

    /// J105-LM1 (M02): the constant global `name` (`is_constant_global`) read as a value.
    pub(super) fn constant_global(&mut self, name: &str, span: Span) -> Option<Py> {
        if !is_constant_global(name) {
            return None;
        }
        self.value_row(rows::Phrase::Global(name), span)
    }

    /// `m` as a phrase of a builtin (`Ns.a`, `Ns.a.b`), `Ns` the name written or the builtin its `const`
    /// alias stands for: the name, whether it is such an alias, and the phrase.
    fn builtin_phrase<'e, 'a>(
        &self,
        m: &'e StaticMemberExpression<'a>,
    ) -> Option<(&'e IdentifierReference<'a>, bool, String)> {
        let (root, link) = match strip(&m.object) {
            Expression::Identifier(id) => (id, None),
            Expression::StaticMemberExpression(inner) => match strip(&inner.object) {
                Expression::Identifier(id) => (id, Some(inner.property.name.as_str())),
                _ => return None,
            },
            _ => return None,
        };
        let alias = self.builtin_alias(root);
        let ns = alias.as_deref().unwrap_or(root.name.as_str());
        let js = match link {
            Some(link) => format!("{ns}.{link}.{}", m.property.name),
            None => format!("{ns}.{}", m.property.name),
        };
        Some((root, alias.is_some(), js))
    }

    /// J105-LM1: `m` is a phrase only its own arm of `static_member` reads by its core row: a
    /// builtin's stand-in prototype (an operand of `===` only).
    pub(super) fn arm_row(&self, m: &StaticMemberExpression<'_>) -> bool {
        self.builtin_phrase(m)
            .is_some_and(|(_, _, js)| is_stand_in(&js))
    }

    /// J105-LM1b: `py`, what the row of `m` writes. Where `m` is a constant or a prototype read through a
    /// `const` alias (`const N = Number; N.NaN`), the row does not mention the alias, so the site reads
    /// it first: in its temporal dead zone it throws, as JS's read of `N` does.
    pub(super) fn read_through_alias(&mut self, m: &StaticMemberExpression<'_>, py: Py) -> Py {
        use dictionary::{Position, Returns};
        let Some((root, true, js)) = self.builtin_phrase(m) else {
            return py;
        };
        let named = js.matches('.').count() == 1;
        let constant = dictionary::active().rows_of(&js).any(|row| {
            row.guard.position() == Some(Position::Value)
                && (!named || matches!(row.returns, Some(Returns::Number | Returns::Proto)))
        });
        if py.code == "None" {
            return py;
        }
        // J105-LMF4: any other row (`N.isInteger` as a value) only where the alias may not be bound yet.
        if !constant {
            return self.alias_first(root, py);
        }
        let alias = self.resolve(root.name.as_str(), root.span).code;
        Py {
            code: format!("({alias}, {})[1]", py.code),
            prec: ATOM,
            pure: false,
            ..py
        }
    }

    /// J105-FM4: the builtin a `const` alias `id` (not the global itself) stands for.
    pub(super) fn builtin_alias(&self, id: &IdentifierReference<'_>) -> Option<String> {
        let name = id.name.as_str();
        if self.is_host_global(name) {
            return None;
        }
        self.builtin_named(name, id.span.start)
    }
}

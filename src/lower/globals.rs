//! JS and Node globals: which names are globals and how a global is read (split out of `src/lower.rs` by J105-LS; no logic changed).

use super::*;

/// ADLC B3 (#27), F1: a global the lowering maps to a runtime helper or a builtin form. Python has
/// function scope, so a binding of one of these names in a nested block would leak into every
/// use of the global after the block; such a binding is refused where it is declared.
/// J105-NGX (NGR M1): the globals J105-NG1 made mapped (rows `global.escape`, `global.unescape`,
/// `global.self.value`, `global.global.value`, `global.navigator.value`); a block binding of one compiled
/// before NG1 and compiles again, unless the module names the global outside the binding's scope.
pub(super) const NG1_SCOPED_GLOBALS: [&str; 5] =
    ["escape", "unescape", "self", "global", "navigator"];

pub(super) fn is_mapped_global(name: &str) -> bool {
    // J105-DX2: the global rows, the namespaces of the static rows and the `reserved-globals` list
    // of the core dictionary (`dictionary/ecma/global.toml`).
    let d = dictionary::active();
    d.is_global_row(name) || d.is_namespace(name) || d.is_reserved_global(name)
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

/// J105-LM1 (M02): the global `name` is a constant (`NaN`, `Infinity`): its core value row answers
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
    /// Node's `globalThis` (`NODE_GLOBALS`): an unresolvable reference.
    pub(super) fn undeclared_global(&self, name: &str, pos: u32) -> bool {
        self.is_scoped(name)
            && self.scope_of(name, pos).is_none()
            && !self.globals.contains_key(name)
            && !self.node_imports.contains_key(name)
            && !self.catch_params.iter().any(|(n, _)| n == name)
            && !self.renames.iter().any(|(n, _)| n == name)
            && NODE_GLOBALS.binary_search(&name).is_err()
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

    /// ADLC B3 (#27), R2.22: `name` is the host's own global, not a local, a module name, an
    /// import or a class of this program.
    pub(super) fn is_host_global(&self, name: &str) -> bool {
        !self.is_local(name)
            && !self.sigs.contains_key(name)
            && !self.classes.contains_key(name)
            && !self.namespaces.contains_key(name)
    }

    /// J105-FM4 (FM1 spec 7.1): the builtin `name` names here: the unshadowed global itself when it
    /// has a value row, or the builtin a `const` alias of it was bound to (still unshadowed here).
    pub(super) fn builtin_named(&self, name: &str) -> Option<String> {
        if self.is_host_global(name) {
            return self.builtin_value(name).then(|| name.to_string());
        }
        let key = self.var_key(name)?;
        let builtin = match self.builtin_aliases.get(&key) {
            Some(builtin) => builtin,
            None if !self.is_scoped(name) => self.module_builtin_inits.get(name)?,
            None => return None,
        };
        (self.is_host_global(builtin) && self.builtin_value(builtin)).then(|| builtin.clone())
    }

    /// J105-FM4 (FM1 spec 7.3): the builtin constructor `x instanceof name` tests, unshadowed (or
    /// through a `const` alias): one whose instances the subset makes, or `Object` / `Function`.
    pub(super) fn instanceof_builtin(&self, name: &str) -> Option<String> {
        let builtin = match self.builtin_alias(name) {
            Some(builtin) => builtin,
            None if self.is_host_global(name) => name.to_string(),
            None => return None,
        };
        matches!(
            builtin.as_str(),
            "Object"
                | "Function"
                | "String"
                | "Number"
                | "Boolean"
                | "Array"
                | "Date"
                | "Map"
                | "Set"
                | "ArrayBuffer"
                | "DataView"
                | "Uint8Array"
                | "Uint32Array"
        )
        .then_some(builtin)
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

    /// J105-LM1: `m` is a phrase only its own arm of `static_member` reads by its core row: a
    /// builtin's stand-in prototype (an operand of `===` only), and a number constant or a member of
    /// a prototype named through a `const` alias of the builtin (`const N = Number; N.NaN`), which
    /// keeps the refusal of the global read so.
    pub(super) fn arm_row(&self, m: &StaticMemberExpression<'_>) -> bool {
        use dictionary::{Position, Returns};
        let (root, link) = match strip(&m.object) {
            Expression::Identifier(id) => (id, None),
            Expression::StaticMemberExpression(inner) => match strip(&inner.object) {
                Expression::Identifier(id) => (id, Some(inner.property.name.as_str())),
                _ => return false,
            },
            _ => return false,
        };
        let alias = self.builtin_alias(root.name.as_str());
        let ns = alias.as_deref().unwrap_or(root.name.as_str());
        let js = match link {
            Some(link) => format!("{ns}.{link}.{}", m.property.name),
            None => format!("{ns}.{}", m.property.name),
        };
        is_stand_in(&js)
            || alias.is_some()
                && dictionary::active().rows_of(&js).any(|row| {
                    row.file.starts_with("ecma/")
                        && row.guard.position() == Some(Position::Value)
                        && (link.is_some()
                            || matches!(row.returns, Some(Returns::Number | Returns::Proto)))
                })
    }

    /// J105-FM4: the builtin a `const` alias `name` (not the global itself) stands for.
    pub(super) fn builtin_alias(&self, name: &str) -> Option<String> {
        if self.is_host_global(name) {
            return None;
        }
        self.builtin_named(name)
    }
}

/// J105-SCX (MOR f13): every identifier-named property of `globalThis` and its prototype chain in
/// an ES module of Node v26.13.0, sorted (recorded with `J105-SCX-scripts/harness/node_globals.mjs`).
/// A name here is never an unresolvable reference, so `typeof` of it is not answered statically.
const NODE_GLOBALS: &[&str] = &[
    "AbortController",
    "AbortSignal",
    "AggregateError",
    "Array",
    "ArrayBuffer",
    "AsyncDisposableStack",
    "Atomics",
    "BigInt",
    "BigInt64Array",
    "BigUint64Array",
    "Blob",
    "Boolean",
    "BroadcastChannel",
    "Buffer",
    "ByteLengthQueuingStrategy",
    "CloseEvent",
    "CompressionStream",
    "CountQueuingStrategy",
    "Crypto",
    "CryptoKey",
    "CustomEvent",
    "DOMException",
    "DataView",
    "Date",
    "DecompressionStream",
    "DisposableStack",
    "Error",
    "ErrorEvent",
    "EvalError",
    "Event",
    "EventTarget",
    "File",
    "FinalizationRegistry",
    "Float16Array",
    "Float32Array",
    "Float64Array",
    "FormData",
    "Function",
    "Headers",
    "Infinity",
    "Int16Array",
    "Int32Array",
    "Int8Array",
    "Intl",
    "Iterator",
    "JSON",
    "Map",
    "Math",
    "MessageChannel",
    "MessageEvent",
    "MessagePort",
    "NaN",
    "Navigator",
    "Number",
    "Object",
    "Performance",
    "PerformanceEntry",
    "PerformanceMark",
    "PerformanceMeasure",
    "PerformanceObserver",
    "PerformanceObserverEntryList",
    "PerformanceResourceTiming",
    "Promise",
    "Proxy",
    "QuotaExceededError",
    "RangeError",
    "ReadableByteStreamController",
    "ReadableStream",
    "ReadableStreamBYOBReader",
    "ReadableStreamBYOBRequest",
    "ReadableStreamDefaultController",
    "ReadableStreamDefaultReader",
    "ReferenceError",
    "Reflect",
    "RegExp",
    "Request",
    "Response",
    "Set",
    "SharedArrayBuffer",
    "Storage",
    "String",
    "SubtleCrypto",
    "SuppressedError",
    "Symbol",
    "SyntaxError",
    "Temporal",
    "TextDecoder",
    "TextDecoderStream",
    "TextEncoder",
    "TextEncoderStream",
    "TransformStream",
    "TransformStreamDefaultController",
    "TypeError",
    "URIError",
    "URL",
    "URLPattern",
    "URLSearchParams",
    "Uint16Array",
    "Uint32Array",
    "Uint8Array",
    "Uint8ClampedArray",
    "WeakMap",
    "WeakRef",
    "WeakSet",
    "WebAssembly",
    "WebSocket",
    "WritableStream",
    "WritableStreamDefaultController",
    "WritableStreamDefaultWriter",
    "__defineGetter__",
    "__defineSetter__",
    "__lookupGetter__",
    "__lookupSetter__",
    "__proto__",
    "atob",
    "btoa",
    "clearImmediate",
    "clearInterval",
    "clearTimeout",
    "console",
    "constructor",
    "crypto",
    "decodeURI",
    "decodeURIComponent",
    "encodeURI",
    "encodeURIComponent",
    "escape",
    "eval",
    "fetch",
    "global",
    "globalThis",
    "hasOwnProperty",
    "isFinite",
    "isNaN",
    "isPrototypeOf",
    "localStorage",
    "navigator",
    "parseFloat",
    "parseInt",
    "performance",
    "process",
    "propertyIsEnumerable",
    "queueMicrotask",
    "sessionStorage",
    "setImmediate",
    "setInterval",
    "setTimeout",
    "structuredClone",
    "toLocaleString",
    "toString",
    "undefined",
    "unescape",
    "valueOf",
];

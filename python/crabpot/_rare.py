# crabpot runtime submodule `_rare`: builtins few programs use: `.shift`, `.unshift`, `.concat`, `.fill`,

# `.trimStart` / `.trimEnd`, `.toExponential`, a collection's `.clear`, `Function.prototype.apply` / `bind`, the
# `arguments` object, `typeof` of a member read, `instanceof` a builtin, `atob` and `btoa`. Moved out of the core
# unchanged (owner ruling 2026-12-22 "core limit": core <= 455,000 B source); a program loads this file only when one of
# these helpers runs. Every name here is also a name of the core (`__all__`).
from .runtime import (  # noqa: F401
    _JsAggregateError,
    _JS_ABSENT, _JS_BUILTIN_VALUES, _JS_BYTES, _JsBuiltin, _Final, _mypyc_attr, _JS_ARRAY_METHODS, _JS_ARRAY_PROPS,
    _JS_FN_PROPS,
    _JS_FROZEN, _JS_GENERATOR_TYPE, _JS_GENERATOR_TYPES, _js_itertools, _JS_HOLEY_CLASS, _JS_HOLE_GROWTH_MAX, _JS_MAP_METHODS, _JS_NUMBER_METHODS,
    _JS_OBJECT_CLASS, _JS_OBJECT_PROTOTYPE, _JS_OBJECT_PROTO_NAMES, _js_b_hasattr, _js_b_next, _js_method_value,
    _JS_REGEXP_METHODS, _JS_SET_METHODS, _JS_STRING_METHODS, _JS_SYM_ITERATOR, _JS_SYM_MATCH, _JS_SYM_TO_STRING_TAG,
    _JS_UNDEFINED, _JS_PROXY_KINDS, _JS_VIEW_KINDS, _JS_WHITESPACE, _JsBigInt, _JsBound, _JsError, _JsHoleyArray,
    _JsLiveIter, _JsMap, _JsModuleNs, _JsNullProto, _JsObj, _JsProtoMethod, _JsPrototype, _JsProxyBase, _JsRegExp,
    _JsSet, _JsSymbol, _JsTimeBase, _JsTypeError, _JsViewBase, _JsWeakMap, _JsWeakSet, _js_array, _js_b_bytearray,
    _js_b_property, _js_b_sum, _js_base64, _js_builtin_kind, _js_call_loose, _js_call_member, _js_call_this,
    _js_chain_method, _js_class_names, _js_code_generation_disallowed, _js_code_units, _js_dispatch, _js_div,
    _js_double_out, _js_cat, _js_from_units, _js_lacks_surrogate, _js_functools, _js_frozen_array, _js_get, _js_helper,
    _js_importlib, _js_is_number, _js_is_primitive, _js_loosen, _js_m_add, _js_m_delete, _js_m_entries, _js_m_forEach,
    _js_m_get, _js_m_has, _js_m_keys, _js_m_set, _js_m_values, _js_math, _js_methods_of, _js_num, _js_outside,
    _js_own_method_call, _js_put, _js_shadowing, _js_slice_bound, _js_index_key, _js_is_async_fn,
    _js_own_property_names, _js_str, _js_string_receiver, _js_ta_get, _js_ta_put, _js_to_int32, _js_to_integer,
    _js_num_str, _js_to_number, _js_to_length, _js_math_arg, _js_to_string, _js_truthy, _js_typeof, _js_code, _js_is_fn, _JsIterable,
    _js_b_StopIteration, _js_catch, _js_for_of, _js_iterable, _js_module_getattr,
)

__all__ = [
    "_js_module_ns", "_js_update_with", "_js_logical_with", "_js_m_set1", "_js_clamp_index", "_js_m_substring",
    "_js_m_substr", "_js_callback", "_js_callback_member", "_js_random", "_js_clz32", "_js_member_fn", "_js_call_key",
    "_JS_COLLECTION_METHODS", "_js_sloppy_this", "_js_fn_apply", "_js_list_from_array_like", "_js_fn_bind",
    "_js_instanceof_builtin", "_JsInvalidCharacterError", "_JS_BASE64_VALUES", "_JS_BASE64_SPACE", "_js_atob",
    "_js_btoa", "_js_no_generator", "_js_weak_set_new", "_js_arguments_at", "_js_typeof_get",
    "_js_member_stand_in_methods", "_js_member_object_statics", "_js_member_object_values",
    "_js_member_object_static", "_js_member_tags", "_js_member_symbol", "_js_member_symbol_own", "_js_member_put",
    "_js_member_symbol_put", "_js_member_object_tag", "_js_member_array_method", "_JS_XP_ARRAY_METHODS",
    "_JsXpArrayMethod", "_js_member_stand_in", "_js_member_extra", "_js_member_null", "_js_member_by",
    "_js_member_arity", "_js_member_missing", "_js_member_user", "_js_typeof_opt_get", "_js_m_fill",
    "_js_m_trimStart", "_js_m_trimEnd", "_js_m_unshift", "_js_m_concat", "_js_concat_holey", "_js_m_shift",
    "_js_m_clear", "_js_m_toExponential", "_js_m_valueOf", "_js_ta_set", "_js_ta_update", "_js_fdiv", "_js_xp_grow",
    "_js_xp_in", "_js_xp_parsed", "_JS_XP_RESERVED", "_js_xp_props", "_js_xp_put", "_js_xp_own", "_js_xp_own_names",
    "_js_code_fn", "_js_code_ctor", "_JS_CODE_FUNCTION", "_JS_CODE_EVAL", "_JS_FILE", "_js_error_file",
    "_js_error_static", "_js_error_is", "_js_error_capture", "_js_error_side", "_js_gen_none", "_js_gen_over",
    "_js_gen_obj", "_js_gen_return", "_js_gen_raw", "_js_gen_pass", "_js_gen_all", "_js_gen_value", "_js_gen_walk",
    "_js_gen_instance", "_js_gen_loop", "_js_ns_absent",
]


def _js_module_ns(module, entries):
    """The namespace object of the compiled `module` (`import * as ns`), made once from
    `entries` and kept on the module, so that every importer reads the same object, as Node's."""
    ns = module.__dict__.get("_js_ns_object")
    if ns is None:
        ns = module._js_ns_object = _JsModuleNs(entries)
    return ns


def _js_update_with(obj, key, combine):
    """`obj[key] op= v` used as a value where the lowering cannot hold a temporary (a
    callback, a lambda): the member read once, `combine(current)` (which evaluates `v` after the
    read), written with `_js_put`; the answer is the value assigned."""
    value = combine(_js_get(obj, key))
    _js_put(obj, key, value)
    return value


def _js_logical_with(obj, key, op, right):
    """`obj[key] ??= v` / `||=` / `&&=` used as a value where the lowering cannot hold a
    temporary: the member read once; `right()` evaluated and written only where JS writes (not
    nullish / falsy / truthy); the answer is the value assigned or the member kept."""
    current = _js_get(obj, key)
    if op == "??":
        writes = current is None or current is _JS_UNDEFINED
    elif op == "||":
        writes = not _js_truthy(current)
    else:
        writes = _js_truthy(current)
    if not writes:
        return current
    value = right()
    _js_put(obj, key, value)
    return value


def _js_m_set1(receiver, key):
    """`x.set(key)`, one argument (row `method.set.one`): a URLSearchParams
    (`_url`) throws Node's ERR_MISSING_ARGS; anything else is `x.set(key, undefined)`."""
    if isinstance(receiver, _JsViewBase) and receiver._js_params:
        return receiver._js_method("set")(key)
    if isinstance(receiver, (_JsMap, _JsWeakMap, _JsViewBase)):
        return _js_m_set(receiver, key, _JS_UNDEFINED)
    return _js_chain_method(receiver, "set", (key,))


def _js_clamp_index(value, length):
    """ToIntegerOrInfinity of `value` (missing or NaN is 0) clamped into 0..`length`: the position
    `substring`, `substr`'s length and `charAt` read."""
    if type(value) is not int:
        value = _js_to_integer(value)
    return 0 if value < 0 else length if value > length else value


def _js_m_substring(receiver, start=_JS_UNDEFINED, end=_JS_UNDEFINED):
    """`s.substring(start, end)`: both bounds ToIntegerOrInfinity (NaN is 0), clamped
    into 0..length, and the smaller one is the start, so `substring(3, 1)` is `substring(1, 3)`
    and a negative bound is 0 (not counted from the end, unlike `slice`). Positions are UTF-16
    code units: an astral character can be cut between its two."""
    text = _js_string_receiver("substring", receiver)
    ascii_ = text.isascii()
    units = text if ascii_ else _js_code_units(text)
    length = len(units)
    first = _js_clamp_index(start, length)
    last = length if end is _JS_UNDEFINED else _js_clamp_index(end, length)
    if first > last:
        first, last = last, first
    return units[first:last] if ascii_ else _js_from_units(units[first:last])


def _js_m_substr(receiver, start=_JS_UNDEFINED, length=_JS_UNDEFINED):
    """`s.substr(start, length)` (Annex B): a negative start counts from the end
    (clamped to 0), the length is ToIntegerOrInfinity clamped into 0..(size - start) and a
    missing one reads to the end; a length of 0 or less is the empty string. Positions are UTF-16
    code units."""
    text = _js_string_receiver("substr", receiver)
    ascii_ = text.isascii()
    units = text if ascii_ else _js_code_units(text)
    size = len(units)
    begin = start if type(start) is int else _js_to_integer(start)
    begin = max(size + begin, 0) if begin < 0 else min(begin, size)
    count = size if length is _JS_UNDEFINED else _js_clamp_index(length, size)
    cut = units[begin : min(begin + count, size)]
    return cut if ascii_ else _js_from_units(cut)


def _js_callback(function):
    """A function value handed to a builtin that calls back (`xs.map(f)`): cut
    to the arguments it declares (`_js_loosen`). A non-function (or a class) is a loud stop."""
    if isinstance(function, type):
        return _js_functools.partial(_js_module_getattr("_js_cls_no_new"), function)
    if not callable(function):
        raise TypeError("crabpot: a callback that is not a function is outside the subset")
    return _js_loosen(function, 3)


def _js_callback_member(function, undefined_ok):
    """A member's value handed to a builtin that calls back (`keys.sort(o.sort)`):
    as `_js_callback`; `undefined` in a comparator slot (`undefined_ok`) is the default order."""
    if undefined_ok and function is _JS_UNDEFINED:
        return function
    return _js_callback(function)


def _js_random():
    """`Math.random()`: a double in [0, 1), a fresh one on every call (Python's
    Mersenne Twister, seeded from the system as V8's generator is). Nondeterministic: a proof
    compares properties, not values."""
    return _js_double_out(_js_importlib.import_module("random").random())


def _js_clz32(value):
    """`Math.clz32`: the leading zero bits of ToUint32 of the argument (NaN and the
    infinities are 0, so 32; a BigInt is a TypeError)."""
    return 32 - (_js_to_int32(value) & 0xFFFFFFFF).bit_length()


def _js_member_fn(obj, key):
    """`obj.key` as the callee of `.call(...)` / `.apply(...)`: the value read, or for a
    builtin method of a builtin value (read in JS before any argument runs) a `_JsProtoMethod`."""
    try:
        return _js_get(obj, key)
    except TypeError as refusal:
        kind = _js_builtin_kind(obj)
        if kind is None or not str(refusal).startswith("crabpot: reading the method "):
            raise
        return _JsProtoMethod(kind, key)


def _js_call_key(receiver, key, text, count=-1):
    """Function model 6.1: the function of `receiver['key'](...)`: a compiled instance's
    method, a Map/Set/WeakMap/WeakSet builtin method, else `_js_call_member`'s."""
    if isinstance(receiver, _JS_OBJECT_CLASS) and key in _js_class_names(
        type(receiver), "_js_own_methods"
    ):
        method = (
            _js_shadowing(receiver, key) if key in receiver.__dict__ else getattr(receiver, key)
        )
        return lambda *args: _js_call_loose(method, args)
    if isinstance(receiver, (_JsMap, _JsSet, _JsWeakMap, _JsWeakSet)):
        builtin = _JS_COLLECTION_METHODS.get(key)
        if builtin is not None:
            return lambda *args: _js_dispatch(receiver, key, builtin(), *args)
    if type(receiver) is str and key in ("toLowerCase", "toUpperCase", "trim", "trimEnd", "trimStart"):
        # `chr[methodName]()` (lodash's `createCaseFirst`): a string method that reads no argument,
        # called by its call row's helper; any argument is ignored, as JS ignores it.
        helper = _js_helper("_js_m_" + key)
        return lambda *_args: helper(receiver)
    return _js_call_member(receiver, key, text, count)


# Each read when called (the helpers are defined further down the module).
_JS_COLLECTION_METHODS = {
    "get": lambda: _js_m_get,
    "set": lambda: _js_m_set,
    "has": lambda: _js_m_has,
    "delete": lambda: _js_m_delete,
    "add": lambda: _js_m_add,
    "clear": lambda: _js_m_clear,
    "forEach": lambda: _js_m_forEach,
    "keys": lambda: _js_m_keys,
    "values": lambda: _js_m_values,
    "entries": lambda: _js_m_entries,
}


def _js_sloppy_this(this):
    """`this` in a sloppy-mode function; Node's `globalThis` or boxed primitive is a loud stop."""
    if this is None or this is _JS_UNDEFINED or isinstance(this, (str, int, float, _JsBigInt, _JsSymbol)):
        raise TypeError("crabpot: `this` of a sloppy-mode function called without an object receiver is outside the subset")
    return this


def _js_fn_apply(fn, text, this=_JS_ABSENT, items=_JS_ABSENT, *rest):
    """Function model 3.2, 9.4: `fn.apply(this, items)`, the arguments
    CreateListFromArrayLike(items) (none for nullish, a hole `undefined`, an array-like's indices
    below `length`); a primitive is V8's TypeError."""
    if _js_typeof(fn) != "function":
        # The program's own `apply` takes the arguments passed and no other.
        return _js_call_member(fn, "apply", text)(*[arg for arg in (this, items, *rest) if arg is not _JS_ABSENT])
    if items is _JS_ABSENT:
        items = _JS_UNDEFINED
        if this is _JS_ABSENT:
            this = _JS_UNDEFINED
    return _js_call_this(fn, this, _js_list_from_array_like(items))


def _js_list_from_array_like(items):
    if items is None or items is _JS_UNDEFINED:
        return []
    if type(items) is list:
        return items
    if isinstance(items, list):
        return [_js_get(items, i) for i in range(len(items))]
    if type(items) is dict or type(items) is _JsObj:
        length = _js_to_length(_js_get(items, "length"))
        if length > 1 << 24:
            raise TypeError("crabpot: .apply with more than 2**24 arguments is outside the subset")
        return [_js_get(items, i) for i in range(length)]
    if _js_is_primitive(items):
        raise _JsTypeError("CreateListFromArrayLike called on non-object")
    raise TypeError("crabpot: .apply with arguments that are not an array is outside the subset")


def _js_fn_bind(fn, text, *args):
    """Function model 3.2, 5.1: `fn.bind(this, ...partials)`: a new bound function (`bound <name>`,
    `length` less the partial arguments); its `this` wins over any later one."""
    if _js_typeof(fn) != "function":
        return _js_call_member(fn, "bind", text)(*args)
    if isinstance(fn, type):
        raise TypeError("crabpot: binding a class is outside the subset")
    return _JsBound(fn, args[0] if args else _JS_UNDEFINED, args[1:])


def _js_instanceof_builtin(value, name) -> bool:
    """Function model 7.3: `value instanceof <name>`, `name` an unshadowed builtin
    constructor. A primitive is no instance; `Object` is every object whose prototype chain ends at
    `Object.prototype`, not at null; `Function` every function."""
    if name == "Object":
        end = value
        while type(end) is _JsObj:
            end = end._js_proto
        kind = type(end)
        if kind is dict or kind is list or end is _JS_OBJECT_PROTOTYPE:
            return value is not _JS_OBJECT_PROTOTYPE
        if isinstance(end, _JsProxyBase):
            return _js_helper("_js_ob_chain_ends_at_object")(end)
        return not (_js_is_primitive(end) or kind is _JsSymbol or kind is _JsNullProto)
    if name == "Function" and type(value) not in _JS_PROXY_KINDS:
        return _js_typeof(value) == "function"
    if _js_is_primitive(value) or type(value) is _JsSymbol:
        return False
    if isinstance(value, _JS_BYTES):
        # A Buffer a host handed over.
        return name == "Uint8Array"
    if isinstance(value, _JsViewBase):
        # A subclass's instance is its base's too (a Buffer is a
        # Uint8Array, as Node's `Buffer extends Uint8Array`).
        return any(_JS_VIEW_KINDS.get(c.__name__) == name for c in type(value).__mro__)
    kind = _js_builtin_kind(value)
    if kind is None and isinstance(value, _JsProxyBase):
        return value._px_instance(_js_functools.partial(_js_instanceof_builtin, name=name), name)
    if kind is None and getattr(type(value), "_js_unwrap", None) is not None:
        # A wrapper (object model 5.6) is an instance of its primitive's builtin.
        inner = value._js_unwrap()
        kind = "BigInt" if type(inner) is _JsBigInt else _js_builtin_kind(inner)
    return kind == name


class _JsInvalidCharacterError(_JsError):
    """The `DOMException` `atob` and `btoa` throw: `name` is `InvalidCharacterError`, its
    constructor `DOMException`, `code` 5. It is no other DOMException: only these two functions
    make one."""

    _js_name = "DOMException"
    _js_own = frozenset({"code"})
    name = "InvalidCharacterError"
    code = 5


_JS_BASE64_VALUES: _Final = {
    char: index
    for index, char in enumerate(
        "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/"
    )
}


_JS_BASE64_SPACE: _Final = " \t\n\f\r"


def _js_atob(data):
    """`atob(data)`: ToString of the argument, ASCII whitespace (space, tab, LF, FF, CR) dropped, then
    forgiving-base64 as Node answers it (24,000 random inputs checked against Node 26.13.0): a
    character outside the alphabet, `=` before the end or more than two `=` is `Invalid character`;
    a count of 1 mod 4 once the `=` are left out has its own message; `=` with a total count that is
    not a multiple of four is `Invalid character`. The answer is a string of the decoded bytes, one
    character each; bits left over in the last group are dropped."""
    text = _js_str(data)
    count = equals = 0
    for char in text:
        if char in _JS_BASE64_SPACE:
            continue
        count += 1
        if char == "=":
            equals += 1
            if equals > 2:
                raise _JsInvalidCharacterError("Invalid character")
        elif equals or char not in _JS_BASE64_VALUES:
            raise _JsInvalidCharacterError("Invalid character")
    if (count - equals) % 4 == 1:
        raise _JsInvalidCharacterError("The string to be decoded is not correctly encoded.")
    if equals and count % 4:
        raise _JsInvalidCharacterError("Invalid character")
    out = []
    bits = held = 0
    for char in text:
        value = _JS_BASE64_VALUES.get(char)
        if value is None:
            continue
        held = (held << 6) | value
        bits += 6
        if bits >= 8:
            bits -= 8
            out.append(chr((held >> bits) & 255))
            held &= (1 << bits) - 1
    return "".join(out)


def _js_btoa(data):
    """`btoa(data)`: ToString of the argument, every character within U+0000 to U+00FF (any other,
    an astral one and a lone surrogate included, is an `InvalidCharacterError`), then the base64
    of those bytes."""
    text = _js_str(data)
    if not text.isascii() and max(text) > "\xff":
        raise _JsInvalidCharacterError("Invalid character")
    return _js_base64.b64encode(text.encode("latin-1")).decode("ascii")


def _js_no_generator(value, text):
    """The value of a call `x.m(...)`, `m` a name some compiled class declares a
    generator method for, used anywhere but as a for-of's iterable or an array spread: a generator
    is held as `_js_gen_obj` (GY1), any other value (a Map's `entries()`) is answered as it is."""
    return _js_gen_obj(value) if isinstance(value, _JS_GENERATOR_TYPES) else value


def _js_weak_set_new(items=_JS_UNDEFINED):
    """`new WeakSet(iterable)`: each item added (`Invalid value used in weak set` for a value that cannot be held
    weakly, as `add` throws); `null` and `undefined` give an empty set; a value that does not iterate is V8's
    TypeError. Through the constructor (any iterable)."""
    return _JsWeakSet(items)


def _js_arguments_at(args, key):
    """Function model 5.5: `arguments[key]`: an index in range is that argument, any
    other number `undefined`, a canonical index string the index; any other key a loud stop."""
    if type(key) is _JsBigInt or type(key) is str and key[:1].isdigit():
        key = _js_index_key(key)
        if key is None:
            return _JS_UNDEFINED
    if isinstance(key, bool) or not isinstance(key, (int, float)):
        raise TypeError("crabpot: reading arguments[key] with a key that is not an index is outside the subset")
    if key == int(key) and 0 <= key < len(args):
        return args[int(key)]
    return _JS_UNDEFINED


def _js_typeof_get(obj, key):
    """`typeof obj.key`, `key` a method name somewhere: a compiled class's, builtin
    prototype's or `Object.prototype` method is `function` (found without reading it); an own
    property is its value's type."""
    if type(key) is str:
        if isinstance(obj, _JS_OBJECT_CLASS):
            own = obj.__dict__
            if not (key in own and (key[:1] != "_" or key in _js_class_names(type(obj), "_js_own"))):
                if key in _js_class_names(type(obj), "_js_own_methods") and not isinstance(
                    getattr(type(obj), key), _js_b_property
                ):
                    return "function"
        elif type(obj) is dict:
            if key not in obj and key in _JS_OBJECT_PROTO_NAMES:
                return "function"
        elif isinstance(obj, str):
            if key in _JS_STRING_METHODS:
                return "function"
        elif isinstance(obj, list):
            if key in _JS_ARRAY_METHODS:
                return "function"
        elif type(obj) is _JsPrototype and key in _js_member_stand_in_methods.get(obj.name, ()):
            # A method of a builtin's prototype stand-in.
            return "function"
        elif obj is not None and obj is not _JS_UNDEFINED and key in _js_methods_of(obj):
            if not isinstance(obj, dict):
                return "function"
    return _js_typeof(_js_get(obj, key))


# The methods each builtin prototype stand-in has (Node finds every one).
_js_member_stand_in_methods: _Final = {
    "Array.prototype": _JS_ARRAY_METHODS,
    "String.prototype": _JS_STRING_METHODS,
    "Number.prototype": _JS_NUMBER_METHODS,
    "Boolean.prototype": _JS_OBJECT_PROTO_NAMES,
    "Map.prototype": _JS_MAP_METHODS,
    "Set.prototype": _JS_SET_METHODS,
    "RegExp.prototype": _JS_REGEXP_METHODS,
}


# `Object`'s statics a value read reaches past the core's table (`var O = pass(Object);
# O.seal(o)`, lodash-es style): (Node v26.13.0's `name` and `length`, the static call row's helper, the most arguments
# it reads). `Object.groupBy` has no row: it stays loud.
_js_member_object_statics: _Final = {
    "getOwnPropertyNames": (1, "_js_ob_get_own_property_names", 1),
    "getOwnPropertyDescriptor": (2, "_js_ob_get_own_property_descriptor", 2),
    "getOwnPropertyDescriptors": (1, "_js_ob_get_own_property_descriptors", 1),
    "setPrototypeOf": (2, "_js_ob_set_prototype_of", 2),
    "defineProperties": (2, "_js_ob_define_properties", 2),
    "seal": (1, "_js_ob_seal", 1),
    "isSealed": (1, "_js_ob_is_sealed", 1),
    "isExtensible": (1, "_js_ob_is_extensible", 1),
    "preventExtensions": (1, "_js_ob_prevent_extensions", 1),
}
# Each static's one value object (`===` holds between every route that reads it), made at its first read.
_js_member_object_values: _Final = {}


def _js_member_object_static(key):
    """`Object.<key>` read through the `Object` value for a static the core's `_JS_BUILTIN_TABLE` does not list: the
    static as a `_JsBuiltin` that runs its call row's helper (one object per static); any other key stops loudly."""
    value = _js_member_object_values.get(key) if type(key) is str else None
    if value is None:
        entry = _js_member_object_statics.get(key) if type(key) is str else None
        if entry is None:
            raise TypeError(f"crabpot: reading {_js_str(key)!r} of the builtin Object is outside the subset")
        length, helper, most = entry
        value = _js_member_object_values[key] = _JsBuiltin(key, length, helper, most, most)
    return value


# The builtins whose instances own no symbol key and inherit a `@@toStringTag` no write changes
# (Node v26.13.0's tag), by runtime class.
_js_member_tags: _Final = {
    "_JsBinArrayBuffer": "ArrayBuffer",
    "_JsBinDataView": "DataView",
    "_JsBinUint8Array": "Uint8Array",
    "_JsBinUint32Array": "Uint32Array",
    "_JsBinBuffer": "Uint8Array",
    "_JsMap": "Map",
    "_JsSet": "Set",
    "_JsWeakMap": "WeakMap",
    "_JsWeakSet": "WeakSet",
    "_JsPromise": "Promise",
}


def _js_member_symbol(obj, key):
    """`_js_ob_builtin_symbol` of a binary value, a promise or another `_JsViewBase` (the same answers):
    a value with a tag inherits that and no other well-known symbol, but a typed array's `@@iterator` and Node's own
    `Symbol.for("nodejs....")` keys, which are not modelled (`None`), as is any well-known key of a value with no tag;
    none holds a symbol the program made (date-fns' `constructFromSymbol in date`)."""
    tag = _js_member_tags.get(type(obj).__name__)
    if key is _JS_SYM_TO_STRING_TAG:
        return tag
    name = str(key.description)
    if name.startswith("nodejs.") or name.startswith("Symbol.") and (
        tag is None or key is _JS_SYM_ITERATOR and tag.endswith("Array")
    ):
        return None
    return False if tag is not None or isinstance(obj, _JsViewBase) else None


def _js_member_symbol_own(obj, listed=False):
    """The own symbol keys of `obj`, which has no side record: none, for the values the subset
    writes no symbol on; a function's; any other value stops loudly."""
    if type(obj) is _JsBound or _js_is_fn(obj):
        return _js_helper("_js_ob_own_keys")(_JS_FN_PROPS.get(obj, {}), False, True, listed)
    if (
        isinstance(obj, (dict, list, str, bool, int, float, _JsBigInt, _JsSymbol, _JS_OBJECT_CLASS, _JsTimeBase))
        or type(obj).__name__ in _js_member_tags
    ):
        return []
    raise TypeError(f"crabpot: the own symbols of a {type(obj).__name__} are outside the subset")


def _js_member_put(obj, key, value):
    """`obj[key] = value` on a class instance, `key` a name its class does not list that `Object.prototype`
    holds (loud) or that starts with `_`: a property its side record names (`_js_ob_hidden`)."""
    if key in _JS_OBJECT_PROTO_NAMES or _js_helper("_js_ob_hidden")(obj, key) is None:
        raise TypeError(f"crabpot: assigning {key!r} on an instance is outside the subset")
    _js_helper("_js_ob_side")(obj)
    _js_helper("_js_ob_put")(obj, key, value)


def _js_member_symbol_put(obj, key, value):
    """A strict `obj[key] = value`, `key` a symbol: V8's error for an inherited `@@toStringTag` (a getter of
    `%TypedArray%.prototype`, else a read-only property); a function's own; any other is outside the subset."""
    if type(obj) is _JsBound or _js_is_fn(obj):
        return _js_helper("_js_ob_fn_put")(obj, key, value)
    tag = _js_member_tags.get(type(obj).__name__)
    if tag is None or key is not _JS_SYM_TO_STRING_TAG:
        raise TypeError("crabpot: a symbol-keyed write on this value is outside the subset")
    if tag.endswith("Array"):
        raise _JsTypeError("Cannot set property Symbol(Symbol.toStringTag) of [object Object] which has only a getter")
    raise _JsTypeError(f"Cannot assign to read only property 'Symbol(Symbol.toStringTag)' of object '#<{tag}>'")


def _js_member_object_tag(value):
    """`Object.prototype.toString`'s tag of a value the core does not tag itself."""
    tag = _js_member_tags.get(type(value).__name__)
    if tag is None:
        raise TypeError(f"crabpot: Object.prototype.toString of a {type(value).__name__} is outside the subset")
    return tag


def _js_member_array_method(key):
    """`xs[key]`, `key` a name an array inherits: `Array.prototype`'s method, or `Object.prototype`'s member."""
    if key == "constructor":
        return _JS_BUILTIN_VALUES["Array"]
    if key in _JS_OBJECT_PROTO_NAMES:
        raise _js_method_value(key)
    return _js_helper("_js_ob_array_method")(key)


# `Array.prototype.splice` / `[].slice` read as a value (`var splice = arrayProto.splice; splice.call(xs, i, 1)`):
# name -> (its dictionary row's helper, Node's `length`, the most arguments the helper reads).
_JS_XP_ARRAY_METHODS: _Final = {
    "slice": ("_js_m_slice", 2, 2),
    "splice": ("_js_m_splice", 2, None),
    "push": ("_js_m_push", 1, None),
}


@_mypyc_attr(native_class=False)
class _JsXpArrayMethod:
    """A method of `Array.prototype` as a value: one object per method (`===` holds), `typeof` "function",
    Node's `name` and `length`; called with `this` an array (`.call` / `.apply`, `_JS_THIS_FNS`) it is that
    method of the array. Any other `this` (a string, an array-like object, none) and `splice` with no
    argument are loud stops: Node answers them by the generic algorithm, which the subset does not model."""

    __slots__ = ("_js_key",)

    def __init__(self, key):
        self._js_key = key

    def __hash__(self):
        return id(self)

    def __eq__(self, other):
        return self is other

    def __call__(self, *args, _js_this=_JS_UNDEFINED):
        key = self._js_key
        if isinstance(_js_this, _JsProxyBase):
            return _js_helper("_js_px_apply")(_js_this, key, args)
        helper, _length, most = _JS_XP_ARRAY_METHODS.get(key, (None, 0, 0))
        if not helper or not isinstance(_js_this, list) or (key == "splice" and not args):
            raise TypeError(
                f"crabpot: calling Array.prototype.{key} with this receiver through its value is outside the subset"
            )
        if most is not None and len(args) > most:
            args = args[:most]
        return _js_helper(helper)(_js_this, *args)

    def _js_face(self, key):
        return self._js_key if key == "name" else _JS_XP_ARRAY_METHODS[self._js_key][1]


def _js_member_stand_in(proto, key):
    """`p.key` of a builtin's prototype stand-in (`Object.getPrototypeOf([])`,
    `=== Array.prototype`): `Array.prototype`'s methods that are values (`slice`, `splice`, `push`)
    are the very values `Array.prototype.m` reads as; `Array.prototype.length` and `String.prototype.length`
    are 0. A key Node finds there (any other method,
    `constructor`, `length`, a symbol) stops loudly; any other key is `undefined`, as in Node. A
    stand-in whose members are not listed stops for every key."""
    methods = _js_member_stand_in_methods.get(proto.name)
    if proto.name == "Array.prototype" and key in ("slice", "splice", "push"):
        return _js_helper("_js_ob_array_method")(key)
    if key == "length" and proto.name in ("Array.prototype", "String.prototype"):
        return 0
    if key == "constructor" and proto.name[:-10] in _JS_BUILTIN_VALUES:
        return _JS_BUILTIN_VALUES[proto.name[:-10]]
    if methods is None or not isinstance(key, str) or key in methods or key in ("constructor", "length"):
        raise TypeError(f"crabpot: reading {_js_str(key)!r} of {proto.name} is outside the subset")
    return _JS_UNDEFINED


def _js_member_extra(receiver, key, text, count, most):
    """`receiver.key(...)` with more arguments than any builtin row of `key` takes, on a
    receiver nothing proves: a string, array, number, regular expression, Map or Set runs its builtin method
    (`_js_m_<key>`, as the call that fits the row does) with the first `most` arguments, which is all a builtin
    method reads (JS ignores the rest); anything else is the property's value, called with JS's arity rule
    (`_js_call_member`: an imported function's expando, `picomatch.test(s, re)`)."""
    if type(receiver) is not bool and isinstance(receiver, (str, list, int, float, _JsRegExp, _JsMap, _JsSet)):
        method = _js_helper("_js_m_" + key)
        return lambda *args: method(receiver, *args[:most])
    return _js_call_member(receiver, key, text, count)


def _js_member_null(obj, key, verb="read", doing="reading"):
    """V8's TypeError for `null[key]`, `undefined[key]` or a write to one, `key` an object: named with none of its
    code run: `#<Ctor>` where its `toString` is `Object.prototype`'s, else not at all."""
    text = f"Cannot {verb} properties of {_js_str(obj)}"
    odd = isinstance(key, (_JsError, _JsProxyBase))
    if not odd and isinstance(key, _JS_OBJECT_CLASS) and "toString" in _js_class_names(type(key), "_js_own"):
        return _JsTypeError(text)
    if not odd and (isinstance(key, list) or _js_member_user(key, "toString") is not None):
        return _JsTypeError(text)
    if not odd and (
        type(key) is dict or type(key) is _JsObj and key._js_proto is not None or isinstance(key, _JS_OBJECT_CLASS)
    ) and _js_get(key, _JS_SYM_TO_STRING_TAG) is _JS_UNDEFINED:
        key = _js_helper("_js_ob_ctor_text")(key)
    elif not isinstance(key, _JsProxyBase) and (callable(key) or isinstance(key, _JsError)):
        key = _js_str(key)
    else:
        raise TypeError(f"crabpot: the text of a {type(key).__name__} as a key is outside the subset")
    return _JsTypeError(f"{text} ({doing} '{key}')")


def _js_member_by(name, text, pattern, *more):
    """`text.<name>(pattern, ...)` (`split`, `match`, `matchAll`, `replace`, `replaceAll`, `search`) for a
    `pattern` that is no string, RegExp or `undefined`: an object's own or inherited symbol method (`Symbol.split`, ...)
    called with `this` = `pattern` and the string, else the method with ToString(pattern). `matchAll` and `replaceAll`
    read IsRegExp first."""
    if not _js_is_primitive(pattern) and type(pattern) is not _JsSymbol:
        if name[-3:] == "All" and _js_truthy(_js_get(pattern, _JS_SYM_MATCH)):
            raise TypeError("crabpot: an object with Symbol.match as a pattern is outside the subset")
        symbol = "replace" if name == "replaceAll" else name
        fn = _js_get(pattern, _js_helper("_JS_OB_WELL_KNOWN")[symbol])
        if fn is not None and fn is not _JS_UNDEFINED:
            if not callable(fn) or isinstance(fn, type):
                raise TypeError(f"crabpot: a Symbol.{symbol} that is no function is outside the subset")
            return _js_call_this(fn, pattern, (text, *more))
    return _js_helper("_js_split_limit" if name == "split" else "_js_m_" + name)(text, _js_to_string(pattern), *more)


def _js_member_arity(builtin):
    """How many arguments after the receiver the helper `builtin` takes; a
    helper with a rest parameter, or one whose parameters Python does not show, takes them all."""
    code = getattr(builtin, "__code__", None)
    if code is not None:
        return 1 << 30 if code.co_flags & 4 else max(code.co_argcount - 1, 0)
    try:
        import inspect

        params = list(inspect.signature(builtin).parameters.values())
    except (TypeError, ValueError):
        return 1 << 30
    if any(p.kind is p.VAR_POSITIONAL for p in params):
        return 1 << 30
    positional = (inspect.Parameter.POSITIONAL_ONLY, inspect.Parameter.POSITIONAL_OR_KEYWORD)
    return max(_js_b_sum(1 for p in params if p.kind in positional) - 1, 0)


def _js_member_missing(receiver, builtin, passed):
    """The `undefined`s for the parameters the helper `builtin` requires past the `passed` arguments of a call
    (`new Map().get()`); a missing callback is V8's TypeError, thrown even where nothing would call it."""
    code = getattr(builtin, "__code__", None)
    if code is not None:
        names = code.co_varnames[1 : code.co_argcount - len(builtin.__defaults__ or ())]
    else:
        import inspect

        params = inspect.signature(builtin).parameters.values()
        names = [p.name for p in params if p.default is p.empty and p.kind is not p.VAR_POSITIONAL][1:]
    names = names[passed:]
    each = (list, _JsMap, _JsSet) if builtin.__name__ == "_js_m_forEach" else list
    if "callback" in names and isinstance(receiver, each):
        raise _JsTypeError("undefined is not a function")
    return [_JS_UNDEFINED] * len(names)


def _js_member_user(receiver, name):
    """The function `receiver.name` is when the program itself put it there: on a plain object, on a class
    instance whose class has no method of the name, along a prototype chain, on a function or behind a proxy; else
    `None` (a builtin of the name, `Object.prototype`'s, or no function)."""
    if isinstance(receiver, dict) or isinstance(receiver, _JS_OBJECT_CLASS):
        if name in _JS_OBJECT_PROTO_NAMES:
            if type(receiver) is _JsObj:
                found = _js_helper("_js_ob_own")(receiver, name)
                if found is None and _js_helper("_js_ob_chain_find")(receiver._js_proto, name) is None:
                    return None
            elif name not in (receiver if isinstance(receiver, dict) else receiver.__dict__):
                return None
        fn = _js_get(receiver, name)
    elif _js_typeof(receiver) == "function" and receiver in _JS_FN_PROPS:
        if _js_helper("_js_ob_own")(receiver, name) is None:
            return None
        fn = _js_get(receiver, name)
    elif isinstance(receiver, _JsProxyBase) and not isinstance(_js_helper("_js_px_base")(receiver), list):
        fn = _js_get(receiver, name)
    else:
        return None
    return fn if callable(fn) and not isinstance(fn, type) else None


def _js_typeof_opt_get(obj, key):
    """`typeof obj?.key` (`_js_typeof_get`): `undefined` when `obj` is null or undefined."""
    if obj is None or obj is _JS_UNDEFINED:
        return "undefined"
    return _js_typeof_get(obj, key)


def _js_m_fill(receiver, value=_JS_UNDEFINED, start=_JS_UNDEFINED, end=_JS_UNDEFINED):
    """`a.fill(value, start, end)`: an array's slots from `start` to `end` (bounds as
    `slice`: negative from the end, ToIntegerOrInfinity, clamped) set to `value`, a hole included;
    the array itself is the answer. Each slot is written as `a[i] = value` (`_js_put`), so a frozen
    array throws as V8 does. A typed array converts the value once, then fills (`_binary`)."""
    if isinstance(receiver, _JsViewBase):
        return receiver._js_fill(value, start, end)
    items = _js_array("fill", receiver)
    length = len(items)
    lo = _js_slice_bound(start, length, 0)
    hi = _js_slice_bound(end, length, length)
    if type(items) is not _JS_HOLEY_CLASS and not (_JS_FROZEN and id(items) in _JS_FROZEN):
        if lo < hi:
            items[lo:hi] = [value] * (hi - lo)
        return receiver
    for index in range(lo, hi):
        _js_put(items, index, value)
    return items


def _js_m_trimStart(receiver):
    """`s.trimStart()`: WhiteSpace and LineTerminator off the front only
    (`_JS_WHITESPACE`: U+FEFF and U+2028 are in it, U+180E and U+200B are not)."""
    if isinstance(receiver, str):
        return receiver.lstrip(_JS_WHITESPACE)
    raise _js_outside("trimStart", receiver)


def _js_m_trimEnd(receiver):
    """`s.trimEnd()`: WhiteSpace and LineTerminator off the end only
    (`_JS_WHITESPACE`: U+FEFF and U+2028 are in it, U+180E and U+200B are not)."""
    if isinstance(receiver, str):
        return receiver.rstrip(_JS_WHITESPACE)
    raise _js_outside("trimEnd", receiver)


def _js_m_unshift(receiver, *items):
    """`xs.unshift(...items)`: the items put in front, in order; the new length."""
    items_list = _js_array("unshift", receiver)
    if _JS_FROZEN and id(items_list) in _JS_FROZEN:
        _js_frozen_array("unshift", items_list, items)
    items_list[0:0] = items
    return len(items_list)


def _js_m_concat(receiver, *items):
    """`x.concat(...items)`. An array (Array.prototype.concat): a new array of its
    elements, then each item's elements when it is an array (IsConcatSpreadable: no value of the
    subset carries `Symbol.isConcatSpreadable`, so exactly the arrays spread), else the item
    itself as one element (`undefined`, `null`, a string, an array-like object). An operand with holes left keeps them: the answer is then a `_JsHoleyArray` (`_js_concat_holey`).
    A string (String.prototype.concat): each item's ToString appended. `null` / `undefined`: Node's
    TypeError for the read. Any other receiver calls its own `concat`, as Node does; none is
    outside the subset (Node's `... is not a function` names the source text)."""
    if type(receiver) is list:
        if len(items) == 1 and type(items[0]) is list:
            return receiver + items[0]
        out = receiver[:]
    elif isinstance(receiver, str):
        if len(items) > 9:
            text = "".join([item if type(item) is str else _js_to_string(item) for item in items])
            items = (text if _js_lacks_surrogate(text) else _js_from_units(text),)
        for item in items:
            receiver = _js_cat(receiver, item if type(item) is str else _js_to_string(item))
        return receiver
    elif isinstance(receiver, list):
        if type(receiver) is _JS_HOLEY_CLASS and receiver._js_holes:
            return _js_concat_holey(receiver, items)
        out = list(receiver)
    elif receiver is None or receiver is _JS_UNDEFINED:
        raise _JsTypeError(f"Cannot read properties of {_js_str(receiver)} (reading 'concat')")
    else:
        return _js_own_method_call(receiver, "concat", items)
    for item in items:
        if type(item) is list:
            out.extend(item)
        elif isinstance(item, list):
            if type(item) is _JS_HOLEY_CLASS and item._js_holes:
                return _js_concat_holey(receiver, items)
            out.extend(item)
        elif type(item) is not int and type(item) is not str and isinstance(item, _JsProxyBase) and item._px_is_array():
            out.extend(_js_helper("_JsPxView")(item, ""))
        else:
            out.append(item)
    return out


def _js_concat_holey(receiver, items):
    """`_js_m_concat` of the array `receiver` and `items` when an array among them
    has holes left: the same elements, each spread array's holes kept at their new indices (its
    marks, padded to its length), as a `_JsHoleyArray`."""
    out = _JsHoleyArray()
    marks = _js_b_bytearray()
    for index, part in enumerate((receiver, *items)):
        if index == 0 or isinstance(part, list):
            size = len(part)
            out.extend(part)
            if type(part) is _JS_HOLEY_CLASS and part._js_holes:
                held = part._js_hole_at[:size]
                marks += held
                marks += _js_b_bytearray(size - len(held))
            else:
                marks += _js_b_bytearray(size)
        else:
            out.append(part)
            marks.append(0)
    out._js_holes = marks.count(1)
    out._js_hole_at = marks
    return out


def _js_m_shift(receiver):
    """`x.shift()`. An array (Array.prototype.shift): its first element removed and
    answered, `undefined` for an empty one; a frozen one is Node's TypeError at the first write;
    holes move down with the elements (a hole first answers `undefined`). `null` / `undefined`:
    Node's TypeError for the read. Any other receiver calls its own `shift`, as Node does; none is
    outside the subset."""
    if type(receiver) is list:
        if _JS_FROZEN and id(receiver) in _JS_FROZEN:
            _js_frozen_array("shift", receiver, ())
        return receiver.pop(0) if receiver else _JS_UNDEFINED
    if isinstance(receiver, list):
        if _JS_FROZEN and id(receiver) in _JS_FROZEN:
            _js_frozen_array("shift", receiver, ())
        if not receiver:
            return _JS_UNDEFINED
        if type(receiver) is _JS_HOLEY_CLASS and receiver._js_holes:
            marks = receiver._js_hole_at
            first = receiver.pop(0)
            if marks:
                if marks[0] == 1:
                    receiver._js_holes -= 1
                del marks[0]
            return first
        return receiver.pop(0)
    if receiver is None or receiver is _JS_UNDEFINED:
        raise _JsTypeError(f"Cannot read properties of {_js_str(receiver)} (reading 'shift')")
    return _js_own_method_call(receiver, "shift", ())


def _js_m_clear(receiver):
    """`m.clear()` on a Map or a Set: every entry removed (in place, so a loop over it ends)."""
    if isinstance(receiver, _JsMap):
        if getattr(receiver, "_watch", None) is not None:
            for gone in receiver._watch:
                gone.update(receiver._entries)
        receiver._entries.clear()
        receiver._keys = None
        return _JS_UNDEFINED
    if isinstance(receiver, _JsSet):
        if getattr(receiver, "_watch", None) is not None:
            for gone in receiver._watch:
                gone.update(receiver._items)
        receiver._items.clear()
        return _JS_UNDEFINED
    return _js_chain_method(receiver, "clear", ())


def _js_m_toExponential(receiver):
    """`x.toExponential()`, no digits argument: the shortest digits that read back as `x` (the
    ones `repr` and `Number.prototype.toString` write), as `d.ddde+N`."""
    if not _js_is_number(receiver):
        raise _js_outside("toExponential", receiver)
    value = float(_js_num(receiver))
    if value != value:
        return "NaN"
    if value in (_js_math.inf, -_js_math.inf):
        return "Infinity" if value > 0 else "-Infinity"
    sign = "-" if value < 0 else ""
    value = abs(value)
    if value == 0:
        return "0e+0"
    mantissa, _, exponent = repr(value).partition("e")
    whole, _, fraction = mantissa.partition(".")
    raw = whole + fraction
    stripped = raw.lstrip("0")
    point = len(whole) + (int(exponent) if exponent else 0) - (len(raw) - len(stripped))
    digits = stripped.rstrip("0")
    power = point - 1
    head = digits if len(digits) == 1 else digits[0] + "." + digits[1:]
    return sign + head + "e" + ("+" if power >= 0 else "-") + str(abs(power))


def _js_m_valueOf(receiver, *, _js_text=None):
    """`x.valueOf()`: a Date's time value; a number, string or boolean is itself (its
    wrapper's `valueOf`). Any other receiver is outside the subset; `_js_text`."""
    if _js_text is not None and type(receiver) in (_JsObj, _JsNullProto):
        return _js_call_member(receiver, "valueOf", _js_text)()
    if isinstance(receiver, _JsTimeBase):
        return receiver._js_time()
    if isinstance(receiver, (bool, str)) or _js_is_number(receiver):
        return receiver
    if isinstance(receiver, _JsBigInt):
        # A BigInt is itself too (`BigInt.prototype.valueOf`).
        return receiver
    raise _js_outside("valueOf", receiver)


def _js_ta_set(array, key, value):
    """`array[key] = value` used as a value on a Float64Array: stored as `_js_ta_put`
    stores it; the answer is `value` itself, as JS answers an assignment."""
    _js_ta_put(array, key, value)
    return value


def _js_ta_update(array, key, delta, prefix):
    """`ta[k]++` / `++ta[k]` / `ta[k]--` / `--ta[k]` on a Float64Array: the element read
    once (`undefined` past the end, so NaN), ToNumeric, plus `delta`, stored at a valid index
    (nothing otherwise); the new number (prefix) or the old one (postfix)."""
    old = _js_math_arg(_js_ta_get(array, key))
    new = _js_num(old + delta)
    _js_ta_put(array, key, new)
    return new if prefix else old


def _js_fdiv(left, right):
    """`left / right` for two numbers at least one of which is a float: IEEE division, and a zero
    divisor is `_js_div`'s answer (NaN or a signed Infinity, never Python's ZeroDivisionError)."""
    return left / right if right else _js_div(left, right)


def _js_xp_grow(obj, n):
    """The array `obj` made `n` long, `n` past its end, the new slots holes (`xs.length = n`; `xs[n] = v`):
    an array that can hold a hole; a plain `list` cannot. The marks are first brought to the array's length: a `push`
    appends no mark, and a `pop` leaves one."""
    if type(obj) is not _JS_HOLEY_CLASS:
        raise TypeError("crabpot: growing an array through its length (holes) is outside the subset")
    if n > _JS_HOLE_GROWTH_MAX:
        raise TypeError(
            "crabpot: growing an array through its length past 2**24 elements is outside the subset"
        )
    size = len(obj)
    marks = obj._js_hole_at
    del marks[size:]
    marks.extend(_js_b_bytearray(size - len(marks)))
    obj.extend([_JS_UNDEFINED] * (n - size))
    marks.extend(b"\x01" * (n - size))
    obj._js_holes += n - size


def _js_xp_in(key, obj):
    """`key in xs`, `key` a string that is no array index: `length` and what `Array.prototype` and
    `Object.prototype` hold (`'[1]'`, `'1.5'` and `'-1'` name nothing). A match array's own keys stay outside the subset."""
    if key == "length" or key in _JS_ARRAY_METHODS:
        return True
    if type(obj) not in (list, _JS_HOLEY_CLASS):
        raise TypeError(f"crabpot: {key!r} in an array is outside the subset")
    return key in _js_xp_props(obj)


def _js_xp_parsed(value):
    """A `JSON.parse` answer that meets a reflective write: a plain object as a `_JsObj`."""
    return _JsObj(value) if type(value) is dict else value


# Names an array's own property does not take: the runtime reads them itself, or a method call
# of the name takes the builtin's path.
_JS_XP_RESERVED: _Final = _JS_ARRAY_METHODS | {"toJSON", "then", "cause", "length"}


def _js_xp_props(obj):
    """The properties of its own the array `obj` has beside its elements, by key in the order they were added."""
    entry = _JS_ARRAY_PROPS.get(id(obj))
    return {} if entry is None else entry[1]


def _js_xp_put(obj, key, value):
    """`xs[key] = value` where `key` is no index up to the array's length. A property of the
    array's own is kept beside it by identity, as a frozen one is (a Python `list` has no place for it): every
    reference to the array sees it, and the reads, `in`, `Object.hasOwn`, `Object.keys` and what is built on them ask
    `_js_xp_props`. A key that a number spells too (`xs[1.5]` reads no property), a symbol and a reserved name stop
    loudly, as an index past the end does (a `list` cannot hold a hole)."""
    index = _js_index_key(key)
    if index is not None and 0 <= index < 2**32 - 1:
        raise TypeError("crabpot: an array write past its end (a hole) is outside the subset")
    name = "" if type(key) is _JsSymbol else _js_str(key)
    if not name or name in _JS_XP_RESERVED or name[0] in "-0123456789" and _js_num_str(_js_to_number(name)) == name:
        raise TypeError("crabpot: a property write on an array is outside the subset")
    _JS_ARRAY_PROPS.setdefault(id(obj), (obj, {}))[1][name] = value


def _js_xp_own(obj, key):
    """[[GetOwnProperty]] of the array `obj` for a string `key` that is neither an element nor `length`."""
    props = _js_xp_props(obj)
    if key not in props:
        return None
    open_ = id(obj) not in _JS_FROZEN
    return _js_helper("_JsObProp")(False, props[key], None, None, open_, True, open_)


def _js_xp_own_names(obj):
    """`Object.getOwnPropertyNames(xs)`: the elements, `length`, then the array's own properties."""
    names = _js_own_property_names(obj)
    at = len(names) - len(_js_xp_props(obj))
    return [*names[:at], "length", *names[at:]]


# `Function` and `eval` as values.
def _js_code_fn(*args):
    for arg in args:
        if type(arg) is _JsSymbol:
            raise _JsTypeError("Cannot convert a Symbol value to a string")
        _js_str(arg)
    _js_code_generation_disallowed()


def _js_code_ctor(fn):
    code = _js_code(fn)
    gen = getattr(code, "co_flags", 0) & 32 or "_js_gen_obj" in getattr(code, "co_names", ())
    kind = _js_is_async_fn(fn) or ("GeneratorFunction" if gen else "Function")
    if kind not in _JS_BUILTIN_VALUES:
        _JS_BUILTIN_VALUES[kind] = _JsBuiltin(kind, 1, "_js_code_fn", 0, 1 << 30, "_js_code_fn")
    return _JS_BUILTIN_VALUES[kind]


_JS_CODE_FUNCTION: _Final = _JS_BUILTIN_VALUES["Function"]
_JS_CODE_EVAL: _Final = _JsBuiltin("eval", 1, "_js_code_generation_disallowed", 0, 1)


# `File`: no program can make one
_JS_FILE: _Final = _JsBuiltin("File", 2, "_js_error_file", 0, 0)


def _js_error_file():
    raise _JsTypeError("Class constructor File cannot be invoked without 'new'")


def _js_error_static(key, *new):
    """`Error.<key>` read as a value, or written."""
    if new:
        _JS_BUILTIN_VALUES[key] = new[0]
    elif key not in _JS_BUILTIN_VALUES:
        call = {"captureStackTrace": "_js_error_capture", "isError": "_js_error_is"}.get(key, "")
        name = key if call else "ErrorPrepareStackTrace"
        _JS_BUILTIN_VALUES[key] = _JsBuiltin(name, 1 + (key != "isError"), call, 1, 1)
    return _JS_BUILTIN_VALUES.get(key)


def _js_error_is(value):
    # `_js_p_`: made by `Object.create(Error.prototype)`, so no Error.
    return isinstance(value, BaseException) and "_js_p_" not in value.__dict__


def _js_error_capture(target=_JS_UNDEFINED, *_rest):
    """An Error's own `stack` is written; no program reads its text (loud). Any other target is loud."""
    if _js_is_primitive(target) or type(target) is _JsSymbol:
        raise _JsTypeError("invalid_argument")
    side = getattr(target, "_js_side", None)
    stack = side and side.props.get("stack")
    if (
        not isinstance(target, _JsError)
        or "stack" in target.__dict__
        or _js_b_hasattr(type(target), "stack")
        or side is not None
        and not (type(stack).__name__ == "_JsObStackProp" and side.extensible and stack.configurable and stack.writable)
        or id(target) in _JS_FROZEN
    ):
        raise TypeError("crabpot: Error.captureStackTrace of this value is outside the subset")
    return _JS_UNDEFINED


def _js_error_side(obj, side, open_):
    """An Error's own `stack` and `message` stay non-enumerable once it has a side
    record (V8 lists `stack` first), unless a subclass declares a field of that name."""
    fields = set()
    rest = (False, _JS_UNDEFINED, None, None, open_, False, open_)
    for cls in type(obj).__mro__:
        if cls is _JsError:
            break
        fields |= _js_helper("_js_cls_fields")(cls)
    if "message" in obj.__dict__ and "message" not in fields:
        side.props["message"] = _js_helper("_JsObProp")(*rest)
    if "errors" in obj.__dict__ and isinstance(obj, _JsAggregateError):
        side.props["errors"] = _js_helper("_JsObProp")(*rest)
    if "stack" not in fields:
        side.order.insert(0, "stack")
        side.props["stack"] = _js_helper("_JsObStackProp")(*rest)


def _js_gen_none():
    yield


_js_gen_over: _Final = _js_gen_none()
_js_gen_over.close()


class _js_gen_obj(_JsLiveIter):
    """A generator held as a value; a loop left early ends it. A nested one compiled with mypyc drops its
    environment when it ends, and any further step raises AttributeError where Python's own raises StopIteration.
    So at its end `_walk` becomes a generator of Python's that is over (`_js_gen_over`), and `_kind` keeps the name
    of its class. Whatever steps `_walk` tells the end to `_ended`: untold, that AttributeError would surface
    inside another generator and look like its own."""

    __slots__ = ("_kind",)

    def __iter__(self):
        walk = self._walk
        if type(walk) is _JS_GENERATOR_TYPE and walk.gi_running:
            raise _JsTypeError("Generator is already running")
        walk = _js_gen_loop(self)
        _js_b_next(walk)
        return walk

    def __next__(self):
        try:
            return _js_b_next(self._walk)
        except BaseException as error:
            raise self._ended(error)

    def _js_next(self, *_ignored):
        try:
            return {"value": _js_b_next(self), "done": False}
        except _js_b_StopIteration as end:
            return {"value": _js_gen_value(end.value), "done": True}

    def _ended(self, error=None):
        """`error`, which ended the walk, or was no step at all: the generator is running."""
        if type(error) is ValueError and str(error) == "generator already executing":
            return _JsTypeError("Generator is already running")
        if type(self._walk) is not _JS_GENERATOR_TYPE:
            self._kind = type(self._walk).__name__
            self._walk = _js_gen_over
        return error

    def close(self):
        """GY1: the generator's `return()`: each `finally` around its `yield` runs, and may throw. What drops a
        generator without it (GeneratorExit) runs none, as JS never resumes one nobody walks on."""
        walk = self._walk
        try:
            walk.throw(_js_gen_return())
        except (_js_gen_return, _js_b_StopIteration):
            self._ended()
        except BaseException as error:
            raise self._ended(error)


class _js_gen_return(BaseException):
    """GY1: thrown in at a `yield` by `return()`; no lowered `catch` (`except Exception`) takes it."""


def _js_gen_raw(items):
    """GY1: the Python generator of a generator object; anything else that iterates as it is."""
    if isinstance(items, _JsIterable):
        items = items._js_iter() if _js_b_hasattr(items, "_js_iter") else iter(items)
    if type(items) is not _js_gen_obj:
        return items
    walk = items._walk
    if type(walk) is not _JS_GENERATOR_TYPE:
        return _js_gen_pass(items)
    if walk.gi_running:
        raise _JsTypeError("Generator is already running")
    return walk


def _js_gen_pass(gen):
    """The walk of a `_js_gen_obj` compiled with mypyc, whose end is told to it. Always stepped before it is
    closed: a `throw` into one that has not started would not reach the walk. `islice` hands on each step and the
    value of the end, and has no `close`: a generator that is dropped inside `yield* g` leaves `g` as it is."""
    try:
        end = yield from _js_itertools.islice(gen._walk, None)
    except GeneratorExit:
        raise
    except _js_gen_return:
        gen.close()
        raise
    except BaseException as error:
        if gen._walk is _js_gen_over:
            return  # another walk ended it meanwhile
        raise gen._ended(error)
    gen._ended()
    return end


def _js_gen_all(value, *text):
    """GY1: what `yield* value` steps. `text`: how V8 prints the operand in its TypeError, None when that is not
    modelled; not given, V8 words the value's kind."""
    return _js_gen_raw(_js_for_of(value, *text, False, "yield* over") if text else _js_iterable(value))


def _js_gen_value(end):
    """GY1: what `yield*` answers: a lowered `return v` is `(v,)`, any other end `undefined`."""
    return end[0] if end else _JS_UNDEFINED


class _js_gen_walk:
    """GY1: a for-of in a unit where a generator yields inside `try ... finally`: left early, the loop closes the
    generator, whose `finally` may throw (dropped when the loop itself threw)."""

    __slots__ = ("_items",)

    def __init__(self, items):
        self._items = items

    def __enter__(self):
        self._items = _js_gen_raw(self._items)
        return self._items

    def __exit__(self, kind, error, trace):
        if not isinstance(self._items, _JS_GENERATOR_TYPES) or kind is GeneratorExit:
            return
        try:
            _js_gen_obj(self._items).close()
        except Exception as thrown:
            if not isinstance(error, Exception):
                raise
            _js_catch(thrown)


def _js_gen_instance(value, gen):
    """`value instanceof gen`, a generator function: the object of a call of one that exists once (a module's
    declaration) runs the code written inside it. Anything else is loud."""
    if type(value) is not _js_gen_obj or "<" in gen.__qualname__:
        raise TypeError("crabpot: instanceof this generator function is outside the subset")
    kind = getattr(value, "_kind", None) or type(value._walk).__name__
    code = getattr(value._walk, "gi_code", None)
    if code is None or value._walk is _js_gen_over:
        # Compiled with mypyc, its class is `<name>_<outer name>_gen`.
        return kind in [f"{c.co_name}_{gen.__name__}_gen" for c in _js_code(gen).co_consts if _js_b_hasattr(c, "co_name")]
    return code in gen.__code__.co_consts


def _js_gen_loop(gen):
    try:
        yield
        # No `yield from`: that would drop the walk, not close it
        for item in gen._walk:
            yield item
    except GeneratorExit:
        gen.close()
        raise
    except BaseException as error:
        if gen._walk is _js_gen_over:
            return  # another walk ended it meanwhile
        raise gen._ended(error)
    gen._ended()


class _js_ns_absent(_JsViewBase):
    """`export * as ns` of a module the call does not compile: every use is loud."""

    __slots__ = ("_js_kind",)

    def __init__(self, spec):
        self._js_kind = f"namespace of {spec} (not compiled in the same call)"

    def _js_read(self, *_args):
        raise TypeError(f"crabpot: a use of the {self._js_kind} is outside the subset")

    _js_write = _js_method = _js_keys = _js_text = _js_json_text = _js_read

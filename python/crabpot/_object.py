# crabpot runtime submodule `_object` (J105-RF1, C12b; docs/compiler/object-model.md sections 2-4): property
# descriptors, symbol keys, integrity levels and `Reflect`, as Node v26.13.0 answers them. A plain object whose
# allocation site the compiler promoted is the core's `_JsObj` (a `dict` subclass): its plain own properties stay in
# the dict storage, every other own property is a `_JsObProp` in its `_JsObSide` record (`_js_side`), which also keeps
# the full own-key order and the extensible flag. A compiled class instance gets the same record lazily, per
# instance: a data property keeps its value as the instance attribute (method bodies read `self.x` as before) and its
# flags here; an accessor is no attribute (`_JsObject.__getattr__` runs the getter). A plain `dict` the compiler did
# not promote meets a descriptor under rule R (2.3): a result that is an ordinary data property is written (exact),
# a TypeError is V8's, anything else stops loudly. The core reaches these values only through the hooks of its
# helpers (`_js_get`, `_js_put`, `_js_delete`, `_js_own_property_names`, `_js_json`, `_js_for_in`, `_js_in`), and a
# program loads this file only when a row's helper here runs or a value made here meets a core helper. Every name
# here is also a name of the core (`__all__`).
from .runtime import (  # noqa: F401
    _JS_ARGUMENTS_OBJECTS,
    _JS_THIS_FNS,
    _JS_CTOR_FNS,
    _JS_ERROR_CLASS,
    _JS_FN_PROPS,
    _JS_FROZEN,
    _JS_HOLEY_CLASS,
    _JS_MATCH_ARRAY_CLASS,
    _JS_METHOD_VALUES,
    _JS_OBJECT_CLASS,
    _JS_OBJECT_PROTO_NAMES,
    _JS_OBJECT_PROTOTYPE,
    _JS_SYM_ASYNC_DISPOSE,
    _JS_SYM_ASYNC_ITERATOR,
    _JS_SYM_DISPOSE,
    _JS_SYM_HAS_INSTANCE,
    _JS_SYM_IS_CONCAT_SPREADABLE,
    _JS_SYM_ITERATOR,
    _JS_SYM_MATCH,
    _JS_SYM_MATCH_ALL,
    _JS_SYM_REPLACE,
    _JS_SYM_SEARCH,
    _JS_SYM_SPECIES,
    _JS_SYM_SPLIT,
    _JS_SYM_TO_PRIMITIVE,
    _JS_SYM_TO_STRING_TAG,
    _JS_SYM_UNSCOPABLES,
    _JS_SYMBOL_REGISTRY,
    _JS_UNDEFINED,
    _Final,
    _js_arguments_callee,
    _js_b_property,
    _js_b_tuple,
    _js_call_loose,
    _js_call_this,
    _js_class_names,
    _js_delete,
    _js_error_text_quiet,
    _js_function_face,
    _js_get,
    _js_get_prototype_of,
    _js_has_own_member,
    _js_in,
    _js_importlib,
    _js_index_key,
    _js_inherited,
    _js_is_hole,
    _js_is_ctor,
    _js_is_primitive,
    _js_len,
    _js_object_get,
    _js_object_is,
    _js_own_callable,
    _js_own_keys,
    _js_own_property_names,
    _js_put,
    _js_str,
    _js_symbol,
    _js_symbol_for,
    _js_symbol_text,
    _js_sys,
    _js_takes_this,
    _js_this_fn,
    _js_to_integer,
    _js_to_primitive,
    _js_truthy,
    _js_typeof,
    _js_types,
    _JsBigInt,
    _JsBound,
    _JsLiveIter,
    _JsMap,
    _JsMethodValue,
    _JsModuleNs,
    _JsNullProto,
    _JsObj,
    _JsPrototype,
    _JsRegExp,
    _JsSet,
    _JsSymbol,
    _JsTypeError,
    _JsWeakMap,
    _JsWeakSet,
    _mypyc_attr,
    _js_function_entry,
    _js_functools,
)

__all__ = [
    "_JsObProp",
    "_JsObSide",
    "_js_ob_side",
    "_JS_OB_RULE_R",
    "_JS_OB_COUNT_RULE_R",
    "_js_ob_rule_r",
    "_js_ob_call",
    "_js_ob_text",
    "_js_ob_builtin_text",
    "_js_ob_obj_text",
    "_js_ob_key",
    "_js_ob_key_text",
    "_js_ob_is_object",
    "_js_ob_own",
    "_js_ob_kind",
    "_js_ob_has_own",
    "_js_ob_own_keys",
    "_js_ob_keys",
    "_js_ob_enumerable_entries",
    "_js_ob_assign_from",
    "_js_ob_to_primitive",
    "_js_ob_ordinary_to_primitive",
    "_js_ob_chain_to_primitive",
    "_js_ob_pairs",
    "_js_ob_json_keys",
    "_js_ob_in",
    "_js_ob_get",
    "_js_ob_class_symbol",
    "_js_ob_get_own_value",
    "_js_ob_put",
    "_js_ob_setattr",
    "_js_ob_instance_text",
    "_js_ob_getattr",
    "_js_ob_delete",
    "_JsObDesc",
    "_JsObAbsent",
    "_JS_OB_ABSENT",
    "_js_ob_has_property",
    "_js_ob_to_descriptor",
    "_js_ob_callable",
    "_js_ob_same_value",
    "_js_ob_validate_and_apply",
    "_js_ob_plain",
    "_js_ob_define",
    "_js_ob_reorder",
    "_js_ob_rule_r_define",
    "_js_ob_define_instance",
    "_js_ob_define_array",
    "_js_ob_define_property",
    "_js_ob_define_properties",
    "_js_ob_from_descriptor",
    "_js_ob_to_object",
    "_js_ob_get_own_property_descriptor",
    "_js_ob_get_own_property_descriptors",
    "_js_ob_get_own_property_names",
    "_js_ob_get_own_property_symbols",
    "_js_ob_freeze",
    "_js_ob_set_level",
    "_js_ob_test_level",
    "_js_ob_is_frozen",
    "_js_ob_is_sealed",
    "_js_ob_seal",
    "_js_ob_prevent_extensions",
    "_js_ob_is_extensible",
    "_JS_OB_PROTO_KEY",
    "_js_ob_build",
    "_js_ob_iterate",
    "_js_ob_steps",
    "_JsObBuiltinMethod",
    "_JS_OB_BUILTIN_METHODS",
    "_js_ob_builtin_method",
    "_JS_OB_WELL_KNOWN",
    "_js_ob_symbol_key_for",
    "_JsObSymbolFn",
    "_JS_OB_SYMBOL",
    "_js_ob_needs_object",
    "_js_ob_reflect_own_keys",
    "_js_ob_reflect_get",
    "_js_ob_reflect_set",
    "_js_ob_reflect_has",
    "_js_ob_reflect_define_property",
    "_js_ob_reflect_delete_property",
    "_js_ob_reflect_get_own_property_descriptor",
    "_js_ob_reflect_get_prototype_of",
    "_js_ob_reflect_set_prototype_of",
    "_js_ob_reflect_is_extensible",
    "_js_ob_reflect_prevent_extensions",
    "_js_ob_array_like",
    "_js_ob_to_length",
    "_js_ob_reflect_apply",
    "_js_ob_a_type",
    "_js_ob_reflect_construct",
    "_js_ob_issubclass",
    "_js_ob_make_reflect",
    "_JS_OB_REFLECT",
    "_JS_OB_MISSING",
    "_js_ob_proto_of",
    "_js_ob_chain_find",
    "_js_ob_chain_get",
    "_js_ob_chain_ends_at_object",
    "_js_ob_chain_has",
    "_js_ob_for_in",
    "_js_ob_set_proto",
    "_js_ob_set_prototype_of",
    "_js_ob_create",
    "_JS_OB_CLASS_PROTOS",
    "_JS_OB_CLASS_OF",
    "_js_ob_class_of",
    "_js_ob_class_proto",
    "_js_ob_method_value",
    "_js_ob_fn_holder",
    "_js_ob_fn_prototype",
    "_js_ob_fn_get",
    "_js_ob_fn_put",
    "_js_ob_fn_delete",
    "_JS_OB_FN_PROTO_NAMES",
    "_js_ob_fn_in",
    "_js_ob_construct",
    "_js_ob_instance_of",
    "_js_ob_arguments_values",
    "_js_ob_arguments_write",
    "_js_ob_arguments",
    "_js_ob_class_extends",
    "_JS_OB_CONSTRUCTING",
    "_js_ob_new_target",
    "_JS_OB_NOT_CTOR_FNS",
    "_js_ob_ctor_state",
    "_JsObStaticThis",
]


# ---------------------------------------------------------------- the records (2.4)


class _JsObProp:
    """One own property that is not plain: a data property (`value`, `writable`) or an accessor
    (`get`, `set`, each a function or `undefined`), with its `enumerable` and `configurable` flags.
    On a class instance a data property's value lives in the instance attribute, not here."""

    __slots__ = ("accessor", "value", "get", "set", "writable", "enumerable", "configurable")

    def __init__(self, accessor, value, get, set_, writable, enumerable, configurable):
        self.accessor = accessor
        self.value = value
        self.get = get
        self.set = set_
        self.writable = writable
        self.enumerable = enumerable
        self.configurable = configurable


class _JsObSide:
    """The side record of an object (2.4): `props`, every own property that is not plain, by key (a
    `str` or a `_JsSymbol`); `order`, every own key (plain ones too) in insertion order; `extensible`."""

    __slots__ = ("props", "order", "extensible")

    def __init__(self, order):
        self.props = {}
        self.order = order
        self.extensible = True


def _js_ob_side(obj):
    """The side record of `obj` (a `_JsObj` or a compiled class instance), made at its first use. A
    class instance marks itself through `_js_frozen` (any value but `True` and `False` sends its
    `__setattr__` here: no other instance pays for the check)."""
    side = obj._js_side
    if side is None:
        if type(obj) is _JsObj:
            side = _JsObSide(list(obj))
            obj._js_side = side
        else:
            own = _js_class_names(type(obj), "_js_own")
            side = _JsObSide([k for k in obj.__dict__ if k[:1] != "_" or k in own])
            frozen = obj._js_frozen
            object.__setattr__(obj, "_js_side", side)
            if frozen is True:
                # Today's flag: every own data property read-only, none configurable, none added.
                for key in side.order:
                    side.props[key] = _JsObProp(False, _JS_UNDEFINED, None, None, False, True, False)
                side.extensible = False
            object.__setattr__(obj, "_js_frozen", side)
    return side


# J105-RF1 (2.3, rule R): the loud stop of a plain `dict` the compiler did not promote meeting a
# descriptor, a symbol key or an integrity level JS keeps and a `dict` cannot.
_JS_OB_RULE_R: _Final = (
    "crabpot: a descriptor, symbol key or prototype change on an object created as a plain dict"
    " (allocation site not promoted) is outside the subset"
)


# TF2's measure (object model 2.3): `CRABPOT_COUNT_RULE_R=1` prints the compiled-code site of each rule-R stop to
# stderr (the first frame outside the runtime).
_JS_OB_COUNT_RULE_R: _Final = _js_importlib.import_module("os").environ.get("CRABPOT_COUNT_RULE_R") == "1"


def _js_ob_rule_r():
    if _JS_OB_COUNT_RULE_R:
        runtime = (_JsObj.__module__, _js_ob_rule_r.__module__)
        frame = _js_sys._getframe(1)
        while frame is not None and frame.f_globals.get("__name__") in runtime:
            frame = frame.f_back
        site = "?" if frame is None else f"{frame.f_code.co_filename}:{frame.f_lineno}"
        print(f"crabpot: rule R stop at {site}", file=_js_sys.stderr)
    return TypeError(_JS_OB_RULE_R)


def _js_ob_call(fn, this, args):
    """Call an accessor (or a Reflect.apply target) with `this` = `this` (J105-PM1: through FM3's
    `_js_call_this`, so a function that reads its own `this` gets it)."""
    return _js_call_this(fn, this, args)


def _js_ob_text(value):
    """How V8 prints a value inside a descriptor TypeError (`Getter must be a function: <text>`)."""
    if type(value) is _JsSymbol:
        return _js_symbol_text(value)
    if isinstance(value, list):
        return "[object Array]"
    if isinstance(value, dict):
        return "#<Object>"
    if isinstance(value, _JS_OBJECT_CLASS):
        return f"#<{value._js_name}>"
    if _js_is_primitive(value):
        return _js_str(value)
    return _js_ob_builtin_text(value)


def _js_ob_builtin_text(value):
    """`#<Map>` and the like: how V8 names a builtin object in a TypeError; one the subset has not
    recorded stops loudly rather than print another name."""
    for kind, name in ((_JsMap, "Map"), (_JsSet, "Set"), (_JsWeakMap, "WeakMap"), (_JsWeakSet, "WeakSet")):
        if isinstance(value, kind):
            return f"#<{name}>"
    raise TypeError(f"crabpot: naming a {type(value).__name__} in a TypeError is outside the subset")


def _js_ob_obj_text(obj):
    """How V8 names the receiver in `... of object '<text>'` and `... of #<Object>`."""
    if isinstance(obj, list):
        return "[object Array]"
    if isinstance(obj, _JS_OBJECT_CLASS):
        return f"#<{obj._js_name}>"
    if isinstance(obj, dict):
        return "#<Object>"
    return _js_ob_builtin_text(obj)


def _js_ob_key(key):
    """ToPropertyKey: a symbol as it is, a string as it is, a primitive as `String(key)`; an object
    through ToPrimitive with hint string (its `toString()` first, o17)."""
    if type(key) is str or type(key) is _JsSymbol:
        return key
    if not _js_is_primitive(key):
        key = _js_to_primitive(key, "string")
        if type(key) is _JsSymbol:
            return key
    return _js_str(key)


def _js_ob_key_text(key):
    return _js_symbol_text(key) if type(key) is _JsSymbol else key


def _js_ob_is_object(value):
    """Whether `value` is an object in JS's sense (Type(value) is Object)."""
    return not (_js_is_primitive(value) or type(value) is _JsSymbol)


# ---------------------------------------------------------------- own properties


def _js_ob_own(obj, key):
    """The own property `key` of `obj` as a `_JsObProp` (a fresh one for a plain property), or
    `None`. A function receiver is not modelled here (J105-PM1's property table)."""
    kind = type(obj)
    if kind is _JsObj or kind is dict or isinstance(obj, dict):
        side = obj._js_side if kind is _JsObj else None
        if side is not None and key in side.props:
            return side.props[key]
        if type(key) is str and key in obj:
            if _JS_FROZEN and id(obj) in _JS_FROZEN:
                return _JsObProp(False, obj[key], None, None, False, True, False)
            return _JsObProp(False, obj[key], None, None, True, True, True)
        return None
    if isinstance(obj, _JS_OBJECT_CLASS):
        side = obj._js_side
        if side is not None and key in side.props:
            prop = side.props[key]
            if not prop.accessor:
                prop.value = obj.__dict__.get(key, _JS_UNDEFINED)
            return prop
        if type(key) is str and key in obj.__dict__:
            own = _js_class_names(type(obj), "_js_own")
            if key[:1] != "_" or key in own:
                if isinstance(obj, _JS_ERROR_CLASS) and key in ("message", "stack"):
                    return _JsObProp(False, obj.__dict__[key], None, None, True, False, True)
                return _JsObProp(False, obj.__dict__[key], None, None, True, True, True)
        return None
    if isinstance(obj, list):
        if type(key) is str:
            if key == "length":
                return _JsObProp(False, len(obj), None, None, id(obj) not in _JS_FROZEN, False, False)
            index = _js_index_key(key)
            if index is not None and _js_str(index) == key and 0 <= index < len(obj) and not _js_is_hole(obj, index):
                if type(obj) is _JS_MATCH_ARRAY_CLASS or type(obj) not in (list, _JS_HOLEY_CLASS):
                    raise TypeError(f"crabpot: a descriptor of {type(obj).__name__} is outside the subset")
                frozen = id(obj) in _JS_FROZEN
                return _JsObProp(False, obj[index], None, None, not frozen, True, not frozen)
            if type(obj) is _JS_MATCH_ARRAY_CLASS:
                raise TypeError("crabpot: a descriptor of a match array is outside the subset")
        return None
    if isinstance(obj, str):
        if key == "length":
            return _JsObProp(False, _js_len(obj), None, None, False, False, False)
        index = _js_index_key(key) if type(key) is str else None
        if index is not None and _js_str(index) == key and 0 <= index < _js_len(obj):
            return _JsObProp(False, _js_get(obj, index), None, None, False, True, False)
        return None
    if isinstance(obj, (bool, int, float, _JsBigInt, _JsSymbol)):
        return None
    if isinstance(obj, (_JsMap, _JsSet)):
        return None
    if kind is _js_types.FunctionType and (key == "name" or key == "length"):
        # J105-PM2 (o48): one defined on the function, else its face's (not writable, not
        # enumerable, configurable).
        holder = _JS_FN_PROPS.get(obj)
        prop = None if holder is None else _js_ob_own(holder, key)
        if prop is not None:
            return prop
        return _JsObProp(False, _js_function_face(obj, key), None, None, False, False, True)
    if kind is _js_types.FunctionType:
        # J105-PM1 (object model 6.7): an own property of a function's table.
        if key == "prototype" and _js_is_ctor(obj):
            _js_ob_fn_prototype(obj)
        holder = _JS_FN_PROPS.get(obj)
        return None if holder is None else _js_ob_own(holder, key)
    if isinstance(obj, _JsRegExp):
        if key == "lastIndex":
            return _JsObProp(False, obj.last_index, None, None, True, False, False)
        return None
    raise TypeError(f"crabpot: the own properties of {_js_ob_kind(obj)} are outside the subset")


def _js_ob_kind(obj):
    if callable(obj):
        return "a function (J105-PM1's property table)"
    return f"a {type(obj).__name__}"


def _js_ob_has_own(obj, key):
    return _js_ob_own(obj, key) is not None


def _js_ob_own_keys(obj, strings=True, symbols=True, enumerable_only=False):
    """OrdinaryOwnPropertyKeys of `obj` (3.4): array-index keys ascending, then the other strings in
    insertion order, then the symbols in insertion order; only the enumerable ones if asked."""
    kind = type(obj)
    if kind is _JsObj and obj._js_side is not None:
        side = obj._js_side
        props = side.props
        keys = [k for k in side.order if type(k) is str] if strings else []
        if keys:
            keys = _js_own_keys(dict.fromkeys(keys))
            if enumerable_only:
                keys = [k for k in keys if k not in props or props[k].enumerable]
        if symbols:
            keys += [
                k for k in side.order
                if type(k) is _JsSymbol and (not enumerable_only or props[k].enumerable)
            ]
        return keys
    if isinstance(obj, dict):
        return _js_own_keys(obj) if strings else []
    if isinstance(obj, _JS_OBJECT_CLASS) and obj._js_side is not None:
        side = obj._js_side
        props = side.props
        keys = [k for k in side.order if type(k) is str and (k in obj.__dict__ or k in props)] if strings else []
        if keys:
            keys = _js_own_keys(dict.fromkeys(keys))
            if enumerable_only:
                keys = [k for k in keys if k not in props or props[k].enumerable]
        if symbols:
            keys += [
                k for k in side.order
                if type(k) is _JsSymbol and (not enumerable_only or props[k].enumerable)
            ]
        return keys
    if not strings:
        if isinstance(obj, (list, str, _JS_OBJECT_CLASS, _JsMap, _JsSet, _JsRegExp, bool, int, float, _JsBigInt)):
            return []
        raise TypeError(f"crabpot: the own symbols of {_js_ob_kind(obj)} are outside the subset")
    if enumerable_only:
        return _js_own_property_names(obj)
    if isinstance(obj, _JS_OBJECT_CLASS):
        if isinstance(obj, _JS_ERROR_CLASS):
            raise TypeError("crabpot: the own property names of an Error are outside the subset")
        return _js_own_property_names(obj)
    if isinstance(obj, list):
        if type(obj) is _JS_MATCH_ARRAY_CLASS:
            raise TypeError("crabpot: the own property names of a match array are outside the subset")
        return _js_own_property_names(obj) + ["length"]
    if isinstance(obj, str):
        return [str(i) for i in range(_js_len(obj))] + ["length"]
    if isinstance(obj, (bool, int, float, _JsBigInt, _JsSymbol, _JsMap, _JsSet)):
        return []
    if isinstance(obj, _JsRegExp):
        return ["lastIndex"]
    raise TypeError(f"crabpot: the own property names of {_js_ob_kind(obj)} are outside the subset")


def _js_ob_keys(obj):
    """`Object.keys(obj)` of a value with a side record: the own enumerable string keys."""
    return _js_ob_own_keys(obj, True, False, True)


def _js_ob_enumerable_entries(obj):
    """The own enumerable properties, strings then symbols, each read with [[Get]] at its turn (so
    a getter runs): what spread and `Object.assign` copy (3.3, o24, o68). A key deleted by an
    earlier getter is skipped, as CopyDataProperties re-reads each descriptor."""
    out = []
    for key in _js_ob_own_keys(obj, True, True, True):
        prop = _js_ob_own(obj, key)
        if prop is not None and prop.enumerable:
            out.append((key, _js_ob_get(obj, key, obj)))
    return out


def _js_ob_assign_from(target, source):
    """`Object.assign`'s copy of one source with a side record (o07): for each own key (strings,
    then symbols) still own and enumerable at its turn, [[Get]] from the source (a getter runs),
    then [[Set]] on the target (a setter runs)."""
    for key in _js_ob_own_keys(source, True, True, False):
        prop = _js_ob_own(source, key)
        if prop is not None and prop.enumerable:
            _js_put(target, key, _js_ob_get(source, key, source))


def _js_ob_to_primitive(value, hint):
    """ToPrimitive of an object with a side record. An own `@@toPrimitive` (o26) is called with
    the hint (`default`, `number` or `string`) and `this` = the object; a primitive answer is the
    result, an object one V8's TypeError; `undefined` or `null` (or none) falls back to
    OrdinaryToPrimitive; a value that is not a function is V8's `<typeof> <value> is not a
    function` for a number (any other is refused)."""
    if value._js_side is None or _JS_SYM_TO_PRIMITIVE not in value._js_side.props:
        if type(value) is _JsObj and value._js_proto is not _JS_OBJECT_PROTOTYPE:
            return _js_ob_chain_to_primitive(value, hint)
        return _js_ob_ordinary_to_primitive(value, hint)
    exotic = _js_ob_get(value, _JS_SYM_TO_PRIMITIVE, value)
    if exotic is None or exotic is _JS_UNDEFINED:
        return _js_ob_ordinary_to_primitive(value, hint)
    if not _js_ob_callable(exotic):
        if isinstance(exotic, (int, float)) and not isinstance(exotic, bool):
            raise _JsTypeError(f"number {_js_str(exotic)} is not a function")
        raise TypeError("crabpot: a @@toPrimitive that is not a function is outside the subset")
    result = _js_ob_call(exotic, value, (hint,))
    if _js_is_primitive(result) or type(result) is _JsSymbol:
        return result
    raise _JsTypeError("Cannot convert object to primitive value")


def _js_ob_ordinary_to_primitive(value, hint):
    """OrdinaryToPrimitive of an object with a side record: its own `toString` / `valueOf` (in
    the hint's order), else `Object.prototype`'s, whose `toString` names an own string
    `@@toStringTag` (object model 4.3)."""
    for name in ("toString", "valueOf") if hint == "string" else ("valueOf", "toString"):
        method = _js_own_callable(value, name)
        if method is None:
            if name == "toString" and not _js_has_own_member(value, name):
                tag = _js_ob_get(value, _JS_SYM_TO_STRING_TAG, value)
                return f"[object {tag}]" if type(tag) is str else "[object Object]"
            continue
        result = _js_call_loose(method, [])
        if _js_is_primitive(result) or type(result) is _JsSymbol:
            return result
    raise _JsTypeError("Cannot convert object to primitive value")


def _js_ob_chain_to_primitive(value, hint):
    """J105-PM1 (object model 5.1, 5.4): ToPrimitive of an object with its own prototype: an
    `@@toPrimitive` and `toString` / `valueOf` are read along the chain and run with `this` = the
    object; `Object.prototype`'s `toString` answers `[object Object]` (its `@@toStringTag` read);
    with no prototype at all neither exists, V8's TypeError."""
    exotic = _js_ob_get(value, _JS_SYM_TO_PRIMITIVE, value)
    if exotic is not None and exotic is not _JS_UNDEFINED:
        if not _js_ob_callable(exotic):
            raise TypeError("crabpot: a @@toPrimitive that is not a function is outside the subset")
        result = _js_ob_call(exotic, value, (hint,))
        if _js_is_primitive(result) or type(result) is _JsSymbol:
            return result
        raise _JsTypeError("Cannot convert object to primitive value")
    reaches_object = _js_ob_chain_ends_at_object(value._js_proto)
    for name in ("toString", "valueOf") if hint == "string" else ("valueOf", "toString"):
        found = _js_ob_own(value, name)
        if found is None:
            found = _js_ob_chain_find(value._js_proto, name)
            found = None if found is None else found[1]
        if found is None:
            if name == "toString" and reaches_object:
                tag = _js_ob_get(value, _JS_SYM_TO_STRING_TAG, value)
                return f"[object {tag}]" if type(tag) is str else "[object Object]"
            continue
        method = found.value if not found.accessor else (
            _JS_UNDEFINED if found.get is _JS_UNDEFINED else _js_ob_call(found.get, value, ())
        )
        if not _js_ob_callable(method):
            continue
        result = _js_ob_call(method, value, ())
        if _js_is_primitive(result) or type(result) is _JsSymbol:
            return result
    raise _JsTypeError("Cannot convert object to primitive value")


def _js_ob_pairs(source):
    """`{...source}` inside a promoted literal: the (key, value) pairs spread copies, symbols too;
    `null`, `undefined` and the primitives but a string give none."""
    if source is None or source is _JS_UNDEFINED or isinstance(source, (bool, int, float, _JsBigInt, _JsSymbol)):
        return []
    if type(source) is _JsObj and source._js_side is not None or (
        isinstance(source, _JS_OBJECT_CLASS) and source._js_side is not None
    ):
        return _js_ob_enumerable_entries(source)
    return [(key, _js_get(source, key)) for key in _js_own_property_names(source)]


def _js_ob_json_keys(obj):
    """The keys `JSON.stringify` writes for `obj` (a `_JsObj` or class instance with a side record,
    or a class instance): its own enumerable string keys."""
    if obj._js_side is not None:
        return _js_ob_own_keys(obj, True, False, True)
    return _js_own_property_names(obj)


def _js_ob_in(key, obj):
    """`key in obj` for a value with a side record: own keys, then `Object.prototype`'s names."""
    if _js_ob_own(obj, key) is not None:
        return True
    if type(obj) is _JsObj and obj._js_proto is not _JS_OBJECT_PROTOTYPE:
        # J105-PM1 (object model 5.1): along the chain.
        return _js_ob_chain_has(obj._js_proto, key)
    return type(key) is str and key in _JS_OBJECT_PROTO_NAMES


# ---------------------------------------------------------------- [[Get]], [[Set]], [[Delete]]


def _js_ob_get(obj, key, receiver):
    """[[Get]] of `obj` (a `_JsObj` or a class instance with a side record, or any object for a
    symbol key) with a getter run as `receiver`'s: own, then `Object.prototype` (no symbol there)."""
    if type(key) is not _JsSymbol and type(key) is not str:
        key = _js_str(key)
    kind = type(obj)
    if kind is _JsObj or isinstance(obj, _JS_OBJECT_CLASS):
        side = obj._js_side
        if side is not None:
            prop = side.props.get(key)
            if prop is not None:
                if prop.accessor:
                    return _JS_UNDEFINED if prop.get is _JS_UNDEFINED else _js_ob_call(prop.get, receiver, ())
                if kind is _JsObj:
                    return prop.value
                return obj.__dict__.get(key, _JS_UNDEFINED)
        if kind is _JsObj:
            proto = obj._js_proto
            if type(key) is str and dict.__contains__(obj, key):
                return dict.__getitem__(obj, key)
            if proto is not _JS_OBJECT_PROTOTYPE:
                # J105-PM1 (object model 5.1): along the chain, a getter run as the receiver's.
                if key == "__proto__" and _js_ob_chain_find(proto, key) is None:
                    # `Object.prototype`'s `__proto__` getter, where the chain reaches it.
                    return proto if _js_ob_chain_ends_at_object(proto) else _JS_UNDEFINED
                return _js_ob_chain_get(proto, key, receiver)
            if type(key) is _JsSymbol:
                return _JS_UNDEFINED
            if key == "__proto__":
                return proto
            if key in _JS_OBJECT_PROTO_NAMES:
                raise _js_inherited(key)
            return _JS_UNDEFINED
        if type(key) is _JsSymbol:
            return _js_ob_class_symbol(obj, key)
        return _js_object_get(obj, key)
    return _js_get(obj, key)


def _js_ob_class_symbol(obj, key):
    """A symbol-keyed read of a class instance with no own such property: a well-known protocol
    the class implements in Python (J105-SY1's `__iter__`) is a method JS answers, which the subset
    does not hand out; anything else is `undefined` (an instance inherits no symbol)."""
    if key is _JS_SYM_ITERATOR and any("__iter__" in k.__dict__ for k in type(obj).__mro__):
        raise TypeError("crabpot: reading the method [Symbol.iterator] as a value is outside the subset")
    return _JS_UNDEFINED


def _js_ob_get_own_value(obj, key):
    """The value of `obj`'s own property `key`, a getter run (`_js_own_callable`'s question)."""
    prop = _js_ob_own(obj, key)
    if prop is None:
        return None
    if prop.accessor:
        return _JS_UNDEFINED if prop.get is _JS_UNDEFINED else _js_ob_call(prop.get, obj, ())
    return prop.value


def _js_ob_put(obj, key, value, receiver=None):
    """[[Set]] in strict code (5.1 without a chain): an own data property is written unless it is
    read-only; an own accessor runs its setter (`this` = the object) or throws without one; a new
    key is added unless the object is not extensible. A plain `dict` meeting a symbol key follows
    rule R."""
    if type(key) is not _JsSymbol and type(key) is not str:
        key = _js_str(key)
    kind = type(obj)
    if kind is _JsObj:
        side = obj._js_side
        if side is not None and _JS_ARGUMENTS_OBJECTS.get(id(obj)) is obj:
            _js_ob_arguments_write()
        if key == "__proto__" and (side is None or key not in side.props) and not dict.__contains__(obj, key):
            # J105-PM1 (object model 5.6, o35): `Object.prototype`'s `__proto__` setter, where the
            # chain reaches it: a primitive is ignored; else the prototype changes.
            if _js_ob_chain_ends_at_object(obj._js_proto):
                if value is None or _js_ob_is_object(value):
                    _js_ob_set_proto(obj, value)
                return
        if side is None and type(key) is str and (
            obj._js_proto is _JS_OBJECT_PROTOTYPE or dict.__contains__(obj, key)
        ):
            dict.__setitem__(obj, key, value)
            return
        if obj._js_proto is not _JS_OBJECT_PROTOTYPE and (side is None or key not in side.props) and not (
            type(key) is str and dict.__contains__(obj, key)
        ):
            # J105-PM1 (object model 5.1, o38, o69): an inherited setter runs with `this` = the
            # object, an inherited read-only property refuses the write; else an own property.
            found = _js_ob_chain_find(obj._js_proto, key)
            if found is not None:
                inherited = found[1]
                if inherited.accessor:
                    if inherited.set is _JS_UNDEFINED:
                        raise _JsTypeError(
                            f"Cannot set property {_js_ob_key_text(key)} of #<Object> which has only a getter"
                        )
                    _js_ob_call(inherited.set, obj if receiver is None else receiver, (value,))
                    return
                if not inherited.writable:
                    raise _JsTypeError(
                        f"Cannot assign to read only property '{_js_ob_key_text(key)}' of object '#<Object>'"
                    )
            if side is None and type(key) is str:
                dict.__setitem__(obj, key, value)
                return
        if side is None:
            side = _js_ob_side(obj)
        prop = side.props.get(key)
        if prop is not None:
            if prop.accessor:
                if prop.set is _JS_UNDEFINED:
                    raise _JsTypeError(
                        f"Cannot set property {_js_ob_key_text(key)} of #<Object> which has only a getter"
                    )
                _js_ob_call(prop.set, obj if receiver is None else receiver, (value,))
                return
            if not prop.writable:
                raise _JsTypeError(
                    f"Cannot assign to read only property '{_js_ob_key_text(key)}' of object '#<Object>'"
                )
            prop.value = value
            return
        if type(key) is str and key in obj:
            dict.__setitem__(obj, key, value)
            return
        if not side.extensible:
            raise _JsTypeError(f"Cannot add property {_js_ob_key_text(key)}, object is not extensible")
        side.order.append(key)
        if type(key) is str:
            dict.__setitem__(obj, key, value)
        else:
            side.props[key] = _JsObProp(False, value, None, None, True, True, True)
        return
    if isinstance(obj, _JS_OBJECT_CLASS):
        if type(key) is str and obj._js_side is None:
            _js_put(obj, key, value)
            return
        _js_ob_side(obj)
        _js_ob_setattr(obj, key, value)
        return
    if obj is None or obj is _JS_UNDEFINED:
        raise _JsTypeError(f"Cannot set properties of {_js_str(obj)} (setting '{_js_ob_key_text(key)}')")
    if key == "__proto__" and type(obj) is dict:
        # J105-PM1 (object model 5.6, rule R): a primitive is ignored, `Object.prototype` changes
        # nothing; any other prototype on a plain dict stops loudly.
        if value is _JS_OBJECT_PROTOTYPE or not (value is None or _js_ob_is_object(value)):
            return
        raise _js_ob_rule_r()
    if type(key) is _JsSymbol:
        if isinstance(obj, dict):
            if _JS_FROZEN and id(obj) in _JS_FROZEN:
                raise _JsTypeError(f"Cannot add property {_js_symbol_text(key)}, object is not extensible")
            raise _js_ob_rule_r()
        raise TypeError("crabpot: a symbol-keyed write on this value is outside the subset")
    _js_put(obj, key, value)


def _js_ob_setattr(obj, key, value):
    """`obj.key = value` on a class instance with a side record (its `__setattr__`, and `_js_put`):
    a read-only property throws, an accessor runs its setter, a new key on a non-extensible
    instance throws, anything else is the attribute (a new key joins the own-key order)."""
    side = obj._js_side
    prop = side.props.get(key)
    if prop is not None:
        if prop.accessor:
            if prop.set is _JS_UNDEFINED:
                raise _JsTypeError(
                    f"Cannot set property {_js_ob_key_text(key)} of #<{obj._js_name}> which has only a getter"
                )
            _js_ob_call(prop.set, obj, (value,))
            return
        if not prop.writable:
            raise _JsTypeError(
                f"Cannot assign to read only property '{_js_ob_key_text(key)}' of object '{_js_ob_instance_text(obj)}'"
            )
        if type(key) is str:
            object.__setattr__(obj, key, value)
        else:
            prop.value = value
        return
    if type(key) is str and key in obj.__dict__:
        object.__setattr__(obj, key, value)
        return
    if type(key) is str and key[:1] == "_" and key not in _js_class_names(type(obj), "_js_own"):
        # A Python-side attribute of the runtime (none is a JS property): set as it is.
        object.__setattr__(obj, key, value)
        return
    if not side.extensible:
        raise _JsTypeError(f"Cannot add property {_js_ob_key_text(key)}, object is not extensible")
    side.order.append(key)
    if type(key) is str:
        object.__setattr__(obj, key, value)
    else:
        side.props[key] = _JsObProp(False, value, None, None, True, True, True)


def _js_ob_instance_text(obj):
    if isinstance(obj, _JS_ERROR_CLASS):
        return _js_error_text_quiet(obj)
    return f"#<{obj._js_name}>"


def _js_ob_getattr(obj, prop):
    """`_JsObject.__getattr__` of an instance's own accessor `prop`: its getter run with `this` =
    the instance (`undefined` without one)."""
    return _JS_UNDEFINED if prop.get is _JS_UNDEFINED else _js_ob_call(prop.get, obj, ())


def _js_ob_delete(obj, key):
    """`delete obj[key]` in strict code: a configurable own property is removed (true), a
    non-configurable one throws, a missing one is true."""
    if type(obj) is _JsObj and _JS_ARGUMENTS_OBJECTS.get(id(obj)) is obj:
        _js_ob_arguments_write()
    if type(key) is not _JsSymbol and type(key) is not str:
        key = _js_str(key)
    kind = type(obj)
    if kind is _JsObj and obj._js_side is not None:
        side = obj._js_side
        prop = side.props.get(key)
        if prop is not None:
            if not prop.configurable:
                raise _JsTypeError(f"Cannot delete property '{_js_ob_key_text(key)}' of #<Object>")
            del side.props[key]
            side.order.remove(key)
            return True
        if type(key) is str and key in obj:
            dict.__delitem__(obj, key)
            side.order.remove(key)
        return True
    if isinstance(obj, dict):
        if type(key) is _JsSymbol:
            return True
        return _js_delete(obj, key)
    if isinstance(obj, _JS_OBJECT_CLASS) and obj._js_side is not None:
        side = obj._js_side
        prop = side.props.get(key)
        if prop is not None and not prop.configurable:
            raise _JsTypeError(f"Cannot delete property '{_js_ob_key_text(key)}' of {_js_ob_instance_text(obj)}")
        raise TypeError("crabpot: delete on a class instance is outside the subset")
    if obj is None or obj is _JS_UNDEFINED:
        raise _JsTypeError("Cannot convert undefined or null to object")
    raise TypeError("crabpot: delete on anything but a plain object is outside the subset")


# ---------------------------------------------------------------- descriptors (3.1, 3.2)


class _JsObDesc:
    """A Property Descriptor record (ECMA-262 6.2.6): each field is `_JS_OB_ABSENT` when absent."""

    __slots__ = ("value", "writable", "get", "set", "enumerable", "configurable")

    def __init__(self):
        self.value = self.writable = self.get = self.set = _JS_OB_ABSENT
        self.enumerable = self.configurable = _JS_OB_ABSENT

    def is_accessor(self):
        return self.get is not _JS_OB_ABSENT or self.set is not _JS_OB_ABSENT

    def is_data(self):
        return self.value is not _JS_OB_ABSENT or self.writable is not _JS_OB_ABSENT


class _JsObAbsent:
    __slots__ = ()


_JS_OB_ABSENT: _Final = _JsObAbsent()


def _js_ob_has_property(obj, key):
    """HasProperty of a descriptor object's field name: own, then `Object.prototype` (which has none
    of the six fields)."""
    if type(obj) is dict:
        return key in obj
    return _js_ob_own(obj, key) is not None


def _js_ob_to_descriptor(desc):
    """ToPropertyDescriptor(desc) (ECMA-262 6.2.6.5), V8's texts (o04)."""
    if not _js_ob_is_object(desc):
        raise _JsTypeError(f"Property description must be an object: {_js_ob_text(desc)}")
    out = _JsObDesc()
    read = (lambda k: desc[k]) if type(desc) is dict else (lambda k: _js_ob_get(desc, k, desc))
    if _js_ob_has_property(desc, "enumerable"):
        out.enumerable = _js_truthy(read("enumerable"))
    if _js_ob_has_property(desc, "configurable"):
        out.configurable = _js_truthy(read("configurable"))
    if _js_ob_has_property(desc, "value"):
        out.value = read("value")
    if _js_ob_has_property(desc, "writable"):
        out.writable = _js_truthy(read("writable"))
    if _js_ob_has_property(desc, "get"):
        getter = read("get")
        if getter is not _JS_UNDEFINED and not _js_ob_callable(getter):
            raise _JsTypeError(f"Getter must be a function: {_js_ob_text(getter)}")
        out.get = getter
    if _js_ob_has_property(desc, "set"):
        setter = read("set")
        if setter is not _JS_UNDEFINED and not _js_ob_callable(setter):
            raise _JsTypeError(f"Setter must be a function: {_js_ob_text(setter)}")
        out.set = setter
    if out.is_accessor() and out.is_data():
        raise _JsTypeError(
            "Invalid property descriptor. Cannot both specify accessors and a value or writable"
            f" attribute, {_js_ob_text(desc)}"
        )
    return out


def _js_ob_callable(value):
    return _js_typeof(value) == "function"


def _js_ob_same_value(a, b):
    return _js_object_is(a, b)


def _js_ob_validate_and_apply(current, desc, extensible, key):
    """ValidateAndApplyPropertyDescriptor (ECMA-262 10.1.6.3) without writing: the property the
    define leaves (`current` itself when nothing changes, else a new `_JsObProp`), or a TypeError
    with V8's text."""
    text = _js_ob_key_text(key)
    if current is None:
        if not extensible:
            raise _JsTypeError(f"Cannot define property {text}, object is not extensible")
        enumerable = desc.enumerable is True
        configurable = desc.configurable is True
        if desc.is_accessor():
            return _JsObProp(
                True,
                _JS_UNDEFINED,
                _JS_UNDEFINED if desc.get is _JS_OB_ABSENT else desc.get,
                _JS_UNDEFINED if desc.set is _JS_OB_ABSENT else desc.set,
                False,
                enumerable,
                configurable,
            )
        return _JsObProp(
            False,
            _JS_UNDEFINED if desc.value is _JS_OB_ABSENT else desc.value,
            None,
            None,
            desc.writable is True,
            enumerable,
            configurable,
        )
    if not current.configurable:
        bad = desc.configurable is True or (
            desc.enumerable is not _JS_OB_ABSENT and desc.enumerable != current.enumerable
        )
        if not bad and (desc.is_accessor() or desc.is_data()) and desc.is_accessor() != current.accessor:
            bad = True
        if not bad and current.accessor:
            bad = (desc.get is not _JS_OB_ABSENT and not _js_ob_same_value(desc.get, current.get)) or (
                desc.set is not _JS_OB_ABSENT and not _js_ob_same_value(desc.set, current.set)
            )
        elif not bad and not current.writable:
            bad = desc.writable is True or (
                desc.value is not _JS_OB_ABSENT and not _js_ob_same_value(desc.value, current.value)
            )
        if bad:
            raise _JsTypeError(f"Cannot redefine property: {text}")
    enumerable = current.enumerable if desc.enumerable is _JS_OB_ABSENT else desc.enumerable
    configurable = current.configurable if desc.configurable is _JS_OB_ABSENT else desc.configurable
    if desc.is_accessor() and not current.accessor:
        return _JsObProp(
            True,
            _JS_UNDEFINED,
            _JS_UNDEFINED if desc.get is _JS_OB_ABSENT else desc.get,
            _JS_UNDEFINED if desc.set is _JS_OB_ABSENT else desc.set,
            False,
            enumerable,
            configurable,
        )
    if desc.is_data() and current.accessor:
        return _JsObProp(
            False,
            _JS_UNDEFINED if desc.value is _JS_OB_ABSENT else desc.value,
            None,
            None,
            desc.writable is True,
            enumerable,
            configurable,
        )
    if current.accessor:
        return _JsObProp(
            True,
            _JS_UNDEFINED,
            current.get if desc.get is _JS_OB_ABSENT else desc.get,
            current.set if desc.set is _JS_OB_ABSENT else desc.set,
            False,
            enumerable,
            configurable,
        )
    return _JsObProp(
        False,
        current.value if desc.value is _JS_OB_ABSENT else desc.value,
        None,
        None,
        current.writable if desc.writable is _JS_OB_ABSENT else desc.writable,
        enumerable,
        configurable,
    )


def _js_ob_plain(prop):
    return not prop.accessor and prop.writable and prop.enumerable and prop.configurable


def _js_ob_define(obj, key, desc, throw):
    """[[DefineOwnProperty]](obj, key, desc): True when done; on a refusal a TypeError when `throw`
    (Object.defineProperty), else False (Reflect.defineProperty). Every receiver kind of 2.3-2.5
    and 3.7; any other stops loudly."""
    if type(obj) is _JsObj and _JS_ARGUMENTS_OBJECTS.get(id(obj)) is obj:
        _js_ob_arguments_write()
    kind = type(obj)
    try:
        if kind is _JsObj:
            side = obj._js_side
            current = _js_ob_own(obj, key)
            extensible = True if side is None else side.extensible
            result = _js_ob_validate_and_apply(current, desc, extensible, key)
            if result is current:
                return True
            if type(key) is str and _js_ob_plain(result) and (side is None or key not in side.props):
                # Still plain (or new and plain): the dict storage, in insertion order.
                if side is not None and key not in obj:
                    side.order.append(key)
                dict.__setitem__(obj, key, result.value)
                return True
            side = _js_ob_side(obj)
            if current is None:
                side.order.append(key)
            elif type(key) is str and key in obj:
                dict.__delitem__(obj, key)
            if type(key) is str and _js_ob_plain(result):
                del side.props[key]
                dict.__setitem__(obj, key, result.value)
                # A plain property keeps its place in the dict relative to the others only by
                # insertion: rebuild the plain part in the full order.
                _js_ob_reorder(obj, side)
                return True
            side.props[key] = result
            return True
        if kind is dict or isinstance(obj, dict):
            return _js_ob_rule_r_define(obj, key, desc)
        if (
            key == "name"
            and isinstance(obj, type)
            and (_js_ob_issubclass(obj) or issubclass(obj, _JS_ERROR_CLASS))
            and type(desc.value) is str
            and desc.get is _JS_OB_ABSENT
            and desc.set is _JS_OB_ABSENT
            and desc.writable in (_JS_OB_ABSENT, False)
            and desc.enumerable in (_JS_OB_ABSENT, False)
            and desc.configurable in (_JS_OB_ABSENT, True)
        ):
            # J105-PM2 (6.6): a class's `name` (not writable, not enumerable, configurable) given a
            # string value; any other redefinition of a class property stays outside the subset.
            obj._js_name = desc.value
            return True
        if kind is _js_types.FunctionType:
            # J105-PM1 (object model 6.7): a function's property table; its face keeps `name` and
            # `length` (redefining those stays outside the subset).
            if key == "name" or key == "length":
                # J105-PM2 (o48): `name` / `length` are own data properties (not writable, not
                # enumerable, configurable) whose value is the face's until one is defined.
                holder = _js_ob_fn_holder(obj, True)
                if _js_ob_own(holder, key) is None:
                    side = _js_ob_side(holder)
                    side.order.append(key)
                    side.props[key] = _JsObProp(False, _js_function_face(obj, key), None, None, False, False, True)
                return _js_ob_define(holder, key, desc, throw)
            if key == "prototype":
                if not _js_is_ctor(obj):
                    raise TypeError("crabpot: defining 'prototype' of a function not known as a constructor is outside the subset")
                _js_ob_fn_prototype(obj)
            return _js_ob_define(_js_ob_fn_holder(obj, True), key, desc, throw)
        if isinstance(obj, _JS_OBJECT_CLASS):
            return _js_ob_define_instance(obj, key, desc)
        if isinstance(obj, list):
            return _js_ob_define_array(obj, key, desc)
    except _JsTypeError:
        if throw:
            raise
        return False
    raise TypeError(f"crabpot: a property definition on {_js_ob_kind(obj)} is outside the subset")


def _js_ob_reorder(obj, side):
    """Put `obj`'s plain properties back in their own-key order after one of them returned to the
    dict storage (a non-plain property redefined as plain keeps its position, o66)."""
    plain = {k: dict.__getitem__(obj, k) for k in side.order if type(k) is str and k not in side.props}
    dict.clear(obj)
    dict.update(obj, plain)


def _js_ob_rule_r_define(obj, key, desc):
    """Rule R (2.3): a define on a plain `dict` (or a null-prototype object) the compiler did not
    promote, every own key of which is a plain data property (a frozen one read-only and not
    configurable, the object not extensible)."""
    frozen = _JS_FROZEN and id(obj) in _JS_FROZEN
    current = _js_ob_own(obj, key)
    result = _js_ob_validate_and_apply(current, desc, not frozen, key)
    if result is current:
        return True
    if type(key) is str and _js_ob_plain(result) and not frozen:
        if key == "__proto__" or type(obj) is dict or type(obj) is _JsNullProto:
            dict.__setitem__(obj, key, result.value)
            return True
    if frozen and current is not None and not current.accessor and not result.accessor and (
        _js_ob_same_value(result.value, current.value) and not result.writable
        and not result.configurable and result.enumerable == current.enumerable
    ):
        return True
    raise _js_ob_rule_r()


def _js_ob_define_instance(obj, key, desc):
    """A define on a compiled class instance (2.5): the side record holds the flags (and an
    accessor); a data property's value stays the instance attribute."""
    side = obj._js_side
    current = _js_ob_own(obj, key)
    extensible = obj._js_frozen is not True if side is None else side.extensible
    result = _js_ob_validate_and_apply(current, desc, extensible, key)
    if result is current:
        return True
    if type(key) is str and key[:1] == "_" and key not in _js_class_names(type(obj), "_js_own"):
        raise TypeError(f"crabpot: defining {key!r} on an instance is outside the subset")
    if side is None and type(key) is str and _js_ob_plain(result):
        object.__setattr__(obj, key, result.value)
        return True
    side = _js_ob_side(obj)
    if current is None:
        side.order.append(key)
    if result.accessor:
        if type(key) is str:
            obj.__dict__.pop(key, None)
        side.props[key] = result
        return True
    if type(key) is str:
        object.__setattr__(obj, key, result.value)
        if _js_ob_plain(result) and not isinstance(obj, _JS_ERROR_CLASS):
            side.props.pop(key, None)
            return True
        result.value = _JS_UNDEFINED
    side.props[key] = result
    return True


def _js_ob_define_array(obj, key, desc):
    """3.7: a define on an array that leaves an ordinary element (an index within it, or exactly
    its length: an append) is the index write; one that changes nothing is done; any other
    descriptor on an array stops loudly (1.3)."""
    if type(obj) not in (list, _JS_HOLEY_CLASS):
        raise TypeError(f"crabpot: a property definition on {type(obj).__name__} is outside the subset")
    current = _js_ob_own(obj, key)
    frozen = id(obj) in _JS_FROZEN
    result = _js_ob_validate_and_apply(current, desc, not frozen, key)
    if result is current:
        return True
    if type(key) is str and key != "length" and _js_ob_plain(result) and not frozen:
        index = _js_index_key(key)
        if index is not None and _js_str(index) == key and index <= len(obj):
            _js_put(obj, index, result.value)
            return True
    if key == "length" and current is not None and not result.accessor and result.writable == current.writable and (
        result.enumerable == current.enumerable and result.configurable == current.configurable
    ):
        _js_put(obj, "length", result.value)
        return True
    raise TypeError("crabpot: a non-default descriptor on an array is outside the subset")


def _js_ob_define_property(obj=_JS_UNDEFINED, key=_JS_UNDEFINED, desc=_JS_UNDEFINED):
    """`Object.defineProperty(obj, key, desc)`: the object, or V8's TypeError."""
    if not _js_ob_is_object(obj):
        raise _JsTypeError("Object.defineProperty called on non-object")
    key = _js_ob_key(key)
    _js_ob_define(obj, key, _js_ob_to_descriptor(desc), True)
    return obj


def _js_ob_define_properties(obj=_JS_UNDEFINED, props=_JS_UNDEFINED):
    """`Object.defineProperties(obj, props)`: every descriptor read first (each own enumerable key
    of ToObject(props), in key order), then each defined in turn; a refusal part-way leaves the
    earlier ones defined (o13)."""
    if not _js_ob_is_object(obj):
        raise _JsTypeError("Object.defineProperties called on non-object")
    if props is None or props is _JS_UNDEFINED:
        raise _JsTypeError("Cannot convert undefined or null to object")
    descriptors = []
    for key in _js_ob_own_keys(props, True, True, False):
        prop = _js_ob_own(props, key)
        if prop is not None and prop.enumerable:
            descriptors.append((key, _js_ob_to_descriptor(_js_ob_get(props, key, props))))
    for key, desc in descriptors:
        _js_ob_define(obj, key, desc, True)
    return obj


def _js_ob_from_descriptor(prop):
    """FromPropertyDescriptor: a fresh plain object, `value, writable` or `get, set`, then
    `enumerable, configurable`, each an own data property."""
    if prop.accessor:
        return {
            "get": prop.get,
            "set": prop.set,
            "enumerable": prop.enumerable,
            "configurable": prop.configurable,
        }
    return {
        "value": prop.value,
        "writable": prop.writable,
        "enumerable": prop.enumerable,
        "configurable": prop.configurable,
    }


def _js_ob_to_object(obj):
    if obj is None or obj is _JS_UNDEFINED:
        raise _JsTypeError("Cannot convert undefined or null to object")
    return obj


def _js_ob_get_own_property_descriptor(obj=_JS_UNDEFINED, key=_JS_UNDEFINED):
    """`Object.getOwnPropertyDescriptor(obj, key)`: a fresh descriptor object, or `undefined`."""
    _js_ob_to_object(obj)
    prop = _js_ob_own(obj, _js_ob_key(key))
    return _JS_UNDEFINED if prop is None else _js_ob_from_descriptor(prop)


def _js_ob_get_own_property_descriptors(obj=_JS_UNDEFINED):
    """`Object.getOwnPropertyDescriptors(obj)`: every own key (symbols too) to its descriptor; a
    `_JsObj` when a symbol key is among them (a `dict` holds none)."""
    _js_ob_to_object(obj)
    keys = _js_ob_own_keys(obj, True, True, False)
    pairs = [(key, _js_ob_from_descriptor(_js_ob_own(obj, key))) for key in keys]
    if any(type(k) is _JsSymbol for k, _ in pairs):
        return _js_ob_build(*pairs)
    return dict(pairs)


def _js_ob_get_own_property_names(obj=_JS_UNDEFINED):
    """`Object.getOwnPropertyNames(obj)`: every own string key, the non-enumerable ones too."""
    _js_ob_to_object(obj)
    return _js_ob_own_keys(obj, True, False, False)


def _js_ob_get_own_property_symbols(obj=_JS_UNDEFINED):
    """`Object.getOwnPropertySymbols(obj)`: every own symbol key, in insertion order."""
    _js_ob_to_object(obj)
    return _js_ob_own_keys(obj, False, True, False)


# ---------------------------------------------------------------- integrity levels (3.5)


def _js_ob_freeze(obj):
    """`Object.freeze` of a `_JsObj` or a class instance with a side record: every own property
    made non-configurable (a data one read-only too), the object not extensible."""
    side = _js_ob_side(obj)
    _js_ob_set_level(obj, side, True)
    return obj


def _js_ob_set_level(obj, side, frozen):
    for key in list(side.order):
        prop = _js_ob_own(obj, key)
        if prop is None:
            continue
        if type(obj) is _JsObj and type(key) is str and key not in side.props:
            dict.__delitem__(obj, key)
            prop = _JsObProp(False, prop.value, None, None, True, True, True)
        elif key not in side.props:
            prop = _JsObProp(False, _JS_UNDEFINED, None, None, True, prop.enumerable, True)
        prop.configurable = False
        if frozen and not prop.accessor:
            prop.writable = False
        side.props[key] = prop
    side.extensible = False


def _js_ob_test_level(obj, frozen):
    """TestIntegrityLevel: not extensible, and every own property non-configurable (a data one
    read-only too, for `frozen`)."""
    if not _js_ob_is_object(obj):
        return True
    if isinstance(obj, dict) and not (type(obj) is _JsObj and obj._js_side is not None):
        if _JS_FROZEN and id(obj) in _JS_FROZEN:
            return True
        return False
    if isinstance(obj, _JS_OBJECT_CLASS) and obj._js_side is None:
        return obj._js_frozen is True
    if type(obj) is _JsObj or isinstance(obj, _JS_OBJECT_CLASS):
        side = obj._js_side
        if side.extensible:
            return False
        for key in side.order:
            prop = _js_ob_own(obj, key)
            if prop is None:
                continue
            if prop.configurable or (frozen and not prop.accessor and prop.writable):
                return False
        return True
    if isinstance(obj, list):
        return id(obj) in _JS_FROZEN
    raise TypeError(f"crabpot: the integrity level of {_js_ob_kind(obj)} is outside the subset")


def _js_ob_is_frozen(obj=_JS_UNDEFINED):
    return _js_ob_test_level(obj, True)


def _js_ob_is_sealed(obj=_JS_UNDEFINED):
    """`Object.isSealed(obj)`: a primitive is; a plain object is when frozen."""
    return _js_ob_test_level(obj, False)


def _js_ob_seal(obj=_JS_UNDEFINED):
    """`Object.seal(obj)`: every own property non-configurable, the object not extensible; a
    primitive is answered as it is. A plain `dict` follows rule R."""
    if not _js_ob_is_object(obj):
        return obj
    if type(obj) is _JsObj or isinstance(obj, _JS_OBJECT_CLASS):
        _js_ob_set_level(obj, _js_ob_side(obj), False)
        return obj
    if isinstance(obj, dict) and _JS_FROZEN and id(obj) in _JS_FROZEN:
        return obj
    if isinstance(obj, (dict, list)):
        raise _js_ob_rule_r()
    raise TypeError(f"crabpot: Object.seal of {_js_ob_kind(obj)} is outside the subset")


def _js_ob_prevent_extensions(obj=_JS_UNDEFINED, throw=True):
    """`Object.preventExtensions(obj)`: no property can be added any more."""
    if not _js_ob_is_object(obj):
        if throw:
            return obj
        raise _JsTypeError("Reflect.preventExtensions called on non-object")
    if type(obj) is _JsObj or isinstance(obj, _JS_OBJECT_CLASS):
        _js_ob_side(obj).extensible = False
        return obj if throw else True
    if isinstance(obj, (dict, list)) and _JS_FROZEN and id(obj) in _JS_FROZEN:
        return obj if throw else True
    if isinstance(obj, (dict, list)):
        raise _js_ob_rule_r()
    raise TypeError(f"crabpot: Object.preventExtensions of {_js_ob_kind(obj)} is outside the subset")


def _js_ob_is_extensible(obj=_JS_UNDEFINED):
    """`Object.isExtensible(obj)`: a primitive is not; an object until frozen, sealed or made
    non-extensible."""
    if not _js_ob_is_object(obj):
        return False
    if type(obj) is _JsObj or isinstance(obj, _JS_OBJECT_CLASS):
        side = obj._js_side
        if side is None:
            return not (isinstance(obj, _JS_OBJECT_CLASS) and obj._js_frozen is True)
        return side.extensible
    if isinstance(obj, (dict, list)):
        return not (_JS_FROZEN and id(obj) in _JS_FROZEN)
    if isinstance(obj, (_JsMap, _JsSet, _JsRegExp)):
        return True
    raise TypeError(f"crabpot: Object.isExtensible of {_js_ob_kind(obj)} is outside the subset")


# ---------------------------------------------------------------- promoted literals (2.3)

# J105-PM1: the marker key of a literal's `__proto__: v` in a `_js_ob_build` pair.
_JS_OB_PROTO_KEY: _Final = _JsObAbsent()


def _js_ob_build(*pairs):
    """A promoted object literal (rule P) whose keys may be symbols or that spreads: a `_JsObj` of
    `pairs`, each `(key, value)` in source order (a repeated key keeps its first position and its
    last value, as CreateDataPropertyOrThrow does)."""
    obj = _JsObj()
    for key, value in pairs:
        if key is _JS_OB_PROTO_KEY:
            # J105-PM1 (object model 5.6, o34): `__proto__: v` sets the prototype to an object or
            # `null`; any other value leaves `Object.prototype`.
            if value is None or _js_ob_is_object(value):
                obj._js_proto = value
            continue
        if type(key) is _JsSymbol:
            side = _js_ob_side(obj)
            prop = side.props.get(key)
            if prop is None:
                side.order.append(key)
                side.props[key] = _JsObProp(False, value, None, None, True, True, True)
            else:
                prop.value = value
        else:
            if type(key) is not str:
                key = _js_str(key)
            if key not in obj and obj._js_side is not None:
                obj._js_side.order.append(key)
            dict.__setitem__(obj, key, value)
    return obj


def _js_ob_iterate(obj):
    """J105-RF1 (object model 4.3): the values an own `@@iterator` method of `obj` yields, a step at
    a time (GetIterator, then IteratorStep until `done`); `None` when the method is not a function
    (the caller words V8's `not iterable`)."""
    method = _js_ob_get(obj, _JS_SYM_ITERATOR, obj)
    if not _js_ob_callable(method):
        return None
    iterator = _js_ob_call(method, obj, ())
    if not _js_ob_is_object(iterator):
        raise _JsTypeError("Result of the Symbol.iterator method is not an object")
    step = _js_get(iterator, "next")
    return _js_ob_steps(iterator, step)


def _js_ob_steps(iterator, step):
    while True:
        result = _js_ob_call(step, iterator, ())
        if not _js_ob_is_object(result):
            raise _JsTypeError(f"Iterator result {_js_ob_text(result)} is not an object")
        if _js_truthy(_js_get(result, "done")):
            return
        yield _js_get(result, "value")


# ---------------------------------------------------------------- builtin symbol-keyed methods (4.3)


class _JsObBuiltinMethod:
    """A builtin prototype's symbol-keyed method read as a value (`[][Symbol.iterator]`,
    `new Date()[Symbol.toPrimitive]`): one value per prototype and symbol, so two reads compare
    equal, and `typeof` is `function`; calling it is outside the subset."""

    __slots__ = ("_js_label",)

    def __init__(self, label):
        self._js_label = label

    def __call__(self, *args):
        raise TypeError(f"crabpot: calling {self._js_label} read as a value is outside the subset")

    def __repr__(self):
        return self._js_label


_JS_OB_BUILTIN_METHODS: _Final = {}


def _js_ob_builtin_method(obj, key):
    """The one `_JsObBuiltinMethod` of `obj`'s prototype for `key`."""
    if isinstance(obj, list):
        proto = "Array"
    elif isinstance(obj, str):
        proto = "String"
    elif isinstance(obj, _JsMap):
        proto = "Map"
    elif isinstance(obj, _JsSet):
        proto = "Set"
    elif isinstance(obj, _JsRegExp):
        proto = "RegExp"
    elif type(obj) is _JsSymbol:
        proto = "Symbol"
    elif callable(obj):
        proto = "Function"
    else:
        proto = type(obj).__name__
    label = f"{proto}.prototype[{key.description}]"
    method = _JS_OB_BUILTIN_METHODS.get(label)
    if method is None:
        method = _JS_OB_BUILTIN_METHODS[label] = _JsObBuiltinMethod(label)
    return method


# ---------------------------------------------------------------- Symbol as a value (4.1)


_JS_OB_WELL_KNOWN: _Final = {
    "asyncDispose": _JS_SYM_ASYNC_DISPOSE,
    "asyncIterator": _JS_SYM_ASYNC_ITERATOR,
    "dispose": _JS_SYM_DISPOSE,
    "hasInstance": _JS_SYM_HAS_INSTANCE,
    "isConcatSpreadable": _JS_SYM_IS_CONCAT_SPREADABLE,
    "iterator": _JS_SYM_ITERATOR,
    "match": _JS_SYM_MATCH,
    "matchAll": _JS_SYM_MATCH_ALL,
    "replace": _JS_SYM_REPLACE,
    "search": _JS_SYM_SEARCH,
    "species": _JS_SYM_SPECIES,
    "split": _JS_SYM_SPLIT,
    "toPrimitive": _JS_SYM_TO_PRIMITIVE,
    "toStringTag": _JS_SYM_TO_STRING_TAG,
    "unscopables": _JS_SYM_UNSCOPABLES,
}


def _js_ob_symbol_key_for(symbol=_JS_UNDEFINED):
    """`Symbol.keyFor(symbol)`: the registry key, or `undefined`; a non-symbol is V8's TypeError."""
    if type(symbol) is not _JsSymbol:
        raise _JsTypeError(f"{_js_ob_text(symbol)} is not a symbol")
    key = symbol.description
    if type(key) is str and _JS_SYMBOL_REGISTRY.get(key) is symbol:
        return key
    return _JS_UNDEFINED


@_mypyc_attr(native_class=False)
class _JsObSymbolFn:
    """`Symbol` read as a value (4.1): a function (`typeof` is `function`, its `name` `Symbol`,
    `length` 0) whose call is `Symbol(description)`; `new` of it is V8's TypeError (the lowering
    never writes one). Its members read at run time are the rows' values."""

    __slots__ = ()

    def __call__(self, description=_JS_UNDEFINED, *_rest):
        return _js_symbol(description)

    def _js_read(self, key):
        if type(key) is str:
            if key in _JS_OB_WELL_KNOWN:
                return _JS_OB_WELL_KNOWN[key]
            if key == "for":
                return _js_symbol_for
            if key == "keyFor":
                return _js_ob_symbol_key_for
            if key == "name":
                return "Symbol"
            if key == "length":
                return 0
            if key in ("prototype", "constructor") or key in _JS_OBJECT_PROTO_NAMES or key in (
                "call", "apply", "bind"
            ):
                raise TypeError(f"crabpot: reading {key!r} of Symbol is outside the subset")
            return _JS_UNDEFINED
        if key is _JS_SYM_HAS_INSTANCE:
            raise TypeError("crabpot: reading the method [Symbol.hasInstance] as a value is outside the subset")
        return _JS_UNDEFINED


_JS_OB_SYMBOL: _Final = _JsObSymbolFn()


# ---------------------------------------------------------------- Reflect (3.6)


def _js_ob_needs_object(method, obj):
    if not _js_ob_is_object(obj):
        raise _JsTypeError(f"Reflect.{method} called on non-object")


def _js_ob_reflect_own_keys(obj=_JS_UNDEFINED):
    _js_ob_needs_object("ownKeys", obj)
    return _js_ob_own_keys(obj, True, True, False)


def _js_ob_reflect_get(obj=_JS_UNDEFINED, key=_JS_UNDEFINED, receiver=_JS_UNDEFINED):
    _js_ob_needs_object("get", obj)
    key = _js_ob_key(key)
    if receiver is _JS_UNDEFINED or receiver is obj:
        return _js_ob_get(obj, key, obj) if type(key) is _JsSymbol else _js_get(obj, key)
    if (type(obj) is _JsObj or isinstance(obj, _JS_OBJECT_CLASS)) and obj._js_side is not None:
        return _js_ob_get(obj, key, receiver)
    prop = _js_ob_own(obj, key)
    if prop is not None and prop.accessor:
        return _JS_UNDEFINED if prop.get is _JS_UNDEFINED else _js_ob_call(prop.get, receiver, ())
    return _js_get(obj, key)


def _js_ob_reflect_set(obj=_JS_UNDEFINED, key=_JS_UNDEFINED, value=_JS_UNDEFINED, receiver=_JS_UNDEFINED):
    """`Reflect.set`: `false` where a strict assignment throws for a read-only or getter-only
    property or a non-extensible object; a receiver other than the target is outside the subset
    (it writes the receiver, J105-RF2's proxy case)."""
    _js_ob_needs_object("set", obj)
    key = _js_ob_key(key)
    if receiver is not _JS_UNDEFINED and receiver is not obj:
        raise TypeError("crabpot: Reflect.set with a receiver other than the target is outside the subset")
    prop = _js_ob_own(obj, key)
    if prop is not None and not prop.accessor and not prop.writable:
        return False
    if prop is not None and prop.accessor and prop.set is _JS_UNDEFINED:
        return False
    if prop is None and not _js_ob_is_extensible(obj):
        return False
    _js_ob_put(obj, key, value)
    return True


def _js_ob_reflect_has(obj=_JS_UNDEFINED, key=_JS_UNDEFINED):
    _js_ob_needs_object("has", obj)
    return _js_in(_js_ob_key(key), obj)


def _js_ob_reflect_define_property(obj=_JS_UNDEFINED, key=_JS_UNDEFINED, desc=_JS_UNDEFINED):
    _js_ob_needs_object("defineProperty", obj)
    key = _js_ob_key(key)
    return _js_ob_define(obj, key, _js_ob_to_descriptor(desc), False)


def _js_ob_reflect_delete_property(obj=_JS_UNDEFINED, key=_JS_UNDEFINED):
    _js_ob_needs_object("deleteProperty", obj)
    try:
        return _js_ob_delete(obj, _js_ob_key(key))
    except _JsTypeError:
        return False


def _js_ob_reflect_get_own_property_descriptor(obj=_JS_UNDEFINED, key=_JS_UNDEFINED):
    _js_ob_needs_object("getOwnPropertyDescriptor", obj)
    return _js_ob_get_own_property_descriptor(obj, key)


def _js_ob_reflect_get_prototype_of(obj=_JS_UNDEFINED):
    _js_ob_needs_object("getPrototypeOf", obj)
    return _js_get_prototype_of(obj)


def _js_ob_reflect_set_prototype_of(obj=_JS_UNDEFINED, proto=_JS_UNDEFINED):
    """`Reflect.setPrototypeOf`: the same prototype is `true`; a non-extensible object `false`;
    any other change is J105-PM1's."""
    _js_ob_needs_object("setPrototypeOf", obj)
    if not (proto is None or _js_ob_is_object(proto)):
        raise _JsTypeError(f"Object prototype may only be an Object or null: {_js_ob_text(proto)}")
    if proto is _js_get_prototype_of(obj):
        return True
    if not _js_ob_is_extensible(obj):
        return False
    raise TypeError("crabpot: changing the prototype of an object is outside the subset")


def _js_ob_reflect_is_extensible(obj=_JS_UNDEFINED):
    _js_ob_needs_object("isExtensible", obj)
    return _js_ob_is_extensible(obj)


def _js_ob_reflect_prevent_extensions(obj=_JS_UNDEFINED):
    return _js_ob_prevent_extensions(obj, False)


def _js_ob_array_like(args):
    """CreateListFromArrayLike(args)."""
    if not _js_ob_is_object(args):
        raise _JsTypeError("CreateListFromArrayLike called on non-object")
    if isinstance(args, list):
        return list(args)
    n = _js_ob_to_length(_js_get(args, "length"))
    return [_js_get(args, i) for i in range(n)]


def _js_ob_to_length(value):
    """ToLength (ECMA-262 7.1.20): ToIntegerOrInfinity clamped to 0..2^53 - 1."""
    n = _js_to_integer(value)
    if n != n or n <= 0:
        return 0
    return int(min(n, 2**53 - 1))


def _js_ob_reflect_apply(fn=_JS_UNDEFINED, this=_JS_UNDEFINED, args=_JS_UNDEFINED):
    """`Reflect.apply(fn, this, args)`."""
    if not _js_ob_callable(fn) or isinstance(fn, type):
        if isinstance(fn, type):
            raise _JsTypeError(f"Class constructor {fn._js_name} cannot be invoked without 'new'")
        raise _JsTypeError(
            f"Function.prototype.apply was called on {_js_ob_text(fn)}, which is {_js_ob_a_type(fn)} and not a function"
        )
    return _js_ob_call(fn, this, _js_ob_array_like(args))


def _js_ob_a_type(value):
    kind = _js_typeof(value)
    if value is None:
        return "null"
    if value is _JS_UNDEFINED:
        return "undefined"
    return ("an " if kind[0] in "aeiou" else "a ") + kind


def _js_ob_reflect_construct(target=_JS_UNDEFINED, args=_JS_UNDEFINED, new_target=_JS_UNDEFINED):
    """`Reflect.construct(C, args)` of a compiled class (without a different `newTarget`); a
    function constructor is J105-PM1's."""
    if isinstance(target, type) and _js_ob_issubclass(target) and (
        new_target is _JS_UNDEFINED or new_target is target
    ):
        return target(*_js_ob_array_like(args))
    if not _js_ob_callable(target):
        raise _JsTypeError(f"{_js_ob_text(target)} is not a constructor")
    raise TypeError("crabpot: Reflect.construct of anything but a compiled class is outside the subset")


def _js_ob_issubclass(cls):
    try:
        return issubclass(cls, _JS_OBJECT_CLASS)
    except TypeError:
        return False


def _js_ob_make_reflect():
    """`Reflect` read as a value (3.6): an ordinary object whose 13 methods are non-enumerable
    (`Object.keys(Reflect)` is `[]`) and whose `@@toStringTag` is `Reflect`, in V8's key order."""
    obj = _JsObj()
    side = _js_ob_side(obj)
    for key, fn in (
        ("defineProperty", _js_ob_reflect_define_property),
        ("deleteProperty", _js_ob_reflect_delete_property),
        ("apply", _js_ob_reflect_apply),
        ("construct", _js_ob_reflect_construct),
        ("get", _js_ob_reflect_get),
        ("getOwnPropertyDescriptor", _js_ob_reflect_get_own_property_descriptor),
        ("getPrototypeOf", _js_ob_reflect_get_prototype_of),
        ("has", _js_ob_reflect_has),
        ("isExtensible", _js_ob_reflect_is_extensible),
        ("ownKeys", _js_ob_reflect_own_keys),
        ("preventExtensions", _js_ob_reflect_prevent_extensions),
        ("set", _js_ob_reflect_set),
        ("setPrototypeOf", _js_ob_reflect_set_prototype_of),
    ):
        side.order.append(key)
        side.props[key] = _JsObProp(False, fn, None, None, True, False, True)
    side.order.append(_JS_SYM_TO_STRING_TAG)
    side.props[_JS_SYM_TO_STRING_TAG] = _JsObProp(False, "Reflect", None, None, False, False, True)
    return obj


_JS_OB_REFLECT: _Final = _js_ob_make_reflect()


# ---------------------------------------------------------------- J105-PM1: prototype chains (5), constructors (6)

# What a lookup that did not find a key answers (a function's own-property read falls back to its face).
_JS_OB_MISSING: _Final = _JsObAbsent()


def _js_ob_proto_of(obj):
    """[[GetPrototypeOf]] of a value met while walking a chain."""
    kind = type(obj)
    if kind is _JsObj:
        return obj._js_proto
    if kind is dict:
        return _JS_OBJECT_PROTOTYPE
    if obj is _JS_OBJECT_PROTOTYPE or isinstance(obj, _JsNullProto):
        return None
    return _js_get_prototype_of(obj)


def _js_ob_chain_find(proto, key):
    """The property `key` found along the chain from `proto`: `(holder, prop)` with `prop` a
    `_JsObProp` (a fresh one for a plain property), or `None` when the walk reaches
    `Object.prototype` or `null` without it. Only plain objects, promoted objects and class
    prototype objects are walked here; any other value as a prototype answers through `_js_get`."""
    while proto is not None and proto is not _JS_OBJECT_PROTOTYPE:
        kind = type(proto)
        if kind is _JsObj:
            side = proto._js_side
            if side is not None:
                prop = side.props.get(key)
                if prop is not None:
                    return proto, prop
            if type(key) is str and dict.__contains__(proto, key):
                return proto, _JsObProp(False, dict.__getitem__(proto, key), None, None, True, True, True)
            proto = proto._js_proto
            continue
        if isinstance(proto, dict):
            if type(key) is str and key in proto:
                return proto, _JsObProp(False, proto[key], None, None, True, True, True)
            proto = _js_ob_proto_of(proto)
            continue
        if isinstance(proto, _JS_OBJECT_CLASS) or callable(proto):
            # An instance or a function as a prototype (`Object.create(inst)`): its own read.
            value = _js_get(proto, key)
            if value is not _JS_UNDEFINED or _js_in(key if type(key) is str else key, proto):
                return proto, _JsObProp(False, value, None, None, True, True, True)
            return None
        raise TypeError(f"crabpot: a prototype chain through {_js_ob_kind(proto)} is outside the subset")
    return None


def _js_ob_chain_get(proto, key, receiver):
    """[[Get]] continued at `proto` (5.1): a getter found runs with the original receiver; past
    the last object, `Object.prototype`'s names stop loudly as on a plain object (RF2's values)."""
    found = _js_ob_chain_find(proto, key)
    if found is not None:
        prop = found[1]
        if prop.accessor:
            return _JS_UNDEFINED if prop.get is _JS_UNDEFINED else _js_ob_call(prop.get, receiver, ())
        return prop.value
    if _js_ob_chain_ends_at_object(proto) and type(key) is str and key in _JS_OBJECT_PROTO_NAMES:
        raise _js_inherited(key)
    return _JS_UNDEFINED


def _js_ob_chain_ends_at_object(proto):
    """Whether the chain from `proto` reaches `Object.prototype` (not `null`)."""
    seen = 0
    while proto is not None:
        if proto is _JS_OBJECT_PROTOTYPE:
            return True
        proto = _js_ob_proto_of(proto)
        seen += 1
        if seen > 100000:
            raise TypeError("crabpot: a prototype chain this long is outside the subset")
    return False


def _js_ob_chain_has(proto, key):
    """HasProperty continued at `proto`: `Object.prototype`'s names count when the chain ends there."""
    if _js_ob_chain_find(proto, key) is not None:
        return True
    return type(key) is str and key in _JS_OBJECT_PROTO_NAMES and _js_ob_chain_ends_at_object(proto)


def _js_ob_for_in(obj):
    """`for (k in obj)` of an object with its own prototype (5.7, o39): the own enumerable string
    keys, then each prototype's, a key seen at a nearer level (enumerable or not) skipped; each
    visited only if `obj` still has it when its turn comes."""
    seen = set()
    keys = []
    level = obj
    while level is not None and level is not _JS_OBJECT_PROTOTYPE:
        if type(level) is _JsObj and level._js_side is not None:
            names = [k for k in _js_ob_own_keys(level, True, False, False)]
            enumerable = set(_js_ob_own_keys(level, True, False, True))
        elif isinstance(level, dict):
            names = _js_own_property_names(level)
            enumerable = set(names)
        elif isinstance(level, _JS_OBJECT_CLASS):
            names = list(_js_own_property_names(level))
            enumerable = set(names)
        else:
            raise TypeError(f"crabpot: for-in along a chain through {_js_ob_kind(level)} is outside the subset")
        for key in names:
            if key not in seen:
                seen.add(key)
                if key in enumerable:
                    keys.append(key)
        level = _js_ob_proto_of(level)
    for key in keys:
        if _js_in(key, obj):
            yield key


def _js_ob_set_proto(obj, proto):
    """`obj.__proto__ = proto` / `Object.setPrototypeOf(obj, proto)` once the arguments are checked:
    a primitive `proto` is ignored by `__proto__` (the caller decides); a cycle throws V8's text."""
    if type(obj) is _JsObj:
        if proto is obj._js_proto:
            return True
        if obj._js_side is not None and not obj._js_side.extensible:
            raise _JsTypeError("#<Object> is not extensible")
        walk = proto
        while walk is not None and walk is not _JS_OBJECT_PROTOTYPE:
            if walk is obj:
                raise _JsTypeError("Cyclic __proto__ value")
            walk = _js_ob_proto_of(walk)
        if not (proto is None or proto is _JS_OBJECT_PROTOTYPE or _js_ob_is_object(proto)):
            raise _JsTypeError(f"Object prototype may only be an Object or null: {_js_ob_text(proto)}")
        obj._js_proto = proto
        return True
    if proto is _js_get_prototype_of(obj):
        return True
    if isinstance(obj, dict) and type(obj) is dict:
        raise _js_ob_rule_r()
    raise TypeError("crabpot: changing the prototype of this value is outside the subset")


def _js_ob_set_prototype_of(obj=_JS_UNDEFINED, proto=_JS_UNDEFINED):
    """`Object.setPrototypeOf(obj, proto)` (5.6): `proto` must be an object or null; a primitive
    `obj` is answered as it is; a cycle is V8's TypeError."""
    if obj is None or obj is _JS_UNDEFINED:
        raise _JsTypeError("Object.setPrototypeOf called on null or undefined")
    if not (proto is None or _js_ob_is_object(proto)):
        raise _JsTypeError(f"Object prototype may only be an Object or null: {_js_ob_text(proto)}")
    if not _js_ob_is_object(obj):
        return obj
    if obj is _JS_OBJECT_PROTOTYPE:
        if proto is None:
            return obj
        raise _JsTypeError("Immutable prototype object 'Object.prototype' cannot have their prototype set")
    _js_ob_set_proto(obj, proto)
    return obj


def _js_ob_create(proto=_JS_UNDEFINED, props=_JS_UNDEFINED):
    """`Object.create(proto, props)` (5.2): `null` makes a null-prototype object, `Object.prototype`
    a plain object, an object a promoted one whose prototype it is; a compiled class's prototype
    makes an instance of the class with no constructor run; a primitive is V8's TypeError."""
    if proto is None:
        obj = _JsNullProto() if props is _JS_UNDEFINED else _JsObj()
        if type(obj) is _JsObj:
            obj._js_proto = None
    elif proto is _JS_OBJECT_PROTOTYPE:
        obj = {} if props is _JS_UNDEFINED else _JsObj()
    elif type(proto) is _JsObj and _JS_OB_CLASS_OF.get(id(proto)) is not None and (
        _JS_OB_CLASS_PROTOS.get(_JS_OB_CLASS_OF[id(proto)]) is proto
    ):
        klass = _JS_OB_CLASS_OF[id(proto)]
        obj = klass.__new__(klass)
    elif isinstance(proto, dict) or callable(proto) or isinstance(proto, _JS_OBJECT_CLASS):
        if isinstance(proto, _JsModuleNs):
            raise TypeError("crabpot: a module namespace as a prototype is outside the subset")
        obj = _JsObj()
        obj._js_proto = proto
    elif isinstance(proto, _JsPrototype):
        raise TypeError(f"crabpot: an object whose prototype is {proto.name} is outside the subset")
    elif _js_ob_is_object(proto):
        raise TypeError(f"crabpot: an object whose prototype is {_js_ob_kind(proto)} is outside the subset")
    else:
        raise _JsTypeError(f"Object prototype may only be an Object or null: {_js_ob_text(proto)}")
    if props is not _JS_UNDEFINED:
        if props is None:
            raise _JsTypeError("Cannot convert undefined or null to object")
        _js_ob_define_properties(obj, props)
    return obj


# A compiled class's prototype object (5.3), one per class: class -> object, and object id -> class.
_JS_OB_CLASS_PROTOS: dict = {}
_JS_OB_CLASS_OF: dict = {}


def _js_ob_class_of(proto):
    """The compiled class whose prototype object `proto` is, else `None`."""
    klass = _JS_OB_CLASS_OF.get(id(proto))
    return klass if klass is not None and _JS_OB_CLASS_PROTOS.get(klass) is proto else None


def _js_ob_class_proto(klass):
    """`K.prototype` and `Object.getPrototypeOf(k)` of a compiled class `K` (5.3, o71, o11): one
    object per class, not the class: a non-enumerable `constructor` = `K`, then the methods and
    accessors `K` itself declares, each non-enumerable (a method as its method value, the same
    object `k.m` reads); its own prototype is the base class's prototype object, or
    `Object.prototype`."""
    proto = _JS_OB_CLASS_PROTOS.get(klass)
    if proto is not None:
        return proto
    proto = _JsObj()
    _JS_OB_CLASS_PROTOS[klass] = proto
    _JS_OB_CLASS_OF[id(proto)] = klass
    side = _js_ob_side(proto)
    side.order.append("constructor")
    side.props["constructor"] = _JsObProp(False, klass, None, None, True, False, True)
    methods = _js_class_names(klass, "_js_own_methods")
    for name, member in klass.__dict__.items():
        if name[:1] == "_" or name == "constructor":
            continue
        if type(member) is _js_b_property:
            get = _JS_UNDEFINED if member.fget is None else _js_ob_method_value(klass, name, member.fget)
            set_ = _JS_UNDEFINED if member.fset is None else _js_ob_method_value(klass, name, member.fset)
            side.order.append(name)
            side.props[name] = _JsObProp(True, _JS_UNDEFINED, get, set_, False, False, True)
        elif name in methods and isinstance(member, _js_types.FunctionType):
            side.order.append(name)
            value = _js_ob_method_value(klass, name, member)
            side.props[name] = _JsObProp(False, value, None, None, True, False, True)
    base = None
    for parent in klass.__mro__[1:]:
        if parent is _JS_OBJECT_CLASS or not _js_ob_issubclass(parent):
            break
        if parent.__dict__.get("_js_name") is not None or "_js_own_methods" in parent.__dict__:
            base = parent
            break
    proto._js_proto = _JS_OBJECT_PROTOTYPE if base is None else _js_ob_class_proto(base)
    return proto


def _js_ob_method_value(klass, name, fn):
    """The method value of `klass.name` (FM3's `_JsMethodValue`, shared with `k.m` reads)."""
    value = _JS_METHOD_VALUES.get((klass, name))
    if value is None:
        value = _JS_METHOD_VALUES[(klass, name)] = _JsMethodValue(klass, name, fn, None, None)
    return value


# ---------------------------------------------------------------- function properties (6.2, 6.7)


def _js_ob_fn_holder(fn, create):
    """The `_JsObj` holding `fn`'s own properties (made at the first one when `create`)."""
    holder = _JS_FN_PROPS.get(fn) if type(fn) is _js_types.FunctionType else None
    if holder is None and create:
        if type(fn) is not _js_types.FunctionType:
            raise TypeError(f"crabpot: a property of {type(fn).__name__} is outside the subset")
        holder = _JS_FN_PROPS[fn] = _JsObj()
    return holder


def _js_ob_fn_prototype(fn):
    """`F.prototype` of a constructor (6.2, o42): made at its first read, an object whose only own
    property is a non-enumerable `constructor` = `F`; `F`'s own `prototype` is writable,
    non-enumerable and non-configurable."""
    holder = _js_ob_fn_holder(fn, True)
    side = _js_ob_side(holder)
    prop = side.props.get("prototype")
    if prop is None:
        proto = _JsObj()
        proto_side = _js_ob_side(proto)
        proto_side.order.append("constructor")
        proto_side.props["constructor"] = _JsObProp(False, fn, None, None, True, False, True)
        side.order.insert(0, "prototype")
        prop = side.props["prototype"] = _JsObProp(False, proto, None, None, True, False, False)
    return prop.value


def _js_ob_fn_get(fn, key):
    """An own property of the function `fn`, or `_JS_OB_MISSING` (its face answers `name` and
    `length`, and `Function.prototype` the rest)."""
    if key == "prototype" and _js_is_ctor(fn):
        return _js_ob_fn_prototype(fn)
    holder = _JS_FN_PROPS.get(fn)
    if holder is None:
        return _JS_OB_MISSING
    if type(key) is not str and type(key) is not _JsSymbol:
        key = _js_str(key)
    prop = _js_ob_own(holder, key)
    if prop is None:
        return _JS_OB_MISSING
    if prop.accessor:
        return _JS_UNDEFINED if prop.get is _JS_UNDEFINED else _js_ob_call(prop.get, fn, ())
    return prop.value


def _js_ob_fn_put(fn, key, value):
    """`fn.key = value` (6.7, o48, o22): an expando, or a constructor's new `prototype`; `name` and
    `length` are read-only (V8's text names the function by its source)."""
    if type(key) is not str and type(key) is not _JsSymbol:
        key = _js_str(key)
    if key == "name" or key == "length":
        holder = _JS_FN_PROPS.get(fn)
        prop = None if holder is None else _js_ob_own(holder, key)
        if prop is not None and (prop.accessor or prop.writable):
            # J105-PM2: one defined writable (or as an accessor) is written as any property.
            return _js_ob_put(holder, key, value, fn)
        raise _JsTypeError(f"Cannot assign to read only property '{key}' of function '{_js_str(fn)}'")
    if key == "prototype":
        if not _js_is_ctor(fn):
            raise TypeError("crabpot: assigning 'prototype' of a function not known as a constructor is outside the subset")
        _js_ob_fn_prototype(fn)
    if key in _JS_OB_FN_PROTO_NAMES and _js_ob_fn_get(fn, key) is _JS_OB_MISSING:
        raise TypeError(f"crabpot: assigning {key!r} on a function (shadowing Function.prototype) is outside the subset")
    holder = _js_ob_fn_holder(fn, True)
    _js_ob_put(holder, key, value, fn)


def _js_ob_fn_delete(fn, key):
    holder = _js_ob_fn_holder(fn, True)
    if key == "prototype" and _js_is_ctor(fn):
        _js_ob_fn_prototype(fn)
    return _js_ob_delete(holder, key)


# `Function.prototype`'s own names (and `Object.prototype`'s), which `in` finds on every function.
_JS_OB_FN_PROTO_NAMES: _Final = frozenset(
    {"apply", "bind", "call", "toString", "constructor", "caller", "arguments", "length", "name"}
)


def _js_ob_fn_in(key, fn):
    """`key in fn` (6.7): its own properties (`length`, `name`, a constructor's `prototype`, its
    expandos), then `Function.prototype`'s and `Object.prototype`'s names."""
    if type(key) is _JsSymbol:
        holder = _JS_FN_PROPS.get(fn)
        return holder is not None and _js_ob_own(holder, key) is not None or key is _JS_SYM_HAS_INSTANCE
    if key == "prototype":
        return _js_is_ctor(fn) or _js_ob_fn_get(fn, key) is not _JS_OB_MISSING
    if key in _JS_OB_FN_PROTO_NAMES or key in _JS_OBJECT_PROTO_NAMES:
        return True
    return _js_ob_fn_get(fn, key) is not _JS_OB_MISSING


# ---------------------------------------------------------------- `new` (6.1, 6.5) and `instanceof` (6.3)


def _js_ob_construct(ctor, text, *args):
    """`new ctor(...args)` of a value (6.1, 6.5): a compiled class is called; a function the
    compiler knows as a constructor gets a fresh object whose prototype is its current
    `prototype` (`Object.prototype` when that is not an object) as `this`, and the answer is that
    object unless the function returns an object; a bound function constructs its target with its
    partial arguments first; a value that is not a function is V8's `<text> is not a
    constructor`; any other function stops loudly rather than guess."""
    if type(ctor) is _js_types.FunctionType and ctor.__code__ in _JS_CTOR_FNS:
        # J105-PM2: the common case, a registered constructor: its own `prototype` read from its
        # table directly (the general path below reads it through `_js_get`).
        holder = _JS_FN_PROPS.get(ctor)
        side = None if holder is None else holder._js_side
        prop = None if side is None else side.props.get("prototype")
        proto = _js_ob_fn_prototype(ctor) if prop is None else prop.value
        obj = _JsObj()
        if proto is not _JS_OBJECT_PROTOTYPE and _js_ob_is_object(proto):
            obj._js_proto = proto
        if ctor.__code__ in _JS_THIS_FNS:
            key = id(obj)
            _JS_OB_CONSTRUCTING[key] = (obj, ctor)
            try:
                result = ctor(*args, _js_this=obj)
            finally:
                del _JS_OB_CONSTRUCTING[key]
        else:
            result = ctor(*args)
        if result is None or result is _JS_UNDEFINED or not _js_ob_is_object(result):
            return obj
        return result
    if isinstance(ctor, type):
        if _js_ob_issubclass(ctor) or issubclass(ctor, _JS_ERROR_CLASS):
            return ctor(*args)
        raise TypeError(f"crabpot: new of {ctor.__name__} as a value is outside the subset")
    if type(ctor) is _JsBound:
        return _js_ob_construct(ctor._js_target, text, *ctor._js_partials, *args)
    if _js_is_ctor(ctor):
        proto = _js_get(ctor, "prototype")
        obj = _JsObj()
        if _js_ob_is_object(proto) and proto is not _JS_OBJECT_PROTOTYPE:
            obj._js_proto = proto
        if _js_takes_this(ctor):
            key = id(obj)
            _JS_OB_CONSTRUCTING[key] = (obj, ctor)
            try:
                result = ctor(*args, _js_this=obj)
            finally:
                del _JS_OB_CONSTRUCTING[key]
        else:
            result = ctor(*args)
        if result is None or result is _JS_UNDEFINED or not _js_ob_is_object(result):
            return obj
        return result
    if _js_ob_callable(ctor):
        if text is not None and _js_ob_ctor_state(ctor) is False:
            # J105-PM2: an arrow, a method, an async or generator function (its source says so).
            raise _JsTypeError(f"{text} is not a constructor")
        raise TypeError(f"crabpot: new {text} of a function not known as a constructor is outside the subset")
    if text is None:
        # V8 words a callee crabpot does not reproduce (`(intermediate value)`): a loud stop.
        raise TypeError("crabpot: new of a value that is not a constructor, with a callee V8 words differently, is outside the subset")
    raise _JsTypeError(f"{text} is not a constructor")


def _js_ob_instance_of(value, ctor):
    """`value instanceof ctor` (6.3, InstanceofOperator): a compiled class is `isinstance`; a
    function walks `value`'s chain for its `prototype` (a bound one uses its target's); V8's
    TypeErrors for a right side that is not an object, not callable, or whose `prototype` is not
    an object. An own `@@hasInstance` is J105-PM2's."""
    if isinstance(ctor, type):
        if _js_ob_issubclass(ctor):
            return isinstance(value, ctor)
        raise TypeError(f"crabpot: instanceof {ctor.__name__} as a value is outside the subset")
    if type(ctor) is _js_types.FunctionType and ctor.__code__ in _JS_CTOR_FNS:
        # J105-PM2: the common case, a registered constructor with no own `@@hasInstance`: its
        # own `prototype` read from its table directly, then the chain walk.
        holder = _JS_FN_PROPS.get(ctor)
        side = None if holder is None else holder._js_side
        if side is None or _JS_SYM_HAS_INSTANCE not in side.props:
            if not _js_ob_is_object(value):
                return False
            prop = None if side is None else side.props.get("prototype")
            proto = _js_ob_fn_prototype(ctor) if prop is None else prop.value
            if not _js_ob_is_object(proto):
                raise _JsTypeError(
                    f"Function has non-object prototype '{_js_str(proto)}' in instanceof check"
                )
            walk = _js_ob_proto_of(value)
            while walk is not None:
                if walk is proto:
                    return True
                if walk is _JS_OBJECT_PROTOTYPE:
                    return False
                walk = _js_ob_proto_of(walk)
            return False
    if not _js_ob_is_object(ctor):
        raise _JsTypeError("Right-hand side of 'instanceof' is not an object")
    # J105-PM2 (InstanceofOperator step 2): an own `@@hasInstance` decides, its answer ToBoolean'd,
    # before the callable and prototype checks (a function's own table, or an object's).
    handler = _JS_UNDEFINED
    if type(ctor) is _js_types.FunctionType:
        holder = _JS_FN_PROPS.get(ctor)
        if holder is not None and _js_ob_own(holder, _JS_SYM_HAS_INSTANCE) is not None:
            handler = _js_ob_get(holder, _JS_SYM_HAS_INSTANCE, ctor)
    elif type(ctor) is _JsObj:
        handler = _js_ob_get(ctor, _JS_SYM_HAS_INSTANCE, ctor)
    if handler is not _JS_UNDEFINED and handler is not None:
        if not _js_ob_callable(handler):
            # V8 words the value with its type (`number 3 is not a function`): a loud stop.
            raise TypeError("crabpot: a Symbol.hasInstance that is not a function is outside the subset")
        return _js_truthy(_js_ob_call(handler, ctor, (value,)))
    if not _js_ob_callable(ctor):
        raise _JsTypeError("Right-hand side of 'instanceof' is not callable")
    while type(ctor) is _JsBound:
        ctor = ctor._js_target
    if not _js_ob_is_object(value):
        return False
    if not (_js_is_ctor(ctor) or (type(ctor) is _js_types.FunctionType and ctor in _JS_FN_PROPS)):
        if _js_ob_ctor_state(ctor) is False:
            # J105-PM2: no `prototype` (an arrow, a method): OrdinaryHasInstance's TypeError.
            raise _JsTypeError("Function has non-object prototype 'undefined' in instanceof check")
        raise TypeError("crabpot: instanceof a function not known as a constructor is outside the subset")
    proto = _js_get(ctor, "prototype")
    if not _js_ob_is_object(proto):
        raise _JsTypeError(
            f"Function has non-object prototype '{_js_str(proto)}' in instanceof check"
        )
    walk = _js_ob_proto_of(value)
    while walk is not None:
        if walk is proto:
            return True
        if walk is _JS_OBJECT_PROTOTYPE:
            return False
        walk = _js_ob_proto_of(walk)
    return False


# ---------------------------------------------------------------- the arguments object (6.8)


def _js_ob_arguments_values(*_ignored, _js_this=_JS_UNDEFINED):
    """`arguments[Symbol.iterator]` (Array.prototype.values): each index up to `length`, read live."""

    def walk():
        index = 0
        while index < _js_ob_to_length(_js_get(_js_this, "length")):
            yield _js_get(_js_this, index)
            index += 1

    return _JsLiveIter(walk())


_js_this_fn(_js_ob_arguments_values)


def _js_ob_arguments_write():
    """A write, delete or definition on an arguments object: outside the subset (6.8). Each read of
    `arguments` may be a fresh object, so a change made through one would not be seen by the next."""
    raise TypeError("crabpot: changing the arguments object is outside the subset")


def _js_ob_arguments(args):
    """The arguments object of a strict function (6.8, o49): an ordinary object (its tag
    `Arguments`) whose own enumerable keys are the indices of the passed arguments, not mapped to
    the parameters; a non-enumerable `length`, `@@iterator` (so a spread and `for-of` read it) and
    the `callee` accessor that throws V8's strict-mode TypeError."""
    obj = _JsObj()
    for index, value in enumerate(args):
        dict.__setitem__(obj, str(index), value)
    side = _js_ob_side(obj)
    side.order.append("length")
    side.props["length"] = _JsObProp(False, len(args), None, None, True, False, True)
    side.order.append("callee")
    side.props["callee"] = _JsObProp(True, _JS_UNDEFINED, _js_arguments_callee, _js_arguments_callee, False, False, False)
    side.order.append(_JS_SYM_ITERATOR)
    side.props[_JS_SYM_ITERATOR] = _JsObProp(False, _js_ob_arguments_values, None, None, True, False, True)
    _JS_ARGUMENTS_OBJECTS[id(obj)] = obj
    return obj


# ---------------------------------------------------------------- class values (6.6)


def _js_ob_class_extends(base, name):
    """`class Name extends base {}` (an empty body) as a value (6.6, ClassDefinitionEvaluation):
    a Python subclass of a compiled or Error class, its own JS name `name`; `null` and a
    constructor function stay outside the subset; any other value is V8's TypeError."""
    if isinstance(base, type) and (_js_ob_issubclass(base) or issubclass(base, _JS_ERROR_CLASS)):
        return type(base.__name__, (base,), {"_js_name": name, "_js_ob_heritage": base, "__module__": base.__module__})
    if base is None or _js_ob_callable(base):
        raise TypeError("crabpot: a class that extends null or a function is outside the subset")
    raise _JsTypeError(f"Class extends value {_js_ob_text(base)} is not a constructor or null")


# ---------------------------------------------------------------- constructors (6.1, 6.5)

# J105-PM2: `id(obj)` -> `(obj, ctor)` while `new ctor` runs `ctor`'s body with `obj` as `this`.
_JS_OB_CONSTRUCTING: dict = {}


def _js_ob_new_target(this):
    """`new.target` in a function: the constructor when `this` is the object `new` is building for
    it, else `undefined` (a plain or method call)."""
    entry = _JS_OB_CONSTRUCTING.get(id(this))
    return _JS_UNDEFINED if entry is None or entry[0] is not this else entry[1]


# J105-PM2: code objects of compiled functions whose source says they are no constructor.
_JS_OB_NOT_CTOR_FNS: set = set()


def _js_ob_ctor_state(function):
    """J105-PM2 (object model 6.1): `True` for a constructor, `False` for a compiled function its
    source says is none (an arrow, a method, an async or generator function), `None` when crabpot
    cannot tell. A function the compiler did not register (`_js_ctor_fn`: one imported from
    another module, say) is read from its sidecar source text."""
    code = getattr(function, "__code__", None)
    if code is None:
        try:
            return True if function in _JS_CTOR_FNS else None
        except TypeError:
            return None
    if code in _JS_CTOR_FNS:
        return True
    if code in _JS_OB_NOT_CTOR_FNS:
        return False
    if type(function) is not _js_types.FunctionType:
        return None
    entry = _js_function_entry(function)
    if entry is None or type(entry[1]) is not str:
        return None
    text = entry[1].lstrip()
    if text.startswith("function") and not text[8:].lstrip().startswith("*"):
        _JS_CTOR_FNS.add(code)
        return True
    _JS_OB_NOT_CTOR_FNS.add(code)
    return False


@_mypyc_attr(native_class=False)
class _JsObStaticThis(staticmethod):
    """J105-PM2 (object model 6.5): a static method that reads `this`. `C.m` is it with `this`
    `C` (a subclass reads its own: `new this()` builds that one); read as a value
    (`_js_get(C, "m")`), it takes the receiver it is called with, as a function does (FM3)."""

    def __init__(self, fn):
        super().__init__(fn)
        _JS_THIS_FNS.add(fn.__code__)

    def __get__(self, obj, owner=None):
        return _js_functools.partial(self.__func__, _js_this=owner if obj is None else type(obj))

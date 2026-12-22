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
    _js_json,
    _js_json_quote,
    _js_weak_key,
    _Final,
    _JS_ERROR_CLASS,
    _JS_FROZEN,
    _JS_FUNCTION_PROTOTYPE,
    _JS_GENERATOR_TYPE,
    _JS_GLOBAL_THIS,
    _JS_HOLEY_CLASS,
    _JS_ITER_TYPES,
    _JS_MATCH_ARRAY_CLASS,
    _JS_NUMBER_METHODS,
    _JS_OBJECT_CLASS,
    _JS_OBJECT_PROTOTYPE,
    _JS_OBJECT_PROTO_FACES,
    _JS_OBJECT_PROTO_NAMES,
    _JS_STRING_METHODS,
    _JS_SYMBOL_REGISTRY,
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
    _JS_UNDEFINED,
    _JsBigInt,
    _JsBound,
    _JsError,
    _JsLiveIter,
    _JsMap,
    _JsMethodValue,
    _JsNullProto,
    _JsObj,
    _JsPrototype,
    _JsProxyBase,
    _JsRegExp,
    _JsSet,
    _JsSymbol,
    _JsTimeBase,
    _JsTypeError,
    _JsViewBase,
    _JsWeakMap,
    _JsWeakRef,
    _JsWeakSet,
    _js_b_issubclass,
    _js_b_next,
    _js_b_StopIteration,
    _js_b_tuple,
    _js_call_loose,
    _js_call_member,
    _js_call_this,
    _js_class_names,
    _js_delete,
    _js_error_text_quiet,
    _js_function_source,
    _js_get,
    _js_get_prototype_of,
    _js_has_own_member,
    _js_importlib,
    _js_in,
    _js_index_key,
    _js_inherited,
    _js_is_hole,
    _js_is_primitive,
    _js_iterable,
    _js_len,
    _js_map_entry,
    _js_method_value,
    _js_not_iterable,
    _js_object_get,
    _js_object_has_own,
    _js_object_is,
    _js_object_proto_has_own_property,
    _js_object_proto_property_is_enumerable,
    _js_object_proto_tostring,
    _js_own_callable,
    _js_own_keys,
    _js_own_property_names,
    _js_put,
    _js_python_object,
    _js_str,
    _js_symbol,
    _js_symbol_for,
    _js_symbol_text,
    _js_sys,
    _js_this_fn,
    _js_to_integer,
    _js_to_primitive,
    _js_truthy,
    _js_typeof,
    _js_weakref,
    _mypyc_attr,
)

__all__ = [
    "_JsObProp",
    "_JsObSide",
    "_js_ob_side",
    "_js_ob_error_side",
    "_JsObStackProp",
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
    "_js_ob_null_proto",
    "_js_ob_build",
    "_js_ob_iterate",
    "_js_ob_next",
    "_js_ob_steps",
    "_js_ob_close",
    "_js_ob_destructure",
    "_js_ob_iterable",
    "_JsObBuiltinMethod",
    "_JS_OB_BUILTIN_METHODS",
    "_js_ob_builtin_method",
    "_JS_OB_WELL_KNOWN",
    "_js_ob_symbol_key_for",
    "_JsObSymbolFn",
    "_JS_OB_SYMBOL",
    "_js_ob_proto_is_prototype_of",
    "_js_ob_proto_property_is_enumerable",
    "_js_ob_proto_to_locale_string",
    "_js_ob_proto_value_of",
    "_js_ob_fn_proto_tostring",
    "_js_ob_m_member",
    "_js_m_hasOwnProperty",
    "_js_m_propertyIsEnumerable",
    "_JS_OB_PROTO_MEMBERS",
    "_js_ob_iterator_self",
    "_js_ob_async_iterator_self",
    "_js_ob_register_natives",
    "_js_ob_proto_member",
    "_JsObWrapper",
    "_js_ob_object",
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
    "_js_ob_in_symbol",
    "_js_ob_builtin_symbol",
    "_js_ob_get_symbol",
    "_js_ob_weak_hold",
    "_js_ob_weak_entries",
    "_js_ob_define_data",
    "_js_ob_json_own",
    "_js_ob_spread",
    "_js_ob_object_tag",
    "_js_ob_weak_ref_init",
    "_js_ob_weak_ref_read",
    "_js_ob_weak_ref_deref",
    "_js_ob_own_names",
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
            if isinstance(obj, _JS_ERROR_CLASS):
                _js_ob_error_side(obj, side, frozen is not True)
            object.__setattr__(obj, "_js_frozen", side)
    return side


def _js_ob_error_side(obj, side, open_):
    """J105-RFX (RFR B2): an Error's own `stack` and `message` stay non-enumerable once it has a side
    record (V8 lists `stack` first), unless a subclass declares a field of that name."""
    hidden = {"message", "stack"}
    for cls in type(obj).__mro__:
        if cls is _JsError:
            break
        hidden -= cls.__dict__.get("_js_own", frozenset())
    for key in ("message", "stack"):
        if key in hidden and (key == "stack" or key in obj.__dict__):
            if key == "stack":
                side.order.insert(0, key)
            kind = _JsObStackProp if key == "stack" else _JsObProp
            side.props[key] = kind(False, _JS_UNDEFINED, None, None, open_, False, open_)


class _JsObStackProp(_JsObProp):
    """An Error's own `stack` in its side record: its flags are modelled, its text is not (V8's
    stack trace), so reading the value stays the loud stop it is without a side record."""

    __slots__ = ()

    @property
    def value(self):
        raise TypeError("crabpot: reading an Error's 'stack' is outside the subset")

    @value.setter
    def value(self, _value):
        pass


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
        _js_sys.stderr.write(f"crabpot: rule R stop at {site}\n")
    return TypeError(_JS_OB_RULE_R)


def _js_ob_call(fn, this, args):
    """Call an accessor (or a Reflect.apply target) with `this` = `this` (J105-RF2: through
    J105-FM3's `_js_call_this`, so a getter reading `this` sees the receiver, a proxy too)."""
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
    if isinstance(obj, _JsRegExp):
        if key == "lastIndex":
            return _JsObProp(False, obj.last_index, None, None, True, False, False)
        return None
    if isinstance(obj, _JsProxyBase):
        # J105-RF2 (object model 7.1): a proxy's [[GetOwnProperty]].
        return obj._px_own(key)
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
    if isinstance(obj, _JsProxyBase):
        # J105-RF2 (object model 7.1): a proxy's [[OwnPropertyKeys]], filtered as asked.
        keys = [k for k in obj._px_own_keys() if (type(k) is str and strings) or (type(k) is _JsSymbol and symbols)]
        if enumerable_only:
            keys = [k for k in keys if (prop := obj._px_own(k)) is not None and prop.enumerable]
        return keys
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
    if _JS_SYM_TO_PRIMITIVE not in value._js_side.props:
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
                if type(value) is _JsObj and value._js_proto is None:
                    continue
                tag = _js_ob_get(value, _JS_SYM_TO_STRING_TAG, value)
                return f"[object {tag}]" if type(tag) is str else "[object Object]"
            continue
        result = _js_call_this(method, value, ())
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
    if type(obj) is _JsObj and obj._js_proto is None:
        # J105-RF2 (object model 5.4): a null-prototype object inherits nothing.
        return False
    return type(key) is str and key in _JS_OBJECT_PROTO_NAMES


# ---------------------------------------------------------------- [[Get]], [[Set]], [[Delete]]


def _js_ob_get(obj, key, receiver):
    """[[Get]] of `obj` (a `_JsObj` or a class instance with a side record, or any object for a
    symbol key) with a getter run as `receiver`'s: own, then `Object.prototype` (no symbol there)."""
    if type(key) is not _JsSymbol and type(key) is not str:
        key = _js_str(key)
    if isinstance(obj, _JsProxyBase):
        return obj._px_get(key, receiver)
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
        if type(key) is _JsSymbol:
            if kind is _JsObj:
                return _JS_UNDEFINED
            return _js_ob_class_symbol(obj, key)
        if kind is _JsObj:
            value = dict.get(obj, key, _JS_UNDEFINED)
            if value is _JS_UNDEFINED and key in _JS_OBJECT_PROTO_NAMES and key not in obj and obj._js_proto is not None:
                return _js_ob_proto_member(key)
            return value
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
        if side is None:
            if type(key) is str:
                dict.__setitem__(obj, key, value)
                return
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
        if type(key) is str and key == "__proto__":
            raise TypeError("crabpot: assigning __proto__ is outside the subset")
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
    if isinstance(obj, _JsProxyBase):
        if obj._px_delete(key):
            return True
        raise _JsTypeError(f"'deleteProperty' on proxy: trap returned falsish for property '{_js_ob_key_text(key)}'")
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
    and 3.7 (J105-RF2: and a proxy, whose invariant TypeErrors throw either way); any other stops
    loudly."""
    kind = type(obj)
    if isinstance(obj, _JsProxyBase):
        if obj._px_define(key, desc, throw):
            return True
        if throw:
            raise _JsTypeError(f"'defineProperty' on proxy: trap returned falsish for property '{_js_ob_key_text(key)}'")
        return False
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
    if side is None and type(key) is str and _js_ob_plain(result) and not (
        key in ("message", "stack") and isinstance(obj, _JS_ERROR_CLASS)
    ):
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
    if isinstance(obj, _JsProxyBase):
        # J105-RF2 (object model 7.1): a proxy's [[PreventExtensions]].
        done = obj._px_prevent()
        if not throw:
            return done
        if not done:
            raise _JsTypeError("'preventExtensions' on proxy: trap returned falsish")
        return obj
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
    if isinstance(obj, _JsProxyBase):
        return obj._px_is_extensible()
    raise TypeError(f"crabpot: Object.isExtensible of {_js_ob_kind(obj)} is outside the subset")


# ---------------------------------------------------------------- promoted literals (2.3)


def _js_ob_null_proto():
    """J105-RF2 (object model 5.4): `Object.create(null)` at a site rule P promoted: a `_JsObj`
    with no prototype (it inherits no name and has no ToPrimitive)."""
    obj = _JsObj()
    obj._js_proto = None
    return obj


def _js_ob_build(*pairs):
    """A promoted object literal (rule P) whose keys may be symbols or that spreads: a `_JsObj` of
    `pairs`, each `(key, value)` in source order (a repeated key keeps its first position and its
    last value, as CreateDataPropertyOrThrow does)."""
    obj = _JsObj()
    for key, value in pairs:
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
    if isinstance(iterator, _JS_ITER_TYPES):
        # J105-RFX: a generator method (`*[Symbol.iterator]() {...}`) answers a generator, which
        # steps itself.
        return iterator
    if not _js_ob_is_object(iterator):
        raise _JsTypeError("Result of the Symbol.iterator method is not an object")
    step = _js_get(iterator, "next")
    return _js_ob_steps(iterator, step)


def _js_ob_next(step, iterator):
    """IteratorStep's call of `next`: V8's TypeError when it is not a function."""
    if not _js_ob_callable(step):
        if step is not _JS_UNDEFINED:
            raise TypeError("crabpot: an iterator's `next` of this kind is outside the subset")
        raise _JsTypeError("undefined is not a function")
    return _js_ob_call(step, iterator, ())


def _js_ob_steps(iterator, step):
    while True:
        result = _js_ob_next(step, iterator)
        if not _js_ob_is_object(result):
            raise _JsTypeError(f"Iterator result {_js_ob_text(result)} is not an object")
        if _js_truthy(_js_get(result, "done")):
            return
        value = _js_get(result, "value")
        try:
            yield value
        except GeneratorExit:
            # J105-RFX (RFR B1): the consumer stopped before `done` (a `break`, a throw in the loop
            # body or in `new Map(...)`'s add): IteratorClose calls the iterator's `return`.
            _js_ob_close(iterator, False)
            raise


def _js_ob_close(iterator, normal):
    """IteratorClose: call `iterator.return()` when it has one. After a normal completion (a
    destructuring that did not reach `done`) its errors propagate and its answer must be an object;
    after a throw, or from a closed generator (Python cannot raise out of it), they are dropped."""
    try:
        method = _js_get(iterator, "return")
        if method is None or method is _JS_UNDEFINED:
            return
        if not _js_ob_callable(method):
            if type(method) not in (int, float):
                raise TypeError("crabpot: an iterator's `return` of this kind is outside the subset")
            raise _JsTypeError(f"number {_js_str(method)} is not a function")
        result = _js_ob_call(method, iterator, ())
    except BaseException:
        if normal:
            raise
        return
    if normal and not _js_ob_is_object(result):
        raise _JsTypeError(f"Iterator result {_js_ob_text(result)} is not an object")


def _js_ob_destructure(obj, count):
    """J105-RFX (RFR B1): the first `count` items `[a, b] = obj` reads from an object with an own
    `@@iterator`: GetIterator, one step per name, then IteratorClose unless `done` was seen (V8's
    order); `None` when `@@iterator` is not a function (the caller words V8's `not iterable`)."""
    method = _js_ob_get(obj, _JS_SYM_ITERATOR, obj)
    if not _js_ob_callable(method):
        return None
    iterator = _js_ob_call(method, obj, ())
    if isinstance(iterator, _JS_ITER_TYPES):
        # J105-RFX: a generator method's generator, one step per name; IteratorClose is its
        # `return()` (a generator's `finally` runs) unless it is done.
        items = []
        for _ in range(count):
            try:
                items.append(_js_b_next(iterator))
            except _js_b_StopIteration:
                return items + [_JS_UNDEFINED] * (count - len(items))
        if isinstance(iterator, _JS_GENERATOR_TYPE):
            iterator.close()
        return items
    if not _js_ob_is_object(iterator):
        raise _JsTypeError("Result of the Symbol.iterator method is not an object")
    step = _js_get(iterator, "next")
    items = []
    while len(items) < count:
        result = _js_ob_next(step, iterator)
        if not _js_ob_is_object(result):
            raise _JsTypeError(f"Iterator result {_js_ob_text(result)} is not an object")
        if _js_truthy(_js_get(result, "done")):
            return items + [_JS_UNDEFINED] * (count - len(items))
        items.append(_js_get(result, "value"))
    _js_ob_close(iterator, True)
    return items


def _js_ob_iterable(value):
    """`_js_iterable` of an object with a side record (J105-RFX, RFR B1: `new Map/Set/WeakMap/WeakSet`,
    `Object.fromEntries`, `Promise.all`): its own `@@iterator`, step by step; else V8's TypeError."""
    if _JS_SYM_ITERATOR in value._js_side.props:
        stepped = _js_ob_iterate(value)
        if stepped is not None:
            return stepped
    _js_not_iterable(value)
    raise TypeError("crabpot: iterating this value is outside the subset")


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


# ---------------------------------------------------------------- builtin prototypes as values (5.5, 7.2)


def _js_ob_proto_is_prototype_of(value=_JS_UNDEFINED, *, _js_this=_JS_UNDEFINED):
    """`Object.prototype.isPrototypeOf(value)`: whether `this` is on `value`'s prototype chain."""
    if not _js_ob_is_object(value):
        return False
    _js_ob_to_object(_js_this)
    proto = _js_get_prototype_of(value)
    while proto is not None:
        if proto is _js_this:
            return True
        proto = _js_get_prototype_of(proto)
    return False


def _js_ob_proto_property_is_enumerable(key=_JS_UNDEFINED, *, _js_this=_JS_UNDEFINED):
    """`Object.prototype.propertyIsEnumerable(key)` of an object with a side record or a proxy (the
    core's `_js_object_proto_property_is_enumerable`, the one value, sends those here): an own
    enumerable property."""
    key = _js_ob_key(key)
    _js_ob_to_object(_js_this)
    prop = _js_ob_own(_js_this, key)
    return prop is not None and prop.enumerable


def _js_ob_proto_to_locale_string(*_args, _js_this=_JS_UNDEFINED):
    """`Object.prototype.toLocaleString()`: Invoke(this, "toString")."""
    _js_ob_to_object(_js_this)
    return _js_call_member(_js_this, "toString", "toString")()


def _js_ob_proto_value_of(*_args, _js_this=_JS_UNDEFINED):
    """`Object.prototype.valueOf()`: ToObject(this); a primitive's wrapper is J105-RF2 row 2's."""
    _js_ob_to_object(_js_this)
    if _js_is_primitive(_js_this) or type(_js_this) is _JsSymbol:
        raise TypeError("crabpot: Object.prototype.valueOf of a primitive is outside the subset")
    return _js_this


def _js_ob_fn_proto_tostring(*_args, _js_this=_JS_UNDEFINED):
    """`Function.prototype.toString` (7.2, o62): a builtin's `function Map() { [native code] }`,
    a bound function's and `Function.prototype`'s `function () { [native code] }`, a compiled
    function's or class's source text (DR20's sidecar); a non-function is V8's TypeError."""
    fn = _js_this
    if fn is _JS_FUNCTION_PROTOTYPE:
        return _js_function_source(fn)
    if not callable(fn) or _js_typeof(fn) != "function" or isinstance(fn, _JsPrototype):
        raise _JsTypeError("Function.prototype.toString requires that 'this' be a Function")
    if isinstance(fn, type) and fn.__dict__.get("_js_native") is not None:
        return f"function {fn._js_native}() {{ [native code] }}"
    return _js_function_source(fn)


def _js_ob_m_member(receiver, key, builtin, args, text=None):
    """`receiver.<key>(...args)` for `hasOwnProperty` / `propertyIsEnumerable` (J105-RF2 rows
    `method.hasOwnProperty`, `method.propertyIsEnumerable`): [[Get]] of `key`, then a call with
    `receiver` as `this`. A primitive, array or plain object answers `Object.prototype`'s method at
    once; an object with a chain of its own (a promoted or null-prototype object, a class instance, a
    proxy, J105-PM1's constructed objects) reads it, so a method of its own or of its prototype runs
    instead. `null` / `undefined` are V8's TypeError; a receiver without the method (V8: `<source>
    is not a function`, worded by the call's text) stops loudly."""
    if receiver is None or receiver is _JS_UNDEFINED:
        raise _JsTypeError(f"Cannot read properties of {_js_str(receiver)} (reading '{key}')")
    kind = type(receiver)
    if kind is dict or kind is list or kind is str or _js_is_primitive(receiver):
        return builtin(*args[:1], _js_this=receiver)
    fn = _js_get(receiver, key)
    if fn is builtin:
        return builtin(*args[:1], _js_this=receiver)
    if _js_typeof(fn) != "function":
        if text is not None:
            # J105-RFX (RFR B6): V8 words it by the call's source text.
            raise _JsTypeError(f"{text} is not a function")
        raise TypeError(f"crabpot: .{key}() of a receiver without the method is outside the subset")
    return _js_call_this(fn, receiver, list(args))


def _js_m_hasOwnProperty(receiver, *args, _js_text=None):
    """`receiver.hasOwnProperty(key)` (`_js_ob_m_member`)."""
    return _js_ob_m_member(receiver, "hasOwnProperty", _js_object_proto_has_own_property, args, _js_text)


def _js_m_propertyIsEnumerable(receiver, *args, _js_text=None):
    """`receiver.propertyIsEnumerable(key)` (`_js_ob_m_member`)."""
    return _js_ob_m_member(
        receiver, "propertyIsEnumerable", _js_object_proto_property_is_enumerable, args, _js_text
    )


# The members `Object.prototype` answers as values (5.5); `constructor` (the `Object` value) is
# J105-FM4's, `__proto__` and the legacy accessors J105-PM1's: those stay the inherited refusal.
_JS_OB_PROTO_MEMBERS: _Final = {
    "hasOwnProperty": _js_object_proto_has_own_property,
    "isPrototypeOf": _js_ob_proto_is_prototype_of,
    "propertyIsEnumerable": _js_object_proto_property_is_enumerable,
    "toString": _js_object_proto_tostring,
    "toLocaleString": _js_ob_proto_to_locale_string,
    "valueOf": _js_ob_proto_value_of,
}


def _js_ob_iterator_self(*_args, _js_this=_JS_UNDEFINED):
    """%IteratorPrototype%[@@iterator] (27.1.2.1): its `this`."""
    return _js_this


def _js_ob_async_iterator_self(*_args, _js_this=_JS_UNDEFINED):
    """%AsyncIteratorPrototype%[@@asyncIterator] (27.1.3.1): its `this`."""
    return _js_this


def _js_ob_register_natives():
    """Each builtin method value reads its `this`, and its text, `name` and `length` are V8's: the
    core's one table of them (`_JS_OBJECT_PROTO_FACES`, J105-FMX), which `_js_function_source` and
    `_js_function_face` read; the core's own entries are kept."""
    for name, fn in _JS_OB_PROTO_MEMBERS.items():
        if fn not in _JS_OBJECT_PROTO_FACES:
            _js_this_fn(fn)
            _JS_OBJECT_PROTO_FACES[fn] = (name, 0 if name in ("toLocaleString", "valueOf") else 1)
    _js_this_fn(_js_ob_fn_proto_tostring)
    _JS_OBJECT_PROTO_FACES[_js_ob_fn_proto_tostring] = ("toString", 0)
    _js_this_fn(_js_ob_iterator_self)
    _JS_OBJECT_PROTO_FACES[_js_ob_iterator_self] = ("[Symbol.iterator]", 0)
    _js_this_fn(_js_ob_async_iterator_self)
    _JS_OBJECT_PROTO_FACES[_js_ob_async_iterator_self] = ("[Symbol.asyncIterator]", 0)


_js_ob_register_natives()


def _js_ob_proto_member(key):
    """`Object.prototype[key]`, read off any object that inherits it (`({}).hasOwnProperty`): the
    builtin method value; any other inherited name stays the inherited refusal."""
    member = _JS_OB_PROTO_MEMBERS.get(key)
    if member is None:
        raise _js_inherited(key)
    return member


# ---------------------------------------------------------------- Object(value) (5.6, o41)


class _JsObWrapper:
    """`Object(primitive)`: a wrapper object around a string, number, boolean or BigInt (5.6, o41).
    `typeof` is `object`; its identity is its own (`Object(1) === Object(1)` is false) while `==`
    compares through ToPrimitive (the primitive); a property read, `in` and `Object.keys` see what
    the primitive's own and prototype properties are (`Object('ab').length`, `'1' in Object('ab')`).
    Any other use is the core's loud stop for an unmodelled value."""

    __slots__ = ("_js_value",)

    def __init__(self, value):
        self._js_value = value

    def _js_read(self, key):
        """`_js_get`'s hook: the primitive's own property or its prototype's."""
        return _js_get(self._js_value, key)

    def _js_unwrap(self):
        """ToPrimitive of the wrapper: its [[PrimitiveValue]] (the prototype's `valueOf`)."""
        return self._js_value

    def _js_has(self, key):
        """`key in wrapper`: a string's indices and `length`, then the prototype's names."""
        value = self._js_value
        if type(key) is _JsSymbol:
            return False
        if type(value) is str:
            if key == "length":
                return True
            index = _js_index_key(key)
            if index is not None and _js_str(index) == key and 0 <= index < _js_len(value):
                return True
            return key in _JS_STRING_METHODS
        if type(value) in (int, float):
            return key in _JS_NUMBER_METHODS
        return key in _JS_OBJECT_PROTO_NAMES

    def _js_keys(self):
        """`Object.keys(wrapper)`: a string's indices, nothing for any other primitive."""
        value = self._js_value
        return [str(i) for i in range(_js_len(value))] if type(value) is str else []

    def _js_wrapper_tag(self):
        value = self._js_value
        if isinstance(value, bool):
            return "Boolean"
        if type(value) is str:
            return "String"
        return "BigInt" if isinstance(value, _JsBigInt) else "Number"


def _js_ob_object(value=_JS_UNDEFINED):
    """`Object(value)` and `new Object(value)` (ToObject, 5.6): an object as it is; `null`,
    `undefined` and no argument a new plain object; a primitive its wrapper; a symbol stops loudly
    (its wrapper is not modelled)."""
    if value is None or value is _JS_UNDEFINED:
        return {}
    if type(value) is _JsSymbol:
        raise TypeError("crabpot: Object(symbol) is outside the subset")
    if _js_is_primitive(value):
        return _JsObWrapper(value)
    return value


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
    if isinstance(obj, _JsProxyBase):
        return obj._px_get(key, obj if receiver is _JS_UNDEFINED else receiver)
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
    property or a non-extensible object. J105-RF2: a proxy's [[Set]]; a proxy receiver is written
    through its own traps (OrdinarySet, o61); any other receiver than the target is outside the
    subset."""
    _js_ob_needs_object("set", obj)
    key = _js_ob_key(key)
    if isinstance(obj, _JsProxyBase):
        return obj._px_set(key, value, obj if receiver is _JS_UNDEFINED else receiver)
    if isinstance(receiver, _JsProxyBase):
        return receiver._px_ordinary_set(obj, key, value, receiver)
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
    if isinstance(obj, _JsProxyBase):
        return obj._px_delete(_js_ob_key(key))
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
    if isinstance(fn, _JsProxyBase) and callable(fn):
        return fn._px_call(this, _js_ob_array_like(args))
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
    function constructor is J105-PM1's. J105-RF2: a proxy's [[Construct]]."""
    if isinstance(target, _JsProxyBase) and callable(target):
        return target._px_construct(_js_ob_array_like(args), target if new_target is _JS_UNDEFINED else new_target)
    if isinstance(target, type) and _js_ob_issubclass(target) and (
        new_target is _JS_UNDEFINED or new_target is target
    ):
        return target(*_js_ob_array_like(args))
    if not _js_ob_callable(target):
        raise _JsTypeError(f"{_js_ob_text(target)} is not a constructor")
    raise TypeError("crabpot: Reflect.construct of anything but a compiled class is outside the subset")


def _js_ob_issubclass(cls):
    try:
        return _js_b_issubclass(cls, _JS_OBJECT_CLASS)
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


# ---------------------------------------------------------------- moved from the core (J105-RF2, the 455,000-byte limit)
# symbol keys on builtin values (RF1, 4.2-4.3) and the weak tables' holders (RF2, 7.3): run only when a symbol key or a
# weak collection is met, which loads this file.


def _js_ob_in_symbol(key, obj):
    """J105-CM1 (row B): `symbol in obj`; a primitive is Node's TypeError, as for any key. J105-RF1
    (object model 4.2): an object with a side record answers its own symbol keys; a builtin value
    answers the well-known symbols its prototype chain carries (Node v26.13.0); a plain object
    holds none and inherits none."""
    if obj is None or obj is _JS_UNDEFINED or isinstance(
        obj, (str, bool, int, float, _JsBigInt, _JsSymbol)
    ):
        text = _js_symbol_text(obj) if type(obj) is _JsSymbol else _js_str(obj)
        raise _JsTypeError(
            f"Cannot use 'in' operator to search for '{_js_symbol_text(key)}' in {text}"
        )
    if (type(obj) is _JsObj or isinstance(obj, _JS_OBJECT_CLASS)) and obj._js_side is not None:
        if key in obj._js_side.props:
            return True
    if isinstance(obj, (dict, _JS_OBJECT_CLASS)):
        if isinstance(obj, _JS_OBJECT_CLASS) and key is _JS_SYM_ITERATOR:
            return any("__iter__" in k.__dict__ for k in type(obj).__mro__)
        return False
    found = _js_ob_builtin_symbol(obj, key)
    if found is not None:
        return found is not False
    raise _js_python_object(obj, "a symbol in")


def _js_ob_builtin_symbol(obj, key):
    """J105-RF1 (object model 4.3): what a builtin value's prototype chain answers for the symbol
    `key` (`wk.node.txt`, Node v26.13.0): `False` when it has no such property, the value when it is
    a string tag, `True` when it is a method (which the subset does not hand out); `None` for a
    value whose symbols are not modelled."""
    if isinstance(obj, list):
        return True if key is _JS_SYM_ITERATOR or key is _JS_SYM_UNSCOPABLES else False
    if isinstance(obj, str):
        return True if key is _JS_SYM_ITERATOR else False
    if isinstance(obj, (_JsMap, _JsSet)):
        if key is _JS_SYM_ITERATOR:
            return True
        if key is _JS_SYM_TO_STRING_TAG:
            return "Map" if isinstance(obj, _JsMap) else "Set"
        return False
    if isinstance(obj, (_JsWeakMap, _JsWeakSet)):
        if key is _JS_SYM_TO_STRING_TAG:
            return "WeakMap" if isinstance(obj, _JsWeakMap) else "WeakSet"
        return False
    if isinstance(obj, _JsRegExp):
        return key in (_JS_SYM_MATCH, _JS_SYM_MATCH_ALL, _JS_SYM_REPLACE, _JS_SYM_SEARCH, _JS_SYM_SPLIT)
    if isinstance(obj, _JsTimeBase):
        return True if key is _JS_SYM_TO_PRIMITIVE else False
    if type(obj) is _JsSymbol:
        if key is _JS_SYM_TO_STRING_TAG:
            return "Symbol"
        return True if key is _JS_SYM_TO_PRIMITIVE else False
    if isinstance(obj, _JsBigInt):
        return "BigInt" if key is _JS_SYM_TO_STRING_TAG else False
    if isinstance(obj, (bool, int, float)):
        return False
    if isinstance(obj, _JsViewBase) and all(key is not known for known in _JS_OB_WELL_KNOWN.values()):
        # J105-RFX (merge of FM4 row 4, date-fns' `constructFromSymbol in date`): a binary view
        # holds no symbol made by `Symbol()` / `Symbol.for()`; its well-known ones are not modelled.
        return False
    if isinstance(obj, (_JsViewBase, _JsPrototype, _JsLiveIter)) or obj is _JS_GLOBAL_THIS:
        return None
    if callable(obj):
        # Every function inherits `Function.prototype[@@hasInstance]`; its own symbol-keyed
        # properties are J105-PM1's property table.
        return True if key is _JS_SYM_HAS_INSTANCE else False
    return None


def _js_ob_get_symbol(obj, key):
    """J105-RF1 (object model 4.2): `obj[key]`, `key` a symbol, `obj` anything but a `dict`: an own
    symbol-keyed property of an object with a side record, else what its prototype chain answers
    (a string tag as itself; a method JS answers is outside the subset, as every builtin method
    read as a value is); `null` and `undefined` throw V8's TypeError."""
    if obj is None or obj is _JS_UNDEFINED:
        raise _JsTypeError(
            f"Cannot read properties of {_js_str(obj)} (reading '{_js_symbol_text(key)}')"
        )
    if isinstance(obj, _JsProxyBase):
        return obj._px_get(key, obj)
    if isinstance(obj, _JS_OBJECT_CLASS):
        if obj._js_side is not None:
            return _js_ob_get(obj, key, obj)
        if key is _JS_SYM_ITERATOR and any("__iter__" in k.__dict__ for k in type(obj).__mro__):
            raise _js_method_value("[Symbol.iterator]")
        return _JS_UNDEFINED
    if isinstance(obj, (_JS_GENERATOR_TYPE, _JsLiveIter)):
        # J105-RFX (merge of AS #93): a sync iterator (a generator, a Map or Set iterator):
        # %IteratorPrototype%[@@iterator] is `return this`; it has no @@asyncIterator (`for await`
        # then takes its @@iterator).
        if key is _JS_SYM_ITERATOR:
            return _js_ob_iterator_self
        if key is _JS_SYM_ASYNC_ITERATOR:
            return _JS_UNDEFINED
    reader = getattr(type(obj), "_js_read", None)
    if reader is not None and not isinstance(obj, _JsViewBase):
        return reader(obj, key)
    if key is _JS_SYM_ASYNC_ITERATOR and type(obj).__name__ == "_JsAsyncGenerator":
        # J105-RFX (merge of AS #93): %AsyncIteratorPrototype%[@@asyncIterator], `return this`
        # (`gen[Symbol.asyncIterator]() === gen`).
        return _js_ob_async_iterator_self
    found = _js_ob_builtin_symbol(obj, key)
    if found is False:
        return _JS_UNDEFINED
    if type(found) is str:
        return found
    if found is True:
        # The builtin method, as a value that answers `typeof` and comparisons (qs's
        # `value[Symbol.toPrimitive] != null`); calling it is outside the subset.
        return _js_ob_builtin_method(obj, key)
    raise TypeError(
        f"crabpot: reading {_js_symbol_text(key)} of a {type(obj).__name__} is outside the subset"
    )


def _js_ob_weak_hold(table, key, value):
    """J105-RF2 (object model 7.3): `table[id(key)] = (holder, value)`. A key Python can weakly
    reference (a `_JsObj`, a class instance, a function) is held weakly: when it is collected its
    entry goes with it, as JS lets it. A `dict`, a `list` or a symbol cannot be (py07), so it is
    held strongly, which keeps its `id` from being reused while the entry lives. The difference
    shows only through collection timing, which the subset cannot observe (no size, no
    iteration)."""
    ident = id(key)
    try:
        holder = _js_weakref.ref(key, lambda _ref, ident=ident, table=table: table.pop(ident, None))
    except TypeError:
        holder = None
    table[ident] = (key if holder is None else holder, value)


def _js_ob_weak_entries(entries, add, what):
    """`new WeakMap(iterable)` / `new WeakSet(iterable)`: each item added as V8 adds it."""
    if entries is None or entries is _JS_UNDEFINED:
        return
    for entry in _js_iterable(entries):
        if what == "map":
            _js_map_entry(entry)
            add(_js_get(entry, 0), _js_get(entry, 1))
        else:
            add(entry)


# ---------------------------------------------------------------- core helpers moved here (J105-RFX)


def _js_ob_define_data(obj, key, value):
    """J105-RF1 (object model 2.3): `Object.defineProperty(obj, key, { value, writable: true,
    enumerable: true, configurable: true })`, the compile-time default descriptor: on a plain
    object an own data property (`__proto__` too) unless it is frozen (V8's texts); anything else
    through the full algorithm. Answers `obj`. (J105-RFX: moved from the core, its size limit.)"""
    if type(obj) is dict or (type(obj) is _JsObj and obj._js_side is None):
        if type(key) is not str:
            if type(key) is _JsSymbol:
                return _js_ob_define_property(
                    obj, key, {"value": value, "writable": True, "enumerable": True, "configurable": True}
                )
            key = _js_str(key)
        if _JS_FROZEN and id(obj) in _JS_FROZEN:
            if key in obj:
                raise _JsTypeError(f"Cannot redefine property: {key}")
            raise _JsTypeError(f"Cannot define property {key}, object is not extensible")
        dict.__setitem__(obj, key, value)
        return obj
    return _js_ob_define_property(
        obj, key, {"value": value, "writable": True, "enumerable": True, "configurable": True}
    )


def _js_ob_json_own(value):
    """J105-RF1 (object model 3.3, o18, o75): `JSON.stringify` of an object with a side record or
    a class instance: the own enumerable string keys, each read with [[Get]] (a getter runs);
    symbol keys are skipped. (J105-RFX: moved from the core's `_js_json`, its size limit.)"""
    if isinstance(value, _JS_OBJECT_CLASS) and (
        "toJSON" in value.__dict__ or "toJSON" in _js_class_names(type(value), "_js_own_methods")
    ):
        raise TypeError("crabpot: JSON.stringify of a class instance with a toJSON is outside the subset")
    parts = []
    for key in _js_own_property_names(value):
        part = _js_json(_js_get(value, key))
        if part is not None:
            parts.append(_js_json_quote(key) + ":" + part)
    return "{" + ",".join(parts) + "}"


def _js_ob_spread(value):
    """J105-RF1 (object model 3.3, o24, o68) / RF2 (7.1): `{...value}` of an object with a side
    record (getters run, values copied) or a proxy (CopyDataProperties, each enumerable own key
    read in turn); an enumerable symbol key would be copied too, which a plain `dict` cannot hold
    (rule R). (J105-RFX: moved from the core's `_js_spread`.)"""
    pairs = value._px_enumerable_entries() if isinstance(value, _JsProxyBase) else _js_ob_enumerable_entries(value)
    if any(type(key) is _JsSymbol for key, _ in pairs):
        raise _js_ob_rule_r()
    return dict(pairs)


def _js_ob_object_tag(value):
    """`Object.prototype.toString`'s tag (J105-RFX: moved from the core's `_js_object_tag`): a
    promoted object's own string @@toStringTag (4.3), a weak collection's name (7.3), a wrapper's
    primitive's (5.6), a proxy's IsArray / callable then its @@toStringTag (7.1)."""
    if type(value) is _JsObj:
        own = _js_ob_get(value, _JS_SYM_TO_STRING_TAG, value) if value._js_side is not None else None
        return own if type(own) is str else "Object"
    if isinstance(value, (_JsWeakMap, _JsWeakSet, _JsWeakRef)):
        return type(value).__name__[3:]
    if isinstance(value, _JsProxyBase):
        tag = value._px_tag()
        own = value._px_get(_JS_SYM_TO_STRING_TAG, value)
        return own if type(own) is str else tag
    return value._js_wrapper_tag()


def _js_ob_weak_ref_init(ref, target):
    """J105-RF2 (7.3): `new WeakRef(target)`; a target Python cannot weakly reference is held
    strongly (JS may keep it as long)."""
    if not _js_weak_key(target):
        raise _JsTypeError("WeakRef: invalid target")
    try:
        ref._ref, ref._strong = _js_weakref.ref(target), None
    except TypeError:
        ref._ref, ref._strong = None, target


def _js_ob_weak_ref_read(key):
    """`ref.deref` read as a value is a method value (FM's), any other key `undefined`."""
    if key == "deref":
        raise _js_method_value(key)
    return _JS_UNDEFINED


def _js_ob_weak_ref_deref(ref):
    if ref._ref is None:
        return ref._strong
    target = ref._ref()
    return _JS_UNDEFINED if target is None else target


def _js_ob_own_names(value):
    """EnumerableOwnProperties' keys (J105-RFX: moved from the core's `_js_own_property_names`): a
    proxy's [[OwnPropertyKeys]], then each string key's [[GetOwnProperty]] in turn (7.1); none for
    a builtin prototype (its members are not enumerable, 5.5) or a weak collection (7.3); a
    wrapper's (5.6, a string's indices)."""
    if isinstance(value, _JsProxyBase):
        return value._px_enumerable_keys()
    if isinstance(value, (_JsPrototype, _JsWeakMap, _JsWeakSet, _JsWeakRef)):
        return []
    return value._js_keys()

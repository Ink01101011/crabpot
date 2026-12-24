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
    _js_module_getattr,
    _js_weak_key,
    _Final,
    _JS_ARGUMENTS_OBJECTS,
    _JS_THIS_FNS,
    _JS_ERROR_CLASS,
    _JS_FN_PROPS,
    _JS_ARRAY_PROPS,
    _JS_FROZEN,
    _JS_FUNCTION_PROTOTYPE,
    _JS_GENERATOR_TYPE,
    _JS_GLOBAL_THIS,
    _JS_HOLEY_CLASS,
    _JS_ITER_TYPES,
    _JS_MATCH_ARRAY_CLASS,
    _JS_NUMBER_METHODS,
    _JS_METHOD_VALUES,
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
    _js_b_bytearray,
    _JsBuiltin,
    _JS_BUILTIN_PROTO_LABELS,
    _js_call_member,
    _js_arguments_callee,
    _js_b_property,
    _js_call_this,
    _js_helper,
    _js_re,
    _js_class_names,
    _js_delete,
    _js_error_text_quiet,
    _js_function_source,
    _js_function_face,
    _js_get,
    _js_get_prototype_of,
    _js_has_own_member,
    _js_importlib,
    _js_in,
    _js_index_key,
    _js_itertools,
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
    _js_takes_this,
    _js_this_fn,
    _js_to_integer,
    _js_to_primitive,
    _js_truthy,
    _js_typeof,
    _js_weakref,
    _js_types,
    _JsModuleNs,
    _mypyc_attr,
    _js_function_entry,
    _js_functools,
    _JS_BIGINT_FN,
    _JS_BUILTIN_TABLE,
    _JS_BUILTIN_VALUES,
    _JS_PROTOTYPES,
    _JS_REGEXP_PROPS,
    _js_builtin_prototype,
    _JS_VIEW_KINDS,
    _JS_V_OBJECT,
    _JsBigIntPrototype,
    _js_b_hasattr,
    _js_builtin_kind,
    _js_instanceof,
    _js_outside,
    _js_from_units,
)

__all__ = [
    "_JsObProp",
    "_JsObSide",
    "_JsObClassSide",
    "_js_ob_locked",
    "_js_ob_side",
    "_JsObStackProp",
    "_JS_OB_RULE_R",
    "_JS_OB_COUNT_RULE_R",
    "_js_ob_rule_r",
    "_js_ob_call",
    "_js_ob_text",
    "_js_ob_builtin_text",
    "_js_ob_ctor_text",
    "_js_ob_key",
    "_js_ob_key_text",
    "_js_ob_proto_error",
    "_js_ob_is_object",
    "_js_ob_own",
    "_js_ob_kind",
    "_js_ob_has_own",
    "_js_ob_own_keys",
    "_js_ob_keys",
    "_js_ob_enumerable_entries",
    "_js_ob_assign_from",
    "_js_ob_to_primitive",
    "_js_ob_tag_text",
    "_js_ob_ordinary_to_primitive",
    "_js_ob_to_string_call",
    "_js_ob_chain_to_primitive",
    "_js_ob_pairs",
    "_js_ob_in",
    "_js_ob_get",
    "_js_ob_class_symbol",
    "_js_ob_get_own_value",
    "_js_ob_put_error",
    "_js_ob_put",
    "_js_ob_setattr",
    "_js_ob_instance_text",
    "_js_ob_getattr",
    "_js_ob_delete",
    "_JsObDesc",
    "_JsObAbsent",
    "_JS_OB_ABSENT",
    "_js_ob_to_descriptor",
    "_js_ob_callable",
    "_js_ob_same_value",
    "_JS_OB_NEW_PROPS",
    "_js_ob_validate_and_apply",
    "_js_ob_plain",
    "_js_ob_define",
    "_js_ob_reorder",
    "_js_ob_rule_r_define",
    "_js_ob_hidden",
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
    "_js_ob_null_proto",
    "_js_ob_build",
    "_js_ob_get_iterator",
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
    "_js_ob_of_runtime",
    "_js_ob_class_proto",
    "_js_ob_method_value",
    "_js_ob_fn_holder",
    "_js_ob_fn_prototype",
    "_js_ob_fn_get",
    "_js_ob_fn_put",
    "_js_ob_fn_delete",
    "_JS_OB_FN_SYMBOLS",
    "_JS_OB_FN_PROTO_NAMES",
    "_js_ob_fn_in",
    "_js_ob_construct",
    "_js_ob_chain_instance",
    "_js_ob_on_chain",
    "_js_ob_instance_of",
    "_js_ob_arguments_values",
    "_js_ob_arguments_write",
    "_js_ob_arguments",
    "_js_ob_class_extends",
    "_JS_OB_NT_FNS",
    "_js_ob_new_target_fn",
    "_js_ob_construct_call",
    "_JS_OB_CTOR_FNS",
    "_JS_OB_NOT_CTOR_FNS",
    "_js_ob_ctor_fn",
    "_js_ob_is_ctor",
    "_js_ob_ctor_state",
    "_JsObStaticThis",
    "_js_ob_get_prototype_of",
    "_js_ob_constructor_of",
    "_js_ob_json_halves",
    "_js_ob_chain_method",
    "_JS_OB_CJS_NS",
    "_js_ob_cjs_has_own",
    "_js_ob_cjs_ns",
    # J105-G1B (row 3): a hole in an array literal.
    "_js_ob_array_holes",
    # J105-G1B (row 1): builtin statics and `Array.prototype` methods read as values.
    "_JS_OB_V_CREATE",
    "_JS_OB_V_GETOWNPROPERTYSYMBOLS",
    "_JS_OB_ARRAY_METHOD_VALUES",
    "_js_ob_array_method",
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


class _JsObClassSide(_JsObSide):
    """J105-PMX (PMR B2): the side record of a compiled class's prototype object
    (`_js_ob_class_proto`). Its instances read the Python class, not this object, so a change to
    it (a write, a delete, a definition, freezing it, a new prototype) stops loudly."""

    __slots__ = ()


def _js_ob_locked(obj):
    """A change to an object whose changes the model cannot carry (`_JsObClassSide`, an arguments
    object): stops loudly."""
    if type(obj._js_side) is _JsObClassSide:
        name = _JS_OB_CLASS_OF[id(obj)]._js_name
        raise TypeError(f"crabpot: changing {name}.prototype (the prototype object of a compiled class) is outside the subset")
    _js_ob_arguments_write()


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
                _js_helper("_js_error_side")(obj, side, frozen is not True)
            object.__setattr__(obj, "_js_frozen", side)
    return side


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


def _js_ob_ctor_text(obj):
    """J105-PMX (PMR B6): how V8 names a promoted object in a TypeError (JSReceiver::
    GetConstructorName): `#<Name>` of the first own `constructor` data property along its chain (not
    its own) that is a function named other than `Object`; else `#<Object>`. `new F` is `#<F>`
    through `F.prototype.constructor`."""
    proto = obj._js_proto if type(obj) is _JsObj else _js_ob_proto_of(obj)
    while proto is not None and proto is not _JS_OBJECT_PROTOTYPE:
        kind = type(proto)
        if kind is _JsObj:
            prop = _js_ob_own(proto, "constructor")
            value = None if prop is None or prop.accessor else prop.value
        elif isinstance(proto, dict):
            value = proto.get("constructor")
        else:
            value = None
        if value is not None and _js_typeof(value) == "function":
            name = _js_get(value, "name")
            if type(name) is str and name and name != "Object":
                return f"#<{name}>"
        proto = _js_ob_proto_of(proto)
    return "#<Object>"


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


def _js_ob_proto_error(proto):
    """V8's TypeError for a prototype that is neither an object nor null."""
    return _JsTypeError(f"Object prototype may only be an Object or null: {_js_ob_text(proto)}")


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
            if not prop.accessor and type(key) is str:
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
            if _JS_ARRAY_PROPS:
                return _js_helper("_js_xp_own")(obj, key)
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
        if key == "prototype" and _js_ob_is_ctor(obj):
            _js_ob_fn_prototype(obj)
        holder = _JS_FN_PROPS.get(obj)
        return None if holder is None else _js_ob_own(holder, key)
    if isinstance(obj, _JsRegExp):
        if key == "lastIndex":
            return _JsObProp(False, obj.last_index, None, None, True, False, False)
        return _js_module_getattr("_js_regexp_bare")(obj, "a property descriptor") or None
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
    if (kind is _JsObj or isinstance(obj, _JS_OBJECT_CLASS)) and obj._js_side is not None:
        side = obj._js_side
        props = side.props
        keys = [k for k in side.order if type(k) is str] if strings else []
        if keys and kind is not _JsObj:
            keys = [k for k in keys if k in obj.__dict__ or k in props]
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
    if not strings:
        return [] if isinstance(obj, _JsRegExp) else _js_helper("_js_member_symbol_own")(obj, enumerable_only)
    if enumerable_only:
        own = symbols and kind in (_js_types.FunctionType, _JsBound)
        return _js_own_property_names(obj) + (_js_ob_own_keys(obj, False, True, True) if own else [])
    if isinstance(obj, _JS_OBJECT_CLASS):
        if isinstance(obj, _JS_ERROR_CLASS):
            raise TypeError("crabpot: the own property names of an Error are outside the subset")
        return _js_own_property_names(obj)
    if isinstance(obj, list):
        if type(obj) is _JS_MATCH_ARRAY_CLASS:
            raise TypeError("crabpot: the own property names of a match array are outside the subset")
        return _js_helper("_js_xp_own_names")(obj)
    if isinstance(obj, str):
        return [str(i) for i in range(_js_len(obj))] + ["length"]
    if isinstance(obj, (bool, int, float, _JsBigInt, _JsSymbol, _JsMap, _JsSet)):
        return []
    if isinstance(obj, _JsRegExp):
        return _js_module_getattr("_js_regexp_bare")(obj, "the own property names") or ["lastIndex"]
    raise TypeError(f"crabpot: the own property names of {_js_ob_kind(obj)} are outside the subset")


def _js_ob_keys(obj):
    """`Object.keys(obj)` of a value with a side record: the own enumerable string keys."""
    return _js_ob_own_keys(obj, True, False, True)


def _js_ob_enumerable_entries(obj, taken=()):
    """The own enumerable properties, strings then symbols, each read with [[Get]] at its turn (so
    a getter runs): what spread and `Object.assign` copy (3.3, o24, o68). A key deleted by an
    earlier getter is skipped, as CopyDataProperties re-reads each descriptor; so is one in `taken`
    (a pattern's `...rest`), unread."""
    out = []
    for key in _js_ob_own_keys(obj, True, True, True):
        prop = None if key in taken else _js_ob_own(obj, key)
        if prop is not None and prop.enumerable:
            out.append((key, _js_ob_get(obj, key, obj)))
    return out


def _js_ob_assign_from(target, source, receiver=None):
    """`Object.assign`'s copy of one source with a side record (o07): for each own key (strings,
    then symbols) still own and enumerable at its turn, [[Get]] from the source (a getter runs,
    `this` the source, or `receiver`: J105-PMX, a function whose property table `source` is),
    then [[Set]] on the target (a setter runs)."""
    for key in _js_ob_own_keys(source, True, True, False):
        prop = _js_ob_own(source, key)
        if prop is not None and prop.enumerable:
            _js_put(target, key, _js_ob_get(source, key, source if receiver is None else receiver))


def _js_ob_to_primitive(value, hint):
    """ToPrimitive of an object with a side record. An own `@@toPrimitive` (o26) is called with
    the hint (`default`, `number` or `string`) and `this` = the object; a primitive answer is the
    result, an object one V8's TypeError; `undefined` or `null` (or none) falls back to
    OrdinaryToPrimitive; a value that is not a function is V8's `<typeof> <value> is not a
    function` for a number (any other is refused)."""
    ordinary = _js_ob_ordinary_to_primitive
    if type(value) is _JsObj and value._js_proto is not _JS_OBJECT_PROTOTYPE:
        ordinary = _js_ob_chain_to_primitive
    elif value._js_side is None or _JS_SYM_TO_PRIMITIVE not in value._js_side.props:
        return ordinary(value, hint)
    exotic = _js_ob_get(value, _JS_SYM_TO_PRIMITIVE, value)
    if exotic is None or exotic is _JS_UNDEFINED:
        return ordinary(value, hint)
    if not _js_ob_callable(exotic):
        if isinstance(exotic, (int, float)) and not isinstance(exotic, bool):
            raise _JsTypeError(f"number {_js_str(exotic)} is not a function")
        raise TypeError("crabpot: a @@toPrimitive that is not a function is outside the subset")
    result = _js_ob_call(exotic, value, (hint,))
    if _js_is_primitive(result) or type(result) is _JsSymbol:
        return result
    raise _JsTypeError("Cannot convert object to primitive value")


def _js_ob_tag_text(value):
    """`Object.prototype.toString` of an object of the program: its `@@toStringTag`, else `Object`."""
    tag = _js_ob_get(value, _JS_SYM_TO_STRING_TAG, value)
    return f"[object {tag}]" if type(tag) is str else "[object Object]"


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
                return _js_ob_tag_text(value)
            continue
        result = _js_call_this(method, value, ())
        if _js_is_primitive(result) or type(result) is _JsSymbol:
            return result
    raise _JsTypeError("Cannot convert object to primitive value")


def _js_ob_to_string_call(receiver, args, text):
    """`receiver.toString(...args)`: its own function's answer as it is. `text`: the callee's, for V8's TypeError."""
    if type(receiver) is _JsObj and _js_ob_chain_find(receiver, "toString") is None and _js_ob_chain_ends_at_object(receiver):
        return _js_ob_tag_text(receiver)
    if text is not None:
        return _js_call_member(receiver, "toString", text)(*args)
    own = _js_get(receiver, "toString")
    if not _js_ob_callable(own):
        raise _JsTypeError("{" + "(intermediate value)" * len(receiver) + "}.toString is not a function")
    return _js_ob_call(own, receiver, args)


def _js_ob_chain_to_primitive(value, hint):
    """J105-PM1 (object model 5.1, 5.4): OrdinaryToPrimitive of an object with its own prototype:
    `toString` / `valueOf` are read along the chain and run with `this` = the object; `Object.prototype`'s `toString` answers `[object Object]` (its `@@toStringTag` read);
    with no prototype at all neither exists, V8's TypeError."""
    reaches_object = _js_ob_chain_ends_at_object(value._js_proto)
    for name in ("toString", "valueOf") if hint == "string" else ("valueOf", "toString"):
        found = _js_ob_own(value, name)
        if found is None:
            found = _js_ob_chain_find(value._js_proto, name)
            found = None if found is None else found[1]
        if found is None:
            if name == "toString" and reaches_object:
                return _js_ob_tag_text(value)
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
    return [(key, _js_get(source, key)) for key in _js_ob_own_keys(source, True, True, True)]


def _js_ob_in(key, obj):
    """`key in obj` for a value with a side record: own keys, then `Object.prototype`'s names."""
    if _js_ob_own(obj, key) is not None:
        return True
    if type(obj) is _JsObj and obj._js_proto is None:
        # J105-RF2 (object model 5.4): a null-prototype object inherits nothing.
        return False
    if type(obj) is _JsObj and obj._js_proto is not _JS_OBJECT_PROTOTYPE:
        # J105-PM1 (object model 5.1): along the chain.
        return _js_ob_chain_has(obj._js_proto, key)
    return type(key) is str and key in _JS_OBJECT_PROTO_NAMES


# ---------------------------------------------------------------- [[Get]], [[Set]], [[Delete]]


def _js_ob_get(obj, key, receiver):
    """[[Get]] of `obj` (a `_JsObj` or a class instance with a side record, or any object for a
    symbol key) with a getter run as `receiver`'s: own, then `Object.prototype` (no symbol there)."""
    if type(key) is not _JsSymbol and type(key) is not str:
        key = _js_ob_key(key)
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
                if kind is _JsObj or type(key) is _JsSymbol:
                    return prop.value
                return obj.__dict__.get(key, _JS_UNDEFINED)
        if kind is _JsObj:
            proto = obj._js_proto
            if type(key) is str and dict.__contains__(obj, key):
                return dict.__getitem__(obj, key)
            if proto is not _JS_OBJECT_PROTOTYPE and proto is not None:
                # J105-PM1 (object model 5.1): along the chain, a getter run as the receiver's.
                if key == "__proto__" and _js_ob_chain_find(proto, key) is None:
                    # `Object.prototype`'s `__proto__` getter, where the chain reaches it.
                    return proto if _js_ob_chain_ends_at_object(proto) else _JS_UNDEFINED
                return _js_ob_chain_get(proto, key, receiver)
            if type(key) is _JsSymbol or proto is None:
                # J105-RF2 (5.4): a null-prototype object inherits nothing.
                return _JS_UNDEFINED
            if key == "__proto__":
                return proto
            if key in _JS_OBJECT_PROTO_NAMES:
                return _js_ob_proto_member(key)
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


def _js_ob_put_error(prop, key, text):
    """V8's TypeError for a write `prop` refuses (an accessor with no setter, else a read-only property) of
    the object it names `text`."""
    if prop.accessor:
        return _JsTypeError(f"Cannot set property {_js_ob_key_text(key)} of {text} which has only a getter")
    return _JsTypeError(f"Cannot assign to read only property '{_js_ob_key_text(key)}' of object '{text}'")


def _js_ob_put(obj, key, value, receiver=None):
    """[[Set]] in strict code (5.1 without a chain): an own data property is written unless it is
    read-only; an own accessor runs its setter (`this` = the object) or throws without one; a new
    key is added unless the object is not extensible. A plain `dict` meeting a symbol key follows
    rule R."""
    if type(key) is not _JsSymbol and type(key) is not str:
        key = _js_ob_key(key)
    kind = type(obj)
    if kind is _JsObj:
        side = obj._js_side
        if side is not None and (type(side) is _JsObClassSide or _JS_ARGUMENTS_OBJECTS.get(id(obj)) is obj):
            _js_ob_locked(obj)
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
                        raise _js_ob_put_error(inherited, key, _js_ob_ctor_text(obj))
                    _js_ob_call(inherited.set, obj if receiver is None else receiver, (value,))
                    return
                if not inherited.writable:
                    raise _js_ob_put_error(inherited, key, _js_ob_ctor_text(obj))
            if side is None and type(key) is str:
                dict.__setitem__(obj, key, value)
                return
        if side is None:
            side = _js_ob_side(obj)
        prop = side.props.get(key)
        if prop is not None:
            if prop.accessor:
                if prop.set is _JS_UNDEFINED:
                    raise _js_ob_put_error(prop, key, _js_ob_ctor_text(obj))
                _js_ob_call(prop.set, obj if receiver is None else receiver, (value,))
                return
            if not prop.writable:
                raise _js_ob_put_error(prop, key, _js_ob_ctor_text(obj))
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
        return _js_helper("_js_member_symbol_put")(obj, key, value)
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
                raise _js_ob_put_error(prop, key, f"#<{obj._js_name}>")
            _js_ob_call(prop.set, obj, (value,))
            return
        if not prop.writable:
            raise _js_ob_put_error(prop, key, _js_ob_instance_text(obj))
        if type(key) is str:
            object.__setattr__(obj, key, value)
        else:
            prop.value = value
        return
    if type(key) is str and key in obj.__dict__:
        object.__setattr__(obj, key, value)
        return
    hidden = _js_ob_hidden(obj, key)
    if hidden is None:
        # A Python-side attribute of the runtime (none is a JS property): set as it is.
        object.__setattr__(obj, key, value)
        return
    if not side.extensible:
        raise _JsTypeError(f"Cannot add property {_js_ob_key_text(key)}, object is not extensible")
    side.order.append(key)
    if type(key) is str:
        object.__setattr__(obj, key, value)
    if hidden or type(key) is not str:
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
    if type(obj) is _JsObj and (type(obj._js_side) is _JsObClassSide or _JS_ARGUMENTS_OBJECTS.get(id(obj)) is obj):
        _js_ob_locked(obj)
    if type(key) is not _JsSymbol and type(key) is not str:
        key = _js_ob_key(key)
    kind = type(obj)
    if kind is _JsObj and obj._js_side is not None:
        side = obj._js_side
        prop = side.props.get(key)
        if prop is not None:
            if not prop.configurable:
                raise _JsTypeError(f"Cannot delete property '{_js_ob_key_text(key)}' of {_js_ob_ctor_text(obj)}")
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
        if isinstance(obj, _JS_ERROR_CLASS):
            raise TypeError("crabpot: delete on a class instance is outside the subset")
        if key in side.order and _js_ob_hidden(obj, key) is not None:
            side.order.remove(key)
            side.props.pop(key, None)
            obj.__dict__.pop(key, None)
        return True
    _js_ob_to_object(obj)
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


def _js_ob_to_descriptor(desc):
    """ToPropertyDescriptor(desc) (ECMA-262 6.2.6.5), V8's texts (o04); a field may be inherited."""
    if not _js_ob_is_object(desc):
        raise _JsTypeError(f"Property description must be an object: {_js_ob_text(desc)}")
    out = _JsObDesc()
    if type(desc) is dict:
        has, read = desc.__contains__, desc.__getitem__
    else:
        has, read = (lambda k: _js_in(k, desc)), (lambda k: _js_ob_get(desc, k, desc))
    if has("enumerable"):
        out.enumerable = _js_truthy(read("enumerable"))
    if has("configurable"):
        out.configurable = _js_truthy(read("configurable"))
    if has("value"):
        out.value = read("value")
    if has("writable"):
        out.writable = _js_truthy(read("writable"))
    if has("get"):
        getter = read("get")
        if getter is not _JS_UNDEFINED and not _js_ob_callable(getter):
            raise _JsTypeError(f"Getter must be a function: {_js_ob_text(getter)}")
        out.get = getter
    if has("set"):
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


# A new data property and a new accessor, no field given.
_JS_OB_NEW_PROPS: _Final = [_JsObProp(it, _JS_UNDEFINED, _JS_UNDEFINED, _JS_UNDEFINED, False, False, False) for it in (False, True)]


def _js_ob_validate_and_apply(current, desc, extensible, key):
    """ValidateAndApplyPropertyDescriptor (ECMA-262 10.1.6.3) without writing: the property the
    define leaves (`current` itself when nothing changes, else a new `_JsObProp`), or a TypeError
    with V8's text."""
    text = _js_ob_key_text(key)
    if current is None:
        if not extensible:
            raise _JsTypeError(f"Cannot define property {text}, object is not extensible")
        current = _JS_OB_NEW_PROPS[desc.is_accessor()]
    elif not current.configurable:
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
    if desc.is_data() if current.accessor else desc.is_accessor():
        # the other kind of property: nothing of the old one is kept
        current = _JS_OB_NEW_PROPS[not current.accessor]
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
    if type(obj) is _JsObj and (type(obj._js_side) is _JsObClassSide or _JS_ARGUMENTS_OBJECTS.get(id(obj)) is obj):
        if _js_helper("_js_cls_proto_accessor")(obj, key, desc):
            return True
        _js_ob_locked(obj)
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
        if (
            key == "name"
            and isinstance(obj, type)
            and (_js_ob_issubclass(obj) or _js_b_issubclass(obj, _JS_ERROR_CLASS))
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
                if not _js_ob_is_ctor(obj):
                    raise TypeError("crabpot: defining 'prototype' of a function not known as a constructor is outside the subset")
                _js_ob_fn_prototype(obj)
            return _js_ob_define(_js_ob_fn_holder(obj, True, key), key, desc, throw)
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


def _js_ob_hidden(obj, key):
    """J105-EV3: whether `key` is a `_` name the class does not declare: no reflective read sees the bare
    attribute, so its side record names it. `None` for a name the runtime or Python uses itself."""
    if type(key) is not str or key[:1] != "_" or key in _js_class_names(type(obj), "_js_own"):
        return False
    return None if key[:4] == "_js_" or key[:2] == key[-2:] == "__" else True


def _js_ob_define_instance(obj, key, desc):
    """A define on a compiled class instance (2.5): the side record holds the flags (and an
    accessor); a data property's value stays the instance attribute."""
    side = obj._js_side
    current = _js_ob_own(obj, key)
    extensible = obj._js_frozen is not True if side is None else side.extensible
    result = _js_ob_validate_and_apply(current, desc, extensible, key)
    if result is current:
        return True
    hidden = _js_ob_hidden(obj, key)
    if hidden is None or type(key) is str and type(getattr(type(obj), key, None)) is _js_b_property:
        # An accessor of the class would hide the instance's own property from Python's lookup.
        raise TypeError(f"crabpot: defining {key!r} on an instance is outside the subset")
    if side is None and type(key) is str and _js_ob_plain(result) and not hidden and not (
        key in ("message", "stack") and isinstance(obj, _JS_ERROR_CLASS)
    ):
        obj.__dict__[key] = result.value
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
        obj.__dict__[key] = result.value
        if _js_ob_plain(result) and not hidden and not isinstance(obj, _JS_ERROR_CLASS):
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
        if index is None or _js_str(index) == key and index <= len(obj):
            _js_put(obj, key, result.value)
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
    _js_ob_to_object(props)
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
    """ToObject's TypeError for `null` and `undefined`; any other value is answered as it is."""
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
    if type(side) is _JsObClassSide:
        _js_ob_locked(obj)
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
        side = _js_ob_side(obj)
        if type(side) is _JsObClassSide:
            _js_ob_locked(obj)
        side.extensible = False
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
    # Any other kind can be neither frozen nor made non-extensible here (both stop loudly).
    return not isinstance(obj, _JsProxyBase) or obj._px_is_extensible()


# ---------------------------------------------------------------- promoted literals (2.3)

# J105-PM1: the marker key of a literal's `__proto__: v` in a `_js_ob_build` pair.
_JS_OB_PROTO_KEY: _Final = _JsObAbsent()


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
                key = _js_ob_key(key)
            if key not in obj and obj._js_side is not None:
                obj._js_side.order.append(key)
            dict.__setitem__(obj, key, value)
    return obj


def _js_ob_get_iterator(obj):
    """GetIterator of `obj` through its own `@@iterator` method; `None` when that is not a function."""
    method = _js_ob_get(obj, _JS_SYM_ITERATOR, obj)
    if not _js_ob_callable(method):
        return None
    iterator = _js_ob_call(method, obj, ())
    if not _js_ob_is_object(iterator):
        raise _JsTypeError("Result of the Symbol.iterator method is not an object")
    return iterator


def _js_ob_iterate(obj):
    """J105-RF1 (object model 4.3): the values an own `@@iterator` method of `obj` yields, a step at
    a time (GetIterator, then IteratorStep until `done`); `None` when the method is not a function
    (the caller words V8's `not iterable`)."""
    iterator = _js_ob_get_iterator(obj)
    if iterator is None or isinstance(iterator, _JS_ITER_TYPES):
        # J105-RFX: a generator method (`*[Symbol.iterator]() {...}`) answers a generator, which
        # steps itself.
        return iterator
    return _js_ob_steps(iterator, _js_get(iterator, "next"))


def _js_ob_next(step, iterator):
    """IteratorStep's call of `next`: V8's TypeError when it is not a function or its result is not an object."""
    if not _js_ob_callable(step):
        if step is not _JS_UNDEFINED:
            raise TypeError("crabpot: an iterator's `next` of this kind is outside the subset")
        raise _JsTypeError("undefined is not a function")
    result = _js_ob_call(step, iterator, ())
    if not _js_ob_is_object(result):
        raise _JsTypeError(f"Iterator result {_js_ob_text(result)} is not an object")
    return result


def _js_ob_steps(iterator, step):
    while True:
        result = _js_ob_next(step, iterator)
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
    iterator = _js_ob_get_iterator(obj)
    if iterator is None:
        return None
    if isinstance(iterator, _JS_ITER_TYPES):
        # J105-RFX: a generator method's generator, one step per name; IteratorClose is its
        # `return()` (a generator's `finally` runs) unless it is done.
        items = list(_js_itertools.islice(iterator, count))
        if len(items) == count and isinstance(iterator, _JS_GENERATOR_TYPE):
            iterator.close()
        return items + [_JS_UNDEFINED] * (count - len(items))
    step = _js_get(iterator, "next")
    items = []
    while len(items) < count:
        result = _js_ob_next(step, iterator)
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
            if key == "prototype":
                return _js_module_getattr("_js_cls_symbol_proto")()  # J105-G1C row 2 (`_class.py`)
            if key == "constructor" or key in _JS_OBJECT_PROTO_NAMES or key in (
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
    if kind is dict and key not in receiver or kind is list or kind is str or _js_is_primitive(receiver):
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
    if key == "size" and isinstance(obj, (_JsMap, _JsSet)):
        # J105-G1RT2: the getter reads the receiver's own entries, and a proxy has none.
        kind = _js_builtin_kind(obj)
        if _js_builtin_kind(receiver) == kind:
            return len(receiver)
        plain = type(receiver) is dict or getattr(receiver, "_js_proto", None) is _JS_OBJECT_PROTOTYPE
        if not plain and not isinstance(receiver, _JsProxyBase):
            raise TypeError(f"crabpot: the size of a {kind} read with this receiver is outside the subset")
        name = "Object" if plain else kind
        raise _JsTypeError(f"Method get {kind}.prototype.size called on incompatible receiver #<{name}>")
    if isinstance(obj, _JsRegExp) and key != "lastIndex" and key in _JS_REGEXP_PROPS:
        # J105-G1RT3: an accessor of RegExp.prototype reads the receiver, `flags` through its eight flag getters.
        if isinstance(receiver, _JsRegExp):
            return _js_get(receiver, key)
        flags = _js_helper("_JS_REGEXP_FLAG_PROPS")
        if key == "flags" and _js_ob_is_object(receiver):
            text = ""  # no generator: `receiver` would be a cell
            for name in sorted(flags, key=flags.get):
                text += flags[name] if _js_truthy(_js_get(receiver, name)) else ""
            return text
        if isinstance(receiver, _JsPrototype) or key == "flags":
            raise TypeError(f"crabpot: a RegExp's {key} read with this receiver is outside the subset")
        raise _JsTypeError(f"RegExp.prototype.{key} getter called on non-RegExp object")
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
    if prop is None and (_js_helper("_js_write_fails")(obj, key) or not _js_ob_is_extensible(obj)):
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
        raise _js_ob_proto_error(proto)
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
    if isinstance(fn, type):
        args = _js_ob_array_like(args)
        if fn.__name__ in _JS_VIEW_KINDS:
            raise _JsTypeError(f"Constructor {_JS_VIEW_KINDS[fn.__name__]} requires 'new'")
        if not _js_ob_issubclass(fn):
            raise TypeError(f"crabpot: Reflect.apply of {fn.__name__} is outside the subset")
        # A builtin Error class (`_JsTypeError` of `TypeError`) makes its error without `new` too.
        if fn.__name__.lower() == f"_js{fn._js_name}".lower():
            return fn(*args)
        raise _JsTypeError(f"Class constructor {fn._js_name} cannot be invoked without 'new'")
    if not _js_ob_callable(fn):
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


def _js_ob_reflect_construct(target=_JS_UNDEFINED, args=_JS_UNDEFINED, *given):
    """`Reflect.construct(C, args)` of a compiled class or a builtin constructor (without a different
    `newTarget`); a function constructor is J105-PM1's. J105-RF2: a proxy's [[Construct]]."""
    new_target = given[0] if given else target
    if given and _js_ob_callable(target) and not _js_ob_callable(new_target):
        raise _JsTypeError(f"{_js_ob_text(new_target)} is not a constructor")
    if isinstance(target, _JsProxyBase) and callable(target):
        return target._px_construct(_js_ob_array_like(args), new_target)
    if args is _JS_UNDEFINED:
        # V8 names the last argument given (`undefined is not a constructor`) when `args` is not.
        raise TypeError("crabpot: Reflect.construct without arguments is outside the subset")
    if new_target is target:
        if isinstance(target, type) and _js_ob_issubclass(target):
            return target(*_js_ob_array_like(args))
        if isinstance(target, type) or type(target) is _JsBuiltin:
            return _js_ob_construct(target, None, *_js_ob_array_like(args))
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


# ---------------------------------------------------------------- core helpers few programs use (J105-RF2)
# symbol keys on builtin values (RF1, 4.2-4.3) and the weak tables' holders (RF2, 7.3): run only when a symbol key or a
# weak collection is met, which loads this file.


def _js_ob_in_symbol(key, obj):
    """J105-CM1 (row B): `symbol in obj`; a primitive is Node's TypeError, as for any key. J105-RF1
    (object model 4.2): an object with a side record answers its own symbol keys; a builtin value
    answers the well-known symbols its prototype chain carries (Node v26.13.0); a plain object
    holds none and inherits none."""
    if type(obj) is _JsObj:
        if obj._js_side is not None and key in obj._js_side.props:
            return True
        return obj._js_proto is not _JS_OBJECT_PROTOTYPE and _js_ob_in(key, obj)  # J105-G1CXc: an inherited one
    if obj is None or obj is _JS_UNDEFINED or isinstance(
        obj, (str, bool, int, float, _JsBigInt, _JsSymbol)
    ):
        text = _js_symbol_text(obj) if type(obj) is _JsSymbol else _js_str(obj)
        raise _JsTypeError(
            f"Cannot use 'in' operator to search for '{_js_symbol_text(key)}' in {text}"
        )
    if isinstance(obj, _JS_OBJECT_CLASS) and obj._js_side is not None and key in obj._js_side.props:
        return True
    if isinstance(obj, (dict, _JS_OBJECT_CLASS)):
        if isinstance(obj, _JS_OBJECT_CLASS) and key is _JS_SYM_ITERATOR:
            return any("__iter__" in k.__dict__ for k in type(obj).__mro__)
        return False
    if callable(obj) and obj in _JS_FN_PROPS and _js_ob_own(_JS_FN_PROPS[obj], key) is not None:
        return True
    found = _js_ob_builtin_symbol(obj._js_value if type(obj) is _JsObWrapper else obj, key)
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
    if isinstance(obj, (_JsPrototype, _JsLiveIter)) or obj is _JS_GLOBAL_THIS:
        return None
    if callable(obj) and not isinstance(obj, _JsViewBase):
        # Every function inherits `Function.prototype[@@hasInstance]`; its own symbol-keyed
        # properties are J105-PM1's property table.
        return True if key is _JS_SYM_HAS_INSTANCE else False
    return _js_helper("_js_member_symbol")(obj, key)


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
    if callable(obj) and obj in _JS_FN_PROPS and (own := _js_ob_fn_get(obj, key)) is not _JS_OB_MISSING:
        return own
    if isinstance(obj, _JS_OBJECT_CLASS):
        if obj._js_side is not None:
            return _js_ob_get(obj, key, obj)
        if key is _JS_SYM_ITERATOR and any("__iter__" in k.__dict__ for k in type(obj).__mro__):
            raise _js_method_value("[Symbol.iterator]")
        return _JS_UNDEFINED
    if isinstance(obj, (_JS_GENERATOR_TYPE, _JsLiveIter)):
        # a sync iterator (a generator, a Map or Set iterator):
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
        # %AsyncIteratorPrototype%[@@asyncIterator], `return this`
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


# ---------------------------------------------------------------- core helpers few programs use (J105-RFX)


def _js_ob_define_data(obj, key, value):
    """J105-RF1 (object model 2.3): `Object.defineProperty(obj, key, { value, writable: true,
    enumerable: true, configurable: true })`, the compile-time default descriptor: on a plain
    object an own data property (`__proto__` too) unless it is frozen (V8's texts); anything else
    through the full algorithm. Answers `obj`."""
    if type(obj) is dict or (type(obj) is _JsObj and obj._js_side is None):
        if type(key) is str:
            if _JS_FROZEN and id(obj) in _JS_FROZEN:
                if key in obj:
                    raise _JsTypeError(f"Cannot redefine property: {key}")
                raise _JsTypeError(f"Cannot define property {key}, object is not extensible")
            dict.__setitem__(obj, key, value)
            return obj
        if type(key) is not _JsSymbol:
            return _js_ob_define_data(obj, _js_ob_key(key), value)
    return _js_ob_define_property(
        obj, key, {"value": value, "writable": True, "enumerable": True, "configurable": True}
    )


def _js_ob_json_own(value):
    """J105-RF1 (object model 3.3, o18, o75): `JSON.stringify` of an object with a side record or
    a class instance: the own enumerable string keys, each read with [[Get]] (a getter runs);
    symbol keys are skipped."""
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


def _js_ob_spread(value, rest=None):
    """J105-RF1 (object model 3.3, o24, o68) / RF2 (7.1): `{...value}` of an object with a side
    record (getters run, values copied), a proxy (CopyDataProperties, each enumerable own key
    read in turn) or a function (J105-EV3); an enumerable symbol key would be copied too, which a
    plain `dict` cannot hold (rule R). `rest`: a pattern's `...rest`, the keys it named; a new object,
    promoted for a symbol key."""
    taken = rest or ()
    if isinstance(value, _JsProxyBase):
        pairs = value._px_enumerable_entries(taken)
    elif callable(value):
        pairs = [pair for pair in _js_ob_pairs(value) if pair[0] not in taken]
    else:
        pairs = _js_ob_enumerable_entries(value, taken)
    if any(type(key) is _JsSymbol for key, _ in pairs):
        if rest is None:
            raise _js_ob_rule_r()
        return _js_ob_build(*pairs)
    return dict(pairs)


def _js_ob_object_tag(value):
    """`Object.prototype.toString`'s tag: a
    promoted object's own string @@toStringTag (4.3), a weak collection's name (7.3), a wrapper's
    primitive's (5.6), a proxy's IsArray / callable then its @@toStringTag (7.1)."""
    if type(value) is _JsObj:
        plain = value._js_side is None and value._js_proto is _JS_OBJECT_PROTOTYPE
        own = None if plain else _js_ob_get(value, _JS_SYM_TO_STRING_TAG, value)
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
    """EnumerableOwnProperties' keys: a
    proxy's [[OwnPropertyKeys]], then each string key's [[GetOwnProperty]] in turn (7.1); none for
    a builtin prototype (its members are not enumerable, 5.5) or a weak collection (7.3); a
    wrapper's (5.6, a string's indices)."""
    if isinstance(value, _JsProxyBase):
        return value._px_enumerable_keys()
    if isinstance(value, (_JsPrototype, _JsWeakMap, _JsWeakSet, _JsWeakRef)):
        return []
    return value._js_keys()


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
                # J105-PMX (PMR B4): a frozen plain object's properties are read-only.
                open_ = not (_JS_FROZEN and id(proto) in _JS_FROZEN)
                return proto, _JsObProp(False, proto[key], None, None, open_, True, open_)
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
        if type(obj._js_side) is _JsObClassSide:
            _js_ob_locked(obj)
        if obj._js_side is not None and not obj._js_side.extensible:
            raise _JsTypeError(f"{_js_ob_ctor_text(obj)} is not extensible")
        walk = proto
        while walk is not None and walk is not _JS_OBJECT_PROTOTYPE:
            if walk is obj:
                raise _JsTypeError("Cyclic __proto__ value")
            walk = _js_ob_proto_of(walk)
        if not (proto is None or proto is _JS_OBJECT_PROTOTYPE or _js_ob_is_object(proto)):
            raise _js_ob_proto_error(proto)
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
        raise _js_ob_proto_error(proto)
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
        raise _js_ob_proto_error(proto)
    if props is not _JS_UNDEFINED and (props or type(props) is not dict):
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


def _js_ob_of_runtime(klass):
    """J105-EV3: whether `klass` (an Error, a Map) is one of the runtime's own: every class of a program
    declares `_js_own_methods` itself. Its module does not tell: an inlined file holds both."""
    return klass is _JsError or "_js_own_methods" not in klass.__dict__


def _js_ob_class_proto(klass):
    """`K.prototype` of a compiled class `K` (5.3, o71, o11): one object per class: its `constructor`, then
    the methods and accessors `K` declares, non-enumerable; its prototype the base class's, or `Object.prototype`."""
    proto = _JS_OB_CLASS_PROTOS.get(klass)
    if proto is not None:
        return proto
    proto = _JsObj()
    _JS_OB_CLASS_PROTOS[klass] = proto
    _JS_OB_CLASS_OF[id(proto)] = klass
    side = proto._js_side = _JsObClassSide([])
    side.order.append("constructor")
    side.props["constructor"] = _JsObProp(False, klass, None, None, True, False, True)
    if _js_b_issubclass(klass, _JsError) and _js_ob_of_runtime(klass):
        for name in ("name", "message"):
            side.order.append(name)
            side.props[name] = _JsObProp(False, getattr(klass, name), None, None, True, False, True)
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
    if base is not None:
        proto._js_proto = _js_ob_class_proto(base)
    else:
        # J105-PMX: `class N extends null`'s prototype object has no prototype.
        proto._js_proto = None if klass.__dict__.get("_js_null_heritage") else _JS_OBJECT_PROTOTYPE
    return proto


def _js_ob_method_value(klass, name, fn):
    """The method value of `klass.name` (FM3's `_JsMethodValue`, shared with `k.m` reads)."""
    value = _JS_METHOD_VALUES.get((klass, name))
    if value is None:
        value = _JS_METHOD_VALUES[(klass, name)] = _JsMethodValue(klass, name, fn, None, None)
    return value


# ---------------------------------------------------------------- function properties (6.2, 6.7)


def _js_ob_fn_holder(fn, create, key=None):
    """The `_JsObj` holding `fn`'s own properties (made at the first one when `create`). J105-EV3: `key`, a symbol
    about to be stored, is no well-known one but the two whose reader looks at a function's own."""
    if type(key) is _JsSymbol and key not in _JS_OB_FN_SYMBOLS and str(key.description)[:7] == "Symbol.":
        raise TypeError(f"crabpot: {key} as a property of a function is outside the subset")
    plain = type(fn) is _js_types.FunctionType or type(fn) is _JsBound  # J105-G1C row 4
    holder = _JS_FN_PROPS.get(fn) if plain else None
    if holder is None and create:
        if not plain:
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
    if isinstance(fn, type):
        # J105-PM1 (object model 5.3, o71): a compiled class's prototype object.
        return _js_ob_class_proto(fn)
    if key == "prototype" and _js_ob_is_ctor(fn):
        return _js_ob_fn_prototype(fn)
    holder = _JS_FN_PROPS.get(fn)
    if holder is None:
        return _JS_OB_MISSING
    if type(key) is not str and type(key) is not _JsSymbol:
        key = _js_ob_key(key)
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
        key = _js_ob_key(key)
    if key == "name" or key == "length":
        holder = _JS_FN_PROPS.get(fn)
        prop = None if holder is None else _js_ob_own(holder, key)
        if prop is not None and (prop.accessor or prop.writable):
            # J105-PM2: one defined writable (or as an accessor) is written as any property.
            return _js_ob_put(holder, key, value, fn)
        raise _JsTypeError(f"Cannot assign to read only property '{key}' of function '{_js_str(fn)}'")
    if key == "prototype":
        if not _js_ob_is_ctor(fn):
            raise TypeError("crabpot: assigning 'prototype' of a function not known as a constructor is outside the subset")
        _js_ob_fn_prototype(fn)
    if key in _JS_OB_FN_PROTO_NAMES and _js_ob_fn_get(fn, key) is _JS_OB_MISSING:
        raise TypeError(f"crabpot: assigning {key!r} on a function (shadowing Function.prototype) is outside the subset")
    holder = _js_ob_fn_holder(fn, True, key)
    _js_ob_put(holder, key, value, fn)


def _js_ob_fn_delete(fn, key):
    holder = _js_ob_fn_holder(fn, True)
    if key == "prototype" and _js_ob_is_ctor(fn):
        _js_ob_fn_prototype(fn)
    return _js_ob_delete(holder, key)


_JS_OB_FN_SYMBOLS: _Final = (_JS_SYM_TO_STRING_TAG, _JS_SYM_HAS_INSTANCE)
# `Function.prototype`'s own names (and `Object.prototype`'s), which `in` finds on every function.
_JS_OB_FN_PROTO_NAMES: _Final = frozenset(
    {"apply", "bind", "call", "toString", "constructor", "caller", "arguments", "length", "name", _JS_SYM_HAS_INSTANCE}
)


def _js_ob_fn_in(key, fn):
    """`key in fn` (6.7): its own properties (`length`, `name`, a constructor's `prototype`, its
    expandos), then `Function.prototype`'s and `Object.prototype`'s names."""
    if type(key) is _JsSymbol:
        holder = _JS_FN_PROPS.get(fn)
        return holder is not None and _js_ob_own(holder, key) is not None or key is _JS_SYM_HAS_INSTANCE
    if key == "prototype":
        return _js_ob_is_ctor(fn) or _js_ob_fn_get(fn, key) is not _JS_OB_MISSING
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
    if type(ctor) is _js_types.FunctionType and ctor.__code__ in _JS_OB_CTOR_FNS:
        # J105-PM2: the common case, a registered constructor: its own `prototype` read from its
        # table directly (the general path below reads it through `_js_get`).
        holder = _JS_FN_PROPS.get(ctor)
        side = None if holder is None else holder._js_side
        prop = None if side is None else side.props.get("prototype")
        proto = _js_ob_fn_prototype(ctor) if prop is None else prop.value
        obj = _JsObj()
        if proto is not _JS_OBJECT_PROTOTYPE and _js_ob_is_object(proto):
            obj._js_proto = proto
        code = ctor.__code__
        if code in _JS_OB_NT_FNS:
            result = _js_ob_construct_call(ctor, obj, args)
        elif code in _JS_THIS_FNS:
            result = ctor(*args, _js_this=obj)
        else:
            result = ctor(*args)
        if result is None or result is _JS_UNDEFINED or not _js_ob_is_object(result):
            return obj
        return result
    if isinstance(ctor, type):
        if _js_ob_issubclass(ctor) or _js_b_issubclass(ctor, _JS_ERROR_CLASS):
            return ctor(*args)
        if ctor.__name__ in _JS_VIEW_KINDS:
            return _js_helper("_js_bin_typed_new")(ctor, args)
        raise TypeError(f"crabpot: new of {ctor.__name__} as a value is outside the subset")
    if type(ctor) is _JsBound:
        return _js_ob_construct(ctor._js_target, text, *ctor._js_partials, *args)
    if type(ctor) is _JsBuiltin:
        return ctor._js_construct(args)  # J105-G1C row 3: `new C` of a builtin value (`new Set`)
    if _js_ob_is_ctor(ctor):
        proto = _js_get(ctor, "prototype")
        obj = _JsObj()
        if _js_ob_is_object(proto) and proto is not _JS_OBJECT_PROTOTYPE:
            obj._js_proto = proto
        result = _js_ob_construct_call(ctor, obj, args)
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


def _js_ob_chain_instance(value, klass):
    """J105-PMX (PMR B3, 6.3): whether the chain of the `_JsObj` `value` reaches the compiled class
    `klass`'s prototype object (`Object.setPrototypeOf(o, K.prototype)`, `{ __proto__: ... }`,
    `Object.create(K.prototype)`, `F.prototype = Object.create(K.prototype)`)."""
    target = _js_ob_class_proto(klass)
    walk = value._js_proto
    while walk is not None and walk is not _JS_OBJECT_PROTOTYPE:
        if walk is target:
            return True
        walk = _js_ob_proto_of(walk)
    return False


def _js_ob_on_chain(value, proto):
    """Whether `proto` is on the prototype chain of `value` (OrdinaryHasInstance's last steps)."""
    if not _js_ob_is_object(proto):
        raise _JsTypeError(f"Function has non-object prototype '{_js_str(proto)}' in instanceof check")
    walk = _js_ob_proto_of(value)
    while walk is not None and walk is not proto and walk is not _JS_OBJECT_PROTOTYPE:
        walk = _js_ob_proto_of(walk)
    return walk is proto


def _js_ob_instance_of(value, ctor):
    """`value instanceof ctor` (6.3, InstanceofOperator): a compiled class is `isinstance`; a function
    walks `value`'s chain for its `prototype` (a bound one uses its target's)."""
    if isinstance(ctor, type):
        if _js_ob_issubclass(ctor):
            return _js_instanceof(value, ctor)
        raise TypeError(f"crabpot: instanceof {ctor.__name__} as a value is outside the subset")
    if type(ctor) is _js_types.FunctionType and ctor.__code__ in _JS_OB_CTOR_FNS:
        # J105-PM2: the common case, a registered constructor with no own `@@hasInstance`: its
        # own `prototype` read from its table directly, then the chain walk.
        holder = _JS_FN_PROPS.get(ctor)
        side = None if holder is None else holder._js_side
        if side is None or _JS_SYM_HAS_INSTANCE not in side.props:
            if not _js_ob_is_object(value):
                return False
            prop = None if side is None else side.props.get("prototype")
            proto = _js_ob_fn_prototype(ctor) if prop is None else prop.value
            if type(value) is _JsObj and value._js_proto is proto is not None:
                return True
            return _js_ob_on_chain(value, proto)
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
    if type(ctor) is _JsBuiltin and ctor._js_label in _JS_BUILTIN_PROTO_LABELS:
        # J105-G1C: a builtin constructor read through a value (lodash's `Ctor instanceof Ctor`): its
        # `prototype` on `value`'s chain.
        return _js_ob_on_chain(value, _js_get(ctor, "prototype"))
    if not (_js_ob_is_ctor(ctor) or (type(ctor) is _js_types.FunctionType and ctor in _JS_FN_PROPS)):
        if _js_ob_ctor_state(ctor) is False:
            if "*" in _js_function_entry(ctor)[1].split("(")[0]:
                return _js_helper("_js_gen_instance")(value, ctor)
            # J105-PM2: no `prototype` (an arrow, a method): OrdinaryHasInstance's TypeError.
            raise _JsTypeError("Function has non-object prototype 'undefined' in instanceof check")
        raise TypeError("crabpot: instanceof a function not known as a constructor is outside the subset")
    return _js_ob_on_chain(value, _js_get(ctor, "prototype"))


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
    if isinstance(base, type) and (_js_ob_issubclass(base) or _js_b_issubclass(base, _JS_ERROR_CLASS)):
        members = {"_js_name": name, "_js_own_methods": frozenset(), "__module__": base.__module__}
        return type(base.__name__, (base,), members)
    if base is None or _js_ob_callable(base):
        raise TypeError("crabpot: a class that extends null or a function is outside the subset")
    raise _JsTypeError(f"Class extends value {_js_ob_text(base)} is not a constructor or null")


# ---------------------------------------------------------------- constructors (6.1, 6.5)

# J105-PMX (PMR B1): code objects of compiled functions that read `new.target`: they take it as
# the keyword-only `_js_new_target`, which only `new` passes (every other call: `undefined`).
_JS_OB_NT_FNS: set = set()


def _js_ob_new_target_fn(function):
    """Records that the compiled `function` reads `new.target` (`_js_new_target`)."""
    _JS_OB_NT_FNS.add(function.__code__)


def _js_ob_construct_call(ctor, obj, args):
    """The body of the function constructor `ctor` run by `new` with `obj` as `this` and `ctor`
    as `new.target`, each passed only when the body reads it."""
    code = getattr(ctor, "__code__", None)
    if code in _JS_OB_NT_FNS:
        if _js_takes_this(ctor):
            return ctor(*args, _js_this=obj, _js_new_target=ctor)
        return ctor(*args, _js_new_target=ctor)
    if _js_takes_this(ctor):
        return ctor(*args, _js_this=obj)
    return ctor(*args)


# J105-PM2: code objects of compiled functions whose source says they are no constructor.
# J105-PM (object model 6.1): the compiled functions `new` may construct, by code object (the
# compiler registers a declaration it saw used as a constructor or reading its own `this`).
_JS_OB_CTOR_FNS: set = set()
_JS_OB_NOT_CTOR_FNS: set = set()


def _js_ob_ctor_fn(function):
    """Records that the compiled `function` is a constructor (`new F`, `F.prototype`)."""
    code = getattr(function, "__code__", None)
    _JS_OB_CTOR_FNS.add(function if code is None else code)


def _js_ob_is_ctor(function):
    """Whether `new` may construct `function`: one the compiler registered, or one its sidecar
    source says is a `function` (`_js_ob_ctor_state`)."""
    return _js_ob_ctor_state(function) is True


def _js_ob_ctor_state(function):
    """J105-PM2 (object model 6.1): `True` for a constructor, `False` for a compiled function its
    source says is none (an arrow, a method, an async or generator function), `None` when crabpot
    cannot tell. A function the compiler did not register (`_js_ob_ctor_fn`: one imported from
    another module, say) is read from its sidecar source text."""
    code = getattr(function, "__code__", None)
    if code is None:
        try:
            return True if function in _JS_OB_CTOR_FNS else None
        except TypeError:
            return None
    if code in _JS_OB_CTOR_FNS:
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
        _JS_OB_CTOR_FNS.add(code)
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


# ---------------------------------------------------------------- core helpers few programs use (J105-PMX)


def _js_ob_get_prototype_of(value):
    """`Object.getPrototypeOf(value)`: `Object.prototype` for a plain object, the class for a class
    instance, a distinct stand-in for every other kind of value."""
    if type(value) is dict:
        return _JS_OBJECT_PROTOTYPE
    if value is None or value is _JS_UNDEFINED:
        raise _JsTypeError("Cannot convert undefined or null to object")
    if isinstance(value, dict):
        # J105-RF2 (5.4): a null-prototype object answers `null`.
        if isinstance(value, _JsNullProto):
            return None
        if type(value) is _JsObj:
            return value._js_proto
        return _JS_OBJECT_PROTOTYPE
    if isinstance(value, _JsPrototype):
        return None if value is _JS_OBJECT_PROTOTYPE else _JS_OBJECT_PROTOTYPE
    if isinstance(value, _JS_OBJECT_CLASS):
        return _js_ob_class_proto(type(value))  # J105-PM (5.3, o71)
    if isinstance(value, _JsProxyBase):
        # J105-RF2 (7.1): a proxy's [[GetPrototypeOf]].
        return value._px_proto()
    # J105-SY2: a class that extends a compiled class: that class.
    if isinstance(value, type) and _js_b_issubclass(value, _JS_OBJECT_CLASS):
        base = value.__mro__[1]
        if "_js_own" in base.__dict__ and base is not _JS_OBJECT_CLASS:
            return base.__dict__.get("_js_fn_base", base)  # J105-G1CXb: the function extended
        if base is _JS_OBJECT_CLASS:
            # J105-PMX (SY2R B3): a root class is a function: its prototype is `Function.prototype`.
            return _JS_FUNCTION_PROTOTYPE
    if type(value) is _JsSymbol:
        return _js_module_getattr("_js_cls_symbol_proto")()  # J105-G1C row 2: `Symbol.prototype`
    if not isinstance(value, type) and _js_typeof(value) == "function":
        if getattr(value, "_js_label", "") == "File":
            raise TypeError("crabpot: the prototype of File is outside the subset")
        kind = _js_helper("_js_code_ctor")(value)._js_label
        return _JS_FUNCTION_PROTOTYPE if kind == "Function" else _js_builtin_prototype(kind)
    # J105-FM4: a builtin's values share its prototype stand-in with `<Builtin>.prototype`.
    kind = _js_builtin_kind(value) or (
        "Boolean"
        if isinstance(value, bool)
        else "Number"
        if isinstance(value, (int, float))
        else "String"
        if isinstance(value, str)
        else type(value).__name__.removeprefix("_Js")
    )
    return _JS_PROTOTYPES.get(kind) or _js_builtin_prototype(kind)


def _js_ob_constructor_of(value):
    """`value.constructor` as a value: an own data property of a plain object, else the compiled
    class of an instance of one. Any other (a built-in's constructor is a function crabpot never
    hands out) is outside the subset; `.constructor.name` is `_js_constructor_name`."""
    if value is None or value is _JS_UNDEFINED:
        raise _js_outside("constructor", value)
    if type(value) is dict and "constructor" in value:
        return value["constructor"]
    if type(value) is _JsObj and (value._js_proto is not _JS_OBJECT_PROTOTYPE or _js_object_has_own(value, "constructor")):
        return _js_get(value, "constructor")
    if isinstance(value, _JsNullProto) or (type(value) is _JsObj and value._js_proto is None):
        # J105-RF2 (5.4): a null-prototype object inherits no `constructor`.
        return value.get("constructor", _JS_UNDEFINED)
    if isinstance(value, _JS_OBJECT_CLASS) or (
        isinstance(value, BaseException) and "_js_name" in type(value).__dict__
    ):
        return type(value)
    if isinstance(value, _JsViewBase) and _js_b_hasattr(type(value), "_js_ctor_name"):
        # J105-AS2: a Timeout's / Immediate's class (its `name` read through `_js_constructor_name`).
        return type(value)
    if isinstance(value, (_JsBigInt, _JsBigIntPrototype)):
        # J105-BI1: a BigInt's and `BigInt.prototype`'s constructor is the `BigInt` value.
        return _JS_BIGINT_FN
    # J105-FM4 (FM1 spec 7.2): a builtin's instance (or primitive) answers the builtin's value, the
    # object `String`, `Array`, `Map`, ... read as a value is.
    if isinstance(value, _JsViewBase) and type(value).__name__ in ("_JsBinUint8Array", "_JsBinBuffer"):
        # `Uint8Array` / `Buffer` read as a value is the class itself.
        return type(value)
    # J105-RFX: `Object.prototype`'s, a promoted object's chain's, a wrapper's primitive's.
    if value is _JS_OBJECT_PROTOTYPE or type(value) is _JsObj:
        return _JS_V_OBJECT
    if getattr(type(value), "_js_unwrap", None) is not None:
        return _js_ob_constructor_of(value._js_unwrap())
    kind = _js_builtin_kind(value)
    if kind is not None and kind in _JS_BUILTIN_TABLE:
        return _JS_BUILTIN_VALUES[kind]
    if _js_typeof(value) == "function":
        return _js_helper("_js_code_ctor")(value)
    if isinstance(value, _JsPrototype):
        return _js_get(value, "constructor")
    raise TypeError(f"crabpot: the constructor of a {type(value).__name__} is outside the subset")


def _js_ob_json_halves(text):
    """J105-G1RT2: a JSON text in which one half of a surrogate pair is a character and the other an escape, as the
    decoder joins them: an escaped trail after a lead character is the character, a trail character after an
    escaped lead the escape (an escape there reads as the character does, whatever stands before it)."""

    def spell(match):
        half = match[0]
        return f"\\u{ord(half):x}" if len(half) == 1 else chr(int(half[2:], 16))

    lead, trail = r"\\u[dD][89abAB][0-9a-fA-F]{2}", r"\\u[dD][c-fC-F][0-9a-fA-F]{2}"
    return _js_from_units(_js_re.sub(f"(?<=[\ud800-\udbff]){trail}|(?<={lead})[\udc00-\udfff]", spell, text))


def _js_ob_chain_method(receiver, name, args):
    """J105-PM1 (object model 5.1, 6.1): `receiver.name(...args)` the compiler lowered as a builtin
    method row (`this.set(k, v)` in a constructor's prototype method), on an object the row does
    not take (a plain object, one made by `new F` or `Object.create(p)`, a class instance): the
    function found on it or along its prototype chain, called with `this` = `receiver`, as JS's
    lookup would; anything else stops loudly as the row did. J105-G1A (row 2): a function's own
    property too (`picomatch.test(s)`, an expando the row's name shares)."""
    if type(receiver) is _js_types.FunctionType and receiver in _JS_FN_PROPS:
        fn = _js_ob_fn_get(receiver, name)
        if fn is not _JS_OB_MISSING and callable(fn) and not isinstance(fn, type):
            return _js_call_this(fn, receiver, args)
        raise _js_outside(name, receiver)
    if isinstance(receiver, dict) or isinstance(receiver, _JS_OBJECT_CLASS):
        if type(receiver) is dict and name not in receiver:
            raise _js_outside(name, receiver)
        fn = _js_get(receiver, name)
        if callable(fn) and not isinstance(fn, type):
            return _js_call_this(fn, receiver, args)
    if isinstance(receiver, _JsProxyBase):
        return _js_helper("_js_px_array_method")(receiver, name, args)
    raise _js_outside(name, receiver)


# J105-G1A (row 3): an ES import of a CommonJS module. Node's ES wrapper of a CommonJS module, when it
# evaluates (the first ES import of the module, in evaluation order), reads each name its CommonJS
# export lexer found off `module.exports` ONCE: an own property's value through [[Get]] (a getter
# runs; one that throws leaves the name `undefined`), any other name `undefined`. Every ES importer
# reads that same snapshot; a later write to `module.exports.x` is not seen by a named import.
_JS_OB_CJS_NS: dict = {}


def _js_ob_cjs_has_own(exports, name):
    """HasOwnProperty(`exports`, `name`): a function's own properties too (its `name`, `length`, a
    constructor's `prototype` and its expandos), which `Object.hasOwn` does not model."""
    if type(exports) is _js_types.FunctionType:
        return name in ("name", "length") or _js_ob_fn_get(exports, name) is not _JS_OB_MISSING
    return _js_object_has_own(exports, name)


def _js_ob_cjs_ns(exports, module, package, names):
    """The snapshot of the CommonJS module `module` (relative to `package`) whose `module.exports` is
    `exports`, made the first time one is asked for: `name -> value` for each of `names`."""
    key = _js_importlib.import_module("importlib.util").resolve_name(module, package) if module[:1] == "." else module
    ns = _JS_OB_CJS_NS.get(key)
    if ns is None:
        ns = {}
        for name in names:
            value = _JS_UNDEFINED
            if _js_ob_cjs_has_own(exports, name):
                try:
                    value = _js_get(exports, name)
                except Exception:  # noqa: BLE001 - Node's wrapper: `try { value = exports[name] } catch {}`
                    value = _JS_UNDEFINED
            ns[name] = value
        _JS_OB_CJS_NS[key] = ns
    return ns


# ---------------------------------------------------------------- J105-G1B (row 3): a hole in an array literal
# `[a, , b]` / `[, -0]`: the elision's slot is a hole, as the slot `new Array(n)` makes (`_JsHoleyArray`, ADLC B3
# #27): it reads as `undefined`, `in` / `Object.keys` / `Object.hasOwn` leave it out, JSON writes `null`, and
# what tells a hole from `undefined` (forEach, map, ...) stops outside the subset while a hole is left.

def _js_ob_array_holes(pattern, *values):
    """The array literal whose slots `pattern` spells (`"1"` a hole, `"0"` the next of `values`)."""
    out = _JS_HOLEY_CLASS()
    marks = _js_b_bytearray(len(pattern))
    holes = 0
    for k, c in enumerate(pattern):
        if c == "1":
            out.append(_JS_UNDEFINED)
            marks[k] = 1
            holes += 1
        else:
            out.append(values[k - holes])
    out._js_holes = holes
    out._js_hole_at = marks
    return out


# ---------------------------------------------------------------- J105-G1B (row 1): builtins read as values
# `var objectCreate = Object.create`, `if (Object.getOwnPropertySymbols)`: each static's one value object
# (`_JsBuiltin`, as FM4's `_JS_V_*`), called with JS's arguments; `name` / `length` are Node v26.13.0's
# (`Object.create`: "create", 2; `Object.getOwnPropertySymbols`: "getOwnPropertySymbols", 1).
_JS_OB_V_CREATE: _Final = _JsBuiltin("create", 2, "_js_ob_create", 2, 2)
_JS_OB_V_GETOWNPROPERTYSYMBOLS: _Final = _JsBuiltin(
    "getOwnPropertySymbols", 1, "_js_ob_get_own_property_symbols", 1, 1
)

_JS_OB_ARRAY_METHOD_VALUES: dict = {}


def _js_ob_array_method(key):
    """The value of `Array.prototype[key]` (one of `_rare._JS_XP_ARRAY_METHODS`)."""
    value = _JS_OB_ARRAY_METHOD_VALUES.get(key)
    if value is None:
        value = _JS_OB_ARRAY_METHOD_VALUES[key] = _js_helper("_JsXpArrayMethod")(key)
        _JS_THIS_FNS.add(value)
    return value


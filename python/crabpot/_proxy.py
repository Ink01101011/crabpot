# crabpot runtime submodule `_proxy` (J105-RF2, C12b; docs/compiler/object-model.md 7.1): `Proxy`, as Node v26.13.0

# answers it. `new Proxy(target, handler)` is a `_JsPxObject` (a `_JsPxFunction` when the target is callable, so that
# `typeof` is 'function'). Each internal method is ECMA-262 10.5's algorithm taken literally (the order traps run in
# is observable): the trap when the handler has one, its invariants checked against the target with V8's texts, else
# the target's own internal method (`_object.py`'s, which every receiver kind answers; its names come through the
# core, which loads `_object` for them). The core and `_object.py`
# reach a proxy only through their slow branches, each testing the core's marker class `_JsProxyBase` and calling the
# proxy's own `_px_*` method, so no other value pays for it. Every top-level name here is also a name of the core
# (`__all__`).
from .runtime import (  # noqa: F401
    _js_b_hasattr,
    _js_b_map,
    _js_b_next,
    _js_b_slice,
    _js_symbol_text,
    _JS_OB_ABSENT,
    _JS_OB_BUILTIN_METHODS,
    _JS_PROXY_KINDS,
    _JS_SYM_ITERATOR,
    _JS_SYM_TO_PRIMITIVE,
    _JS_UNDEFINED,
    _JsMap,
    _JsNullProto,
    _JsObDesc,
    _JsObProp,
    _JsObj,
    _JsProxyBase,
    _JsSet,
    _JsSymbol,
    _JsTypeError,
    _js_builtin_prototype,
    _js_call_loose,
    _js_call_this,
    _js_get,
    _js_get_prototype_of,
    _js_in,
    _js_is_primitive,
    _js_json,
    _js_json_quote,
    _js_ob_class_proto,
    _js_ob_define,
    _js_ob_is_extensible,
    _js_ob_issubclass,
    _js_ob_is_object,
    _js_ob_key,
    _js_ob_key_text,
    _js_ob_own,
    _js_ob_own_keys,
    _js_ob_prevent_extensions,
    _js_ob_reflect_construct,
    _js_ob_reflect_delete_property,
    _js_ob_reflect_get,
    _js_ob_same_value,
    _js_ob_to_descriptor,
    _js_ob_validate_and_apply,
    _js_outside,
    _js_str,
    _js_to_length,
    _js_to_primitive,
    _js_truthy,
    _js_with_this,
    _JS_BUILTIN_VALUES,
    _JS_SYM_IS_CONCAT_SPREADABLE,
    _js_helper,
    _js_holes_outside,
    _js_ob_array_method,
)

__all__ = [
    "_js_px_trap",
    "_js_px_call",
    "_js_px_value_text",
    "_js_px_desc_object",
    "_js_px_complete",
    "_js_px_compatible",
    "_js_px_ordinary_set",
    "_js_px_holder",
    "_JsPxObject",
    "_JsPxArray",
    "_js_px_no_slots",
    "_js_px_iterate",
    "_js_px_array_steps",
    "_js_px_base",
    "_js_px_array_method",
    "_JsPxView",
    "_js_px_view",
    "_js_px_apply",
    "_JsPxFunction",
    "_js_px_new",
    "_js_px_revocable",
]


def _js_px_trap(handler, name):
    """GetMethod(handler, name): the trap function, or `None` when the handler has none."""
    trap = _js_get(handler, name)
    if trap is None or trap is _JS_UNDEFINED:
        return None
    if not callable(trap) or isinstance(trap, type):
        raise _JsTypeError(f"'{_js_px_value_text(trap)}' returned for property '{name}' of object '#<Object>' is not a function")
    return trap


def _js_px_call(trap, handler, args):
    """Call(trap, handler, args): the handler is the trap's `this`; a trap declaring fewer or more
    parameters gets JS's arity (`_js_call_loose`)."""
    return _js_call_loose(_js_with_this(trap, handler), args)


def _js_px_value_text(value):
    """A value inside V8's proxy texts (`expected '1' but got '2'`)."""
    if type(value) is _JsSymbol:
        return _js_ob_key_text(value)
    if _js_is_primitive(value):
        return _js_str(value)
    return "[object Array]" if isinstance(value, list) else "[object Object]"


def _js_px_desc_object(desc):
    """FromPropertyDescriptor of a possibly partial descriptor: only its present fields."""
    out = {}
    for field in ("value", "writable", "get", "set", "enumerable", "configurable"):
        value = getattr(desc, field)
        if value is not _JS_OB_ABSENT:
            out[field] = value
    return out


def _js_px_complete(desc):
    """CompletePropertyDescriptor, as the `_JsObProp` an own property is."""
    return _js_ob_validate_and_apply(None, desc, True, "")


def _js_px_compatible(extensible, desc, current, key):
    """IsCompatiblePropertyDescriptor(extensible, desc, current)."""
    try:
        _js_ob_validate_and_apply(current, desc, extensible, key)
    except _JsTypeError:
        return False
    return True


def _js_px_ordinary_set(obj, key, value, receiver, throw=False):
    """OrdinarySet(obj, key, value, receiver) (ECMA-262 10.1.9.2) for a receiver other than `obj`:
    the property found on `obj` decides, but a data property is written on the receiver (through its
    own [[GetOwnProperty]] and [[DefineOwnProperty]], a proxy's traps included: zod's transparent
    proxy, o61). Answers whether it succeeded; with `throw` (strict code's `p.k = v`) a failure is
    V8's TypeError for the step that failed (J105-RFX, RFR B5: V8 names it, not the `set` trap)."""
    if isinstance(obj, _JsProxyBase):
        return obj._px_set(key, value, receiver, throw)
    prop = _js_ob_own(obj, key)
    if prop is None:
        parent = _js_get_prototype_of(obj)
        if isinstance(parent, _JsProxyBase):
            return parent._px_set(key, value, receiver, throw)
        prop = _JsObProp(False, _JS_UNDEFINED, None, None, True, True, True)
    if prop.accessor:
        if prop.set is _JS_UNDEFINED:
            if throw:
                raise _JsTypeError(f"Cannot set property {_js_ob_key_text(key)} of {_js_px_holder(obj)} which has only a getter")
            return False
        _js_call_this(prop.set, receiver, [value])
        return True
    if not prop.writable or not _js_ob_is_object(receiver):
        if throw:
            if not prop.writable:
                raise _JsTypeError(
                    f"Cannot assign to read only property '{_js_ob_key_text(key)}' of object '{_js_px_holder(obj)}'"
                )
            raise TypeError("crabpot: a proxy [[Set]] with a primitive receiver is outside the subset")
        return False
    existing = _js_ob_own(receiver, key)
    desc = _JsObDesc()
    desc.value = value
    if existing is not None:
        if existing.accessor or not existing.writable:
            if throw:
                raise _JsTypeError(f"Cannot redefine property: {_js_ob_key_text(key)}")
            return False
    else:
        desc.writable = desc.enumerable = desc.configurable = True
    return _js_ob_define(receiver, key, desc, throw)


def _js_px_holder(obj):
    """How V8 prints the object holding the property in a failed proxy [[Set]]'s text."""
    if type(obj) in (dict, _JsObj, _JsNullProto):
        return "#<Object>"
    raise TypeError("crabpot: the text of a failed proxy [[Set]] on this target is outside the subset")


class _JsPxObject(_JsProxyBase):
    """A Proxy exotic object (ECMA-262 10.5): its target and handler, the handler `None` once revoked."""

    __slots__ = ("_px_target", "_px_handler")

    def __init__(self, target, handler):
        self._px_target = target
        self._px_handler = handler

    def _px_parts(self, operation):
        handler = self._px_handler
        if handler is None:
            raise _JsTypeError(f"Cannot perform '{operation}' on a proxy that has been revoked")
        return handler, self._px_target

    def _px_proto(self, bare=_js_get_prototype_of):
        """[[GetPrototypeOf]] (10.5.1); with no trap, `bare` of the target."""
        handler, target = self._px_parts("getPrototypeOf")
        trap = _js_px_trap(handler, "getPrototypeOf")
        if trap is None:
            return bare(target)
        proto = _js_px_call(trap, handler, [target])
        if proto is not None and not _js_ob_is_object(proto):
            raise _JsTypeError("'getPrototypeOf' on proxy: trap returned neither object nor null")
        if _js_ob_is_extensible(target):
            return proto
        if proto is not _js_get_prototype_of(target):
            raise _JsTypeError(
                "'getPrototypeOf' on proxy: proxy target is non-extensible but the trap did not return its actual prototype"
            )
        return proto

    def _px_instance(self, test, kind):
        """OrdinaryHasInstance (7.3.21) of a proxy (J105-G1RT2): with no `getPrototypeOf` trap `test` of the target;
        else whether the trap's answer is the prototype of `kind` (a class, or a builtin's name) or inherits from it."""
        found = self._px_proto(test)
        if found is None or type(found) is bool:
            return found is True
        if type(kind) is type and not _js_ob_issubclass(kind):
            kind = kind.__name__.removeprefix("_Js")
        return found is (_js_builtin_prototype(kind) if type(kind) is str else _js_ob_class_proto(kind)) or test(found)

    def _px_is_extensible(self):
        """[[IsExtensible]] (10.5.3)."""
        handler, target = self._px_parts("isExtensible")
        trap = _js_px_trap(handler, "isExtensible")
        if trap is None:
            return _js_ob_is_extensible(target)
        result = _js_truthy(_js_px_call(trap, handler, [target]))
        actual = _js_ob_is_extensible(target)
        if result != actual:
            raise _JsTypeError(
                "'isExtensible' on proxy: trap result does not reflect extensibility of proxy target"
                f" (which is '{'true' if actual else 'false'}')"
            )
        return result

    def _px_prevent(self):
        """[[PreventExtensions]] (10.5.4): whether it succeeded."""
        handler, target = self._px_parts("preventExtensions")
        trap = _js_px_trap(handler, "preventExtensions")
        if trap is None:
            return _js_ob_prevent_extensions(target, False)
        result = _js_truthy(_js_px_call(trap, handler, [target]))
        if result and _js_ob_is_extensible(target):
            raise _JsTypeError("'preventExtensions' on proxy: trap returned truish but the proxy target is extensible")
        return result

    def _px_own(self, key):
        """[[GetOwnProperty]] (10.5.5): a `_JsObProp`, or `None`."""
        key = _js_ob_key(key)
        handler, target = self._px_parts("getOwnPropertyDescriptor")
        trap = _js_px_trap(handler, "getOwnPropertyDescriptor")
        if trap is None:
            return _js_ob_own(target, key)
        result = _js_px_call(trap, handler, [target, key])
        text = _js_ob_key_text(key)
        if result is not _JS_UNDEFINED and not _js_ob_is_object(result):
            raise _JsTypeError(
                f"'getOwnPropertyDescriptor' on proxy: trap returned neither object nor undefined for property '{text}'"
            )
        current = _js_ob_own(target, key)
        if result is _JS_UNDEFINED:
            if current is None:
                return None
            if not current.configurable:
                raise _JsTypeError(
                    f"'getOwnPropertyDescriptor' on proxy: trap returned undefined for property '{text}'"
                    " which is non-configurable in the proxy target"
                )
            if not _js_ob_is_extensible(target):
                raise _JsTypeError(
                    f"'getOwnPropertyDescriptor' on proxy: trap returned undefined for property '{text}'"
                    " which exists in the non-extensible proxy target"
                )
            return None
        extensible = _js_ob_is_extensible(target)
        desc = _js_ob_to_descriptor(result)
        prop = _js_px_complete(desc)
        if not _js_px_compatible(extensible, desc, current, key):
            raise _JsTypeError(
                f"'getOwnPropertyDescriptor' on proxy: trap returned descriptor for property '{text}'"
                " that is incompatible with the existing property in the proxy target"
            )
        if not prop.configurable:
            if current is None or current.configurable:
                raise _JsTypeError(
                    f"'getOwnPropertyDescriptor' on proxy: trap reported non-configurability for property '{text}'"
                    " which is either non-existent or configurable in the proxy target"
                )
            if desc.writable is False and not current.accessor and current.writable:
                raise _JsTypeError(
                    f"'getOwnPropertyDescriptor' on proxy: trap reported non-configurable and writable for"
                    f" property '{text}' which is non-configurable, non-writable in the proxy target"
                )
        return prop

    def _px_define(self, key, desc, throw=False):
        """[[DefineOwnProperty]] (10.5.6): whether it succeeded. With no trap the target's own, and
        with `throw` its own TypeError (J105-RFX, RFR B5: `Cannot define property b, object is not
        extensible`, not the trap's text)."""
        key = _js_ob_key(key)
        handler, target = self._px_parts("defineProperty")
        trap = _js_px_trap(handler, "defineProperty")
        if trap is None:
            return _js_ob_define(target, key, desc, throw)
        if not _js_truthy(_js_px_call(trap, handler, [target, key, _js_px_desc_object(desc)])):
            return False
        current = _js_ob_own(target, key)
        extensible = _js_ob_is_extensible(target)
        config_false = desc.configurable is False
        text = _js_ob_key_text(key)
        if current is None:
            if not extensible:
                raise _JsTypeError(
                    f"'defineProperty' on proxy: trap returned truish for adding property '{text}' "
                    " to the non-extensible proxy target"
                )
        elif not _js_px_compatible(extensible, desc, current, key):
            raise _JsTypeError(
                f"'defineProperty' on proxy: trap returned truish for adding property '{text}' "
                " that is incompatible with the existing property in the proxy target"
            )
        if config_false and (current is None or current.configurable):
            raise _JsTypeError(
                f"'defineProperty' on proxy: trap returned truish for defining non-configurable property '{text}'"
                " which is either non-existent or configurable in the proxy target"
            )
        if current is None:
            return True
        if not current.accessor and not current.configurable and current.writable and desc.writable is False:
            raise _JsTypeError(
                f"'defineProperty' on proxy: trap returned truish for defining non-configurable property '{text}'"
                " which cannot be non-writable, unless there exists a corresponding non-configurable,"
                " non-writable own property of the target object."
            )
        return True

    def _px_has(self, key):
        """[[HasProperty]] (10.5.7)."""
        key = _js_ob_key(key)
        handler, target = self._px_parts("has")
        trap = _js_px_trap(handler, "has")
        if trap is None:
            return _js_in(key, target)
        result = _js_truthy(_js_px_call(trap, handler, [target, key]))
        if not result:
            current = _js_ob_own(target, key)
            if current is not None:
                text = _js_ob_key_text(key)
                if not current.configurable:
                    raise _JsTypeError(
                        f"'has' on proxy: trap returned falsish for property '{text}'"
                        " which exists in the proxy target as non-configurable"
                    )
                if not _js_ob_is_extensible(target):
                    raise _JsTypeError(
                        f"'has' on proxy: trap returned falsish for property '{text}' but the proxy target is not extensible"
                    )
        return result

    def _px_get(self, key, receiver):
        """[[Get]] (10.5.8)."""
        key = _js_ob_key(key)
        handler, target = self._px_parts("get")
        trap = _js_px_trap(handler, "get")
        if trap is None:
            return _js_ob_reflect_get(target, key, receiver)
        value = _js_px_call(trap, handler, [target, key, receiver])
        current = _js_ob_own(target, key)
        if current is not None and not current.configurable:
            text = _js_ob_key_text(key)
            if not current.accessor and not current.writable and not _js_ob_same_value(value, current.value):
                raise _JsTypeError(
                    f"'get' on proxy: property '{text}' is a read-only and non-configurable data property on the proxy"
                    " target but the proxy did not return its actual value"
                    f" (expected '{_js_px_value_text(current.value)}' but got '{_js_px_value_text(value)}')"
                )
            if current.accessor and current.get is _JS_UNDEFINED and value is not _JS_UNDEFINED:
                raise _JsTypeError(
                    f"'get' on proxy: property '{text}' is a non-configurable accessor property on the proxy target and"
                    f" does not have a getter function, but the trap did not return 'undefined' (got '{_js_px_value_text(value)}')"
                )
        return value

    def _px_set(self, key, value, receiver, throw=False):
        """[[Set]] (10.5.9): whether it succeeded; with `throw`, V8's TypeError for a failure."""
        key = _js_ob_key(key)
        handler, target = self._px_parts("set")
        trap = _js_px_trap(handler, "set")
        if trap is None:
            return _js_px_ordinary_set(target, key, value, receiver, throw)
        if not _js_truthy(_js_px_call(trap, handler, [target, key, value, receiver])):
            if throw:
                raise _JsTypeError(f"'set' on proxy: trap returned falsish for property '{_js_ob_key_text(key)}'")
            return False
        current = _js_ob_own(target, key)
        if current is not None and not current.configurable:
            text = _js_ob_key_text(key)
            if not current.accessor and not current.writable and not _js_ob_same_value(value, current.value):
                raise _JsTypeError(
                    f"'set' on proxy: trap returned truish for property '{text}' which exists in the proxy target as a"
                    " non-configurable and non-writable data property with a different value"
                )
            if current.accessor and current.set is _JS_UNDEFINED:
                raise _JsTypeError(
                    f"'set' on proxy: trap returned truish for property '{text}' which exists in the proxy target as a"
                    " non-configurable and non-writable accessor property without a setter"
                )
        return True

    def _px_delete(self, key):
        """[[Delete]] (10.5.10): whether it succeeded."""
        key = _js_ob_key(key)
        handler, target = self._px_parts("deleteProperty")
        trap = _js_px_trap(handler, "deleteProperty")
        if trap is None:
            return _js_ob_reflect_delete_property(target, key)
        if not _js_truthy(_js_px_call(trap, handler, [target, key])):
            return False
        current = _js_ob_own(target, key)
        if current is not None:
            text = _js_ob_key_text(key)
            if not current.configurable:
                raise _JsTypeError(
                    f"'deleteProperty' on proxy: trap returned truish for property '{text}' which is non-configurable"
                    " in the proxy target"
                )
            if not _js_ob_is_extensible(target):
                raise _JsTypeError(
                    f"'deleteProperty' on proxy: trap returned truish for property '{text}' but the proxy target is"
                    " non-extensible"
                )
        return True

    def _px_delete_strict(self, key):
        """`delete p[key]` in strict code (J105-RFX: from the core's `_js_delete`): a falsish
        answer throws."""
        if not self._px_delete(key):
            text = _js_symbol_text(key) if type(key) is _JsSymbol else _js_str(key)
            raise _JsTypeError(f"'deleteProperty' on proxy: trap returned falsish for property '{text}'")
        return True

    def _px_own_keys(self):
        """[[OwnPropertyKeys]] (10.5.11)."""
        handler, target = self._px_parts("ownKeys")
        trap = _js_px_trap(handler, "ownKeys")
        if trap is None:
            return _js_ob_own_keys(target, True, True, False)
        result = _js_px_call(trap, handler, [target])
        if not _js_ob_is_object(result):
            raise _JsTypeError("CreateListFromArrayLike called on non-object")
        n = _js_get(result, "length")
        keys = []
        seen = set()
        for i in range(int(n) if type(n) in (int, float) and n == n and n > 0 else 0):
            key = _js_get(result, i)
            if type(key) is not str and type(key) is not _JsSymbol:
                raise _JsTypeError(f"{_js_px_value_text(key)} is not a valid property name")
            if key in seen:
                raise _JsTypeError("'ownKeys' on proxy: trap returned duplicate entries")
            seen.add(key)
            keys.append(key)
        extensible = _js_ob_is_extensible(target)
        target_keys = _js_ob_own_keys(target, True, True, False)
        fixed, loose = [], []
        for key in target_keys:
            prop = _js_ob_own(target, key)
            (fixed if prop is not None and not prop.configurable else loose).append(key)
        if extensible and not fixed:
            return keys
        unchecked = dict.fromkeys(keys)
        for key in fixed if extensible else fixed + loose:
            if key not in unchecked:
                raise _JsTypeError(f"'ownKeys' on proxy: trap result did not include '{_js_ob_key_text(key)}'")
            del unchecked[key]
        if unchecked and not extensible:
            raise _JsTypeError("'ownKeys' on proxy: trap returned extra keys but proxy target is non-extensible")
        return keys

    def _px_enumerable_keys(self):
        """EnumerableOwnProperties(key): [[OwnPropertyKeys]], then each string key's
        [[GetOwnProperty]] in turn (`Object.keys`, for-in, JSON)."""
        keys = [k for k in self._px_own_keys() if type(k) is str]
        return [k for k in keys if (prop := self._px_own(k)) is not None and prop.enumerable]

    def _px_enumerable_entries(self, taken=()):
        """CopyDataProperties / EnumerableOwnProperties(key+value): each own key's
        [[GetOwnProperty]] and, when enumerable, its [[Get]] at once (spread, `Object.entries`)."""
        out = []
        for key in self._px_own_keys():
            prop = None if key in taken else self._px_own(key)
            if prop is not None and prop.enumerable:
                out.append((key, self._px_get(key, self)))
        return out

    def _px_json(self):
        """SerializeJSONProperty of a proxy: `toJSON` first, then SerializeJSONArray (its length and
        elements) or SerializeJSONObject (its enumerable own keys, then each value)."""
        to_json = self._px_get("toJSON", self)
        if callable(to_json):
            return _js_json(_js_call_this(to_json, self, [""]))
        if self._px_is_array():
            n = _js_get(self, "length")
            parts = [_js_json(self._px_get(str(i), self)) for i in range(int(n) if type(n) in (int, float) and n > 0 else 0)]
            return "[" + ",".join("null" if part is None else part for part in parts) + "]"
        parts = []
        for key in self._px_enumerable_keys():
            part = _js_json(self._px_get(key, self))
            if part is not None:
                parts.append(_js_json_quote(key) + ":" + part)
        return "{" + ",".join(parts) + "}"

    def _px_to_primitive(self, hint):
        """ToPrimitive (7.1.1) of a proxy: `@@toPrimitive`, then OrdinaryToPrimitive, each method
        read with the proxy's [[Get]]. A method the target only inherits (a plain object's
        `Object.prototype.toString`) answers as the target itself would."""
        handler, target = self._px_parts("get")
        if _js_px_trap(handler, "get") is None and not isinstance(target, _JsProxyBase):
            if type(target) is dict or type(target) is _JsObj or isinstance(target, list):
                return _js_to_primitive(target, hint)
        exotic = self._px_get(_JS_SYM_TO_PRIMITIVE, self)
        if exotic is not None and exotic is not _JS_UNDEFINED:
            result = _js_call_this(exotic, self, ["default" if hint is None else hint])
            if _js_is_primitive(result) or type(result) is _JsSymbol:
                return result
            raise _JsTypeError("Cannot convert object to primitive value")
        for name in ("toString", "valueOf") if hint == "string" else ("valueOf", "toString"):
            method = self._px_get(name, self)
            if callable(method):
                result = _js_call_this(method, self, [])
                if _js_is_primitive(result) or type(result) is _JsSymbol:
                    return result
        raise _JsTypeError("Cannot convert object to primitive value")

    _px_ordinary_set = staticmethod(_js_px_ordinary_set)

    def _px_is_array(self):
        """IsArray (7.2.2): a proxy answers its target's."""
        _handler, target = self._px_parts("IsArray")
        if isinstance(target, _JsProxyBase):
            return target._px_is_array()
        return isinstance(target, list)

    def _px_tag(self):
        """`Object.prototype.toString`'s builtin tag of a proxy (its own @@toStringTag is read by
        the caller)."""
        _handler, target = self._px_parts("Object.prototype.toString")
        if isinstance(target, _JsProxyBase):
            return target._px_tag()
        if isinstance(target, list):
            return "Array"
        return "Function" if callable(self) else "Object"


class _JsPxArray(_JsPxObject):
    """A proxy whose target is an array (IsArray answers `true` through it). J105-RFX (RFR B3): it
    is not a `list` to the runtime (no `__class__` stand-in), so no list fast path reads or writes
    it behind its traps: `Array.isArray` is `_js_is_array` in a module that names `Proxy`, iteration
    and the array methods that have one take Node's own trap sequence (`_js_px_iterate`,
    `_js_px_array_method`), and any other list operation stops loudly."""

    __slots__ = ()


def _js_px_no_slots(proxy, name=None):
    """J105-G1RT2: V8's TypeError for the Map or Set method `name` (`None`: the iterator) called on a proxy of one: a
    proxy has no entries of its own. Nothing when a `get` trap sees the method read, or the target is another value."""
    target = proxy
    while isinstance(target, _JsProxyBase):
        handler, target = target._px_parts("get")
        if _js_px_trap(handler, "get") is not None:
            return
    if isinstance(target, _JsMap):
        kind, own = "Map", ("get", "set")
    elif isinstance(target, _JsSet):
        kind, own = "Set", ("add",)
        name = "values" if name == "keys" else name or "values"
    else:
        return
    name = name or "entries"
    if name in own or name in ("has", "delete", "clear", "keys", "values", "entries", "forEach"):
        raise _JsTypeError(f"Method {kind}.prototype.{name} called on incompatible receiver #<{kind}>")


def _js_px_iterate(proxy):
    """GetIterator of a proxy (7.4.3): its @@iterator through [[Get]]. An array target's own
    (`Array.prototype[Symbol.iterator]`) walks it as %ArrayIteratorPrototype%.next does, each step
    a [[Get]] of `length` and then of the index (J105-RFX, RFR B3); any other is outside the subset."""
    _js_px_no_slots(proxy)
    method = proxy._px_get(_JS_SYM_ITERATOR, proxy)
    if method is not _JS_OB_BUILTIN_METHODS.get("Array.prototype[Symbol.iterator]"):
        raise TypeError("crabpot: iterating a proxy that is not an array's is outside the subset")
    return _js_px_array_steps(proxy)


def _js_px_array_steps(proxy):
    index = 0
    while index < _js_to_length(proxy._px_get("length", proxy)):
        yield proxy._px_get(str(index), proxy)
        index += 1


def _js_px_base(proxy):
    """The value under `proxy`, or under the proxies it wraps (J105-G6E)."""
    while isinstance(proxy, _JsProxyBase):
        proxy = proxy._px_parts("get")[1]
    return proxy


def _js_px_array_method(proxy, name, args):
    """`p.name(...)` of a builtin's name: the method read with [[Get]] (an array's own is a value, `_js_px_apply`), then
    called; none stops loudly."""
    _js_px_no_slots(proxy, name)
    fn = _js_get(proxy, name)
    if callable(fn) and not isinstance(fn, type):
        return _js_call_this(fn, proxy, args)
    raise _js_outside(name, proxy)


class _JsPxView(list):
    """J105-G1RT4: a proxied array as the list the core's array methods read and write: each step is the proxy's own
    [[Get]], [[HasProperty]], [[Set]] or [[Delete]], in the order of Array.prototype's algorithms, so the traps run as
    in Node. The length is read once (an iterator's, `None` here, at each step); a missing index is a loud stop. With
    name "" it is an argument `concat` spreads; with `None` an element `flat` spreads, a missing index skipped
    (J105-GF8)."""

    __slots__ = ("_px", "_px_name", "_px_n")

    def __init__(self, proxy, name):
        if name == "copyWithin" or not isinstance(_js_px_base(proxy), list):
            raise _js_outside(name, proxy)
        self._px = proxy
        self._px_name = name
        self._px_n = None
        reads = ["length"]
        if name in ("keys", "values", "entries"):
            return
        if name in ("map", "filter", "slice", "splice", "flat", "flatMap"):
            reads = ["length", "constructor"]
        elif name in ("concat", ""):
            reads = ["constructor", _JS_SYM_IS_CONCAT_SPREADABLE, "length"][not name :]
        for key in reads:
            value = proxy._px_get(key, proxy)
            if key == "length":
                self._px_n = _js_to_length(value)
            elif value is not _JS_UNDEFINED and value is not _JS_BUILTIN_VALUES["Array"]:
                raise _js_outside(name, proxy)

    def __len__(self):
        return _js_to_length(self._px._px_get("length", self._px)) if self._px_n is None else self._px_n

    def __bool__(self):
        return True

    def __iter__(self):
        for index in range(self._px_n):
            if self._px_name is not None or self._px._px_has(str(index)):
                yield self[index]

    def __getitem__(self, key):
        if type(key) is _js_b_slice:
            return [self[index] for index in range(self._px_n)[key]]
        proxy = self._px
        if (
            self._px_n is not None
            # These read an index without asking for it first; `None` asks in `__iter__`.
            and self._px_name
            not in (None, "find", "findIndex", "includes", "join", "at", "toSorted", "toReversed", "toSpliced", "with")
            and not proxy._px_has(str(key))
        ):
            raise _js_holes_outside(f".{self._px_name}()")
        return proxy._px_get(str(key), proxy)

    def __setitem__(self, key, value):
        proxy = under = self._px
        if type(key) is not _js_b_slice:
            proxy._px_set(str(key), value, proxy, True)
            return
        start, size = key.start or 0, self._px_n
        by = start + len(value) - key.stop
        if by:
            for index in range(key.stop, size) if by < 0 else range(size - 1, key.stop - 1, -1):
                self[index + by] = self[index]
        # With no trap to see the deletes, writing the length drops the elements (a `set` trap that keeps it: loud).
        while isinstance(under, _JsProxyBase) and _js_px_trap(under._px_handler, "deleteProperty") is None:
            under = under._px_target
        if under is not _js_px_base(proxy):
            for index in range(size - 1, size + by - 1, -1):
                proxy._px_delete_strict(str(index))
        for index, item in enumerate(value, start):
            self[index] = item
        if self._px_name not in ("sort", "fill"):
            self._px_n = size + by
            try:
                self["length"] = size + by
            finally:
                if under is _js_px_base(proxy) and by < 0 and len(under) > size + by:
                    raise TypeError(f"crabpot: .{self._px_name}() of a proxy whose 'set' trap keeps the length is outside the subset")

    def extend(self, values):
        self[self._px_n : self._px_n] = values

    def pop(self, index=-1):
        if not self._px_n:
            self["length"] = 0
            return _JS_UNDEFINED
        index %= self._px_n
        value = self._px._px_get(str(index), self._px)
        self[index : index + 1] = ()
        return value

    def reverse(self):
        for low in range(self._px_n // 2):
            high = self._px_n - 1 - low
            first, last = self[low], self[high]
            self[low], self[high] = last, first


def _js_px_view(proxy, name):
    """The receiver of the core's array method `name` called on `proxy`: the method is read first; one that a trap
    replaced stops loudly. `flat`'s stack: an element it meets, itself when it is no array; the arrays
    being walked stop at the length they have before a trap can run."""
    if type(name) is list:
        name[:] = [(_js_b_map(_js_b_next, [i] * i.__length_hint__()) if _js_b_hasattr(i, "__length_hint__") else i, n) for i, n in name]
        return _JsPxView(proxy, None) if proxy._px_is_array() else proxy
    if proxy._px_get(name, proxy) is not _js_ob_array_method(name):
        raise _js_outside(name, proxy)
    return _JsPxView(proxy, name)


def _js_px_apply(proxy, name, args):
    """`Array.prototype.name` (a value already read) called with `this` = `proxy`. A callback would be handed the view
    for the array: a loud stop."""
    if args and callable(args[0]) and name not in ("push", "includes", "concat", "unshift", "indexOf"):
        raise _js_outside(name, proxy)
    view = _JsPxView(proxy, name)
    helper = "_js_includes_from" if name == "includes" and len(args) > 1 else "_js_m_" + name
    out = _js_call_loose(_js_helper(helper), (view, *args))
    return proxy if out is view else out


class _JsPxFunction(_JsPxObject):
    """A proxy whose target is callable: [[Call]] (10.5.12) and, when the target is a constructor,
    [[Construct]] (10.5.13)."""

    __slots__ = ()

    def __call__(self, *args):
        return self._px_call(_JS_UNDEFINED, list(args))

    def _px_call(self, this, args):
        handler, target = self._px_parts("apply")
        trap = _js_px_trap(handler, "apply")
        if trap is None:
            return _js_call_this(target, this, args)
        return _js_px_call(trap, handler, [target, this, list(args)])

    def _px_construct(self, args, new_target):
        if not self._px_constructs():
            raise _JsTypeError("(intermediate value) is not a constructor")
        handler, target = self._px_parts("construct")
        trap = _js_px_trap(handler, "construct")
        if trap is None:
            if isinstance(target, _JsPxFunction):
                return target._px_construct(args, new_target)
            return _js_ob_reflect_construct(target, list(args))
        made = _js_px_call(trap, handler, [target, list(args), new_target])
        if not _js_ob_is_object(made):
            raise _JsTypeError(f"'construct' on proxy: trap returned non-object ('{_js_px_value_text(made)}')")
        return made

    def _px_constructs(self):
        target = self._px_target
        return isinstance(target, type) or (isinstance(target, _JsPxFunction) and target._px_constructs())


_JS_PROXY_KINDS.update((_JsPxObject, _JsPxArray, _JsPxFunction))


def _js_px_new(target=_JS_UNDEFINED, handler=_JS_UNDEFINED):
    """`new Proxy(target, handler)` (ProxyCreate, 10.5.14)."""
    if not _js_ob_is_object(target) or not _js_ob_is_object(handler):
        raise _JsTypeError("Cannot create proxy with a non-object as target or handler")
    if callable(target):
        return _JsPxFunction(target, handler)
    array = target._px_is_array() if isinstance(target, _JsProxyBase) else isinstance(target, list)
    return (_JsPxArray if array else _JsPxObject)(target, handler)


def _js_px_revocable(target=_JS_UNDEFINED, handler=_JS_UNDEFINED):
    """`Proxy.revocable(target, handler)`: `{ proxy, revoke }`; `revoke()` (any number of times)
    makes every later operation on the proxy V8's TypeError, `typeof` excepted."""
    proxy = _js_px_new(target, handler)
    holder = [proxy]

    def revoke(*_args):
        if holder:
            revoked = holder.pop()
            revoked._px_target = None
            revoked._px_handler = None
        return _JS_UNDEFINED

    return {"proxy": proxy, "revoke": revoke}

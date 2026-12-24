# crabpot runtime submodule `_scope` (J105-RTS): bindings few programs need: the temporal dead zone of `let`/`const`, module cycles and

# ESM scope errors, the `new Error(...)` makers, private members (`#x`), and sloppy-mode writes.
# Moved out of the core unchanged (owner ruling 2026-12-22 "core limit": core <= 455,000 B source); a program loads
# this file only when one of these helpers runs. Every name here is also a name of the core (`__all__`).
from .runtime import (  # noqa: F401
    _Final,
    _JS_ERROR_CLASS,
    _JS_FROZEN,
    _JS_GLOBAL_THIS,
    _JS_OBJECT_CLASS,
    _JS_OBJECT_PROTOTYPE,
    _JS_SYM_TO_STRING_TAG,
    _JS_UNDEFINED,
    _JsBigInt,
    _JsError,
    _JsEvalError,
    _JsMap,
    _JsModuleNs,
    _JsObj,
    _JsRangeError,
    _JsSet,
    _JsSymbol,
    _JsSyntaxError,
    _JsTypeError,
    _JsUriError,
    _js_b_next,
    _js_b_property,
    _js_dec,
    _js_delete,
    _js_get,
    _js_helper,
    _js_inc,
    _js_num,
    _js_private_brand,
    _js_prop_update,
    _js_put,
    _js_str,
    _js_submodule,
    _js_symbol_text,
    _js_tdz,
    _js_to_numeric,
    _js_update_at,
)

__all__ = [
    "_js_write_fails",
    "_js_write_ob_cache",
    "_js_write_ob_names",
    "_js_write_fails_ob",
    "_js_put_sloppy",
    "_js_set_sloppy",
    "_js_prop_update_sloppy",
    "_js_update_at_sloppy",
    "_js_delete_sloppy",
    "_js_private_get",
    "_js_private_set",
    "_js_private_update",
    "_js_private_in",
    "_js_private_receiver",
    "_js_private_method",
    "_js_private_static_method",
    "_js_private_accessor",
    "_js_function_return_this",
    "_js_make_error",
    "_js_make_type_error",
    "_js_make_range_error",
    "_js_make_syntax_error",
    "_js_make_eval_error",
    "_JsTdzMark",
    "_JS_TDZ_MARK",
    "_js_tdz_read",
    "_js_cell_put",
    "_js_tdz_after",
    "_JsTdzRef",
    "_JS_TDZ",
    "_JS_CJS_GLOBAL_LIKE",
    "_js_esm_scope",
    "_js_make_uri_error",
]


def _js_write_fails(obj, key):
    """J105-MOX (owner ruling Q-MOR-1 (A)): whether `obj[key] = value` fails in a way strict code
    throws Node's TypeError for and sloppy code ignores: a primitive receiver (a string, number,
    boolean or BigInt), a `Map` / `Set`'s `size`, a frozen object or array, a module namespace
    object, a getter-only accessor of a class instance. A `null` / `undefined` receiver throws in
    both modes, and a write outside the subset stays outside it: `False` for those. J105-G1CY
    (G1CR B1): a `_JsObj` or a class instance keeps its level (frozen, sealed, not extensible) and
    its non-plain properties in its side record, which `_js_write_fails_ob` reads."""
    if type(obj) is _JsObj:
        # First, so a promoted literal pays no other test; `Object.freeze` records none in `_JS_FROZEN`.
        if obj._js_side is None and obj._js_proto is _JS_OBJECT_PROTOTYPE:
            return False
        return _js_write_fails_ob(obj, key if type(key) is str or type(key) is _JsSymbol else _js_str(key))
    if isinstance(obj, (str, int, float, _JsBigInt)):
        return True
    if isinstance(obj, (_JsMap, _JsSet)):
        return key is _JS_SYM_TO_STRING_TAG or key == "size" and type(key) is str
    if isinstance(obj, (dict, list)):
        return bool(_JS_FROZEN) and id(obj) in _JS_FROZEN or isinstance(obj, _JsModuleNs)
    if isinstance(obj, _JS_OBJECT_CLASS):
        key = key if type(key) is str or type(key) is _JsSymbol else _js_str(key)
        if type(key) is str:
            accessor = _js_b_next(
                (k.__dict__[key] for k in type(obj).__mro__ if key in k.__dict__), None
            )
            if type(accessor) is _js_b_property:
                return accessor.fset is None
        if obj._js_side is not None:
            return _js_write_fails_ob(obj, key)
        # J105-G1CY: a class instance `Object.freeze` flagged (no side record) takes no write.
        return obj._js_frozen is True
    # J105-G1CXc: a builtin's inherited `@@toStringTag` is read-only.
    return key is _JS_SYM_TO_STRING_TAG and type(obj).__name__ in _js_helper("_js_member_tags")


# J105-G1CY: the `_object` names `_js_write_fails_ob` and `_js_delete_sloppy` read, taken at their first use
# (an object with a side record or a prototype of its own exists only once `_object` is loaded).
_js_write_ob_cache: list = []


def _js_write_ob_names():
    names = _js_write_ob_cache
    if not names:
        _js_submodule("_object")
        core = _js_submodule.__globals__
        names.extend(core[n] for n in ("_JsObClassSide", "_JS_ARGUMENTS_OBJECTS", "_js_ob_own", "_js_ob_chain_find"))
    return names


def _js_write_fails_ob(obj, key):
    """J105-G1CY (G1CR B1): whether OrdinarySet answers `false` (object model 5.1) for a `_JsObj` or a
    class instance with a side record or a prototype of its own: an own read-only data property, an own
    or inherited accessor without a setter, an inherited read-only property, or a new key on an object
    that is not extensible. `__proto__` (its setter throws in both modes), a compiled class's prototype
    object and an arguments object (changes the model cannot carry) answer `False`: `_js_put` decides."""
    class_side, arguments, own, chain_find = _js_write_ob_names()
    side = obj._js_side
    if key == "__proto__" or type(side) is class_side or arguments.get(id(obj)) is obj:
        return False
    prop = own(obj, key)
    if prop is None and type(obj) is _JsObj and obj._js_proto is not _JS_OBJECT_PROTOTYPE and obj._js_proto is not None:
        found = chain_find(obj._js_proto, key)
        if found is not None and (found[1].accessor or not found[1].writable):
            prop = found[1]
    if prop is not None:
        return prop.set is _JS_UNDEFINED if prop.accessor else not prop.writable
    return side is not None and not side.extensible


def _js_put_sloppy(obj, key, value):
    """J105-MOX (Q-MOR-1 (A)): `obj.key = value` in sloppy code: `_js_put`, except that a write
    that fails (`_js_write_fails`) is ignored, as sloppy mode ignores it."""
    if not _js_write_fails(obj, key):
        _js_put(obj, key, value)


def _js_set_sloppy(obj, key, value):
    """J105-MOX (Q-MOR-1 (A)): `_js_set` in sloppy code: the value assigned, a failed write
    ignored."""
    if not _js_write_fails(obj, key):
        _js_put(obj, key, value)
    return value


def _js_prop_update_sloppy(obj, key, delta, prefix):
    """J105-MOX (Q-MOR-1 (A)): `_js_prop_update` in sloppy code: the same read and answer, a failed
    write ignored."""
    if not _js_write_fails(obj, key):
        return _js_prop_update(obj, key, delta, prefix)
    old = _js_to_numeric(_js_get(obj, key))
    if isinstance(old, _JsBigInt):
        new = _JsBigInt(old.value + delta)
    else:
        old = _js_num(old)
        new = _js_num(old + delta)
    return new if prefix else old


def _js_update_at_sloppy(obj, key, delta, prefix):
    """J105-MOX (Q-MOR-1 (A)): `_js_update_at` in sloppy code: the same read and answer, a failed
    write ignored."""
    if not _js_write_fails(obj, key):
        return _js_update_at(obj, key, delta, prefix)
    old = _js_to_numeric(_js_get(obj, key))
    if isinstance(old, _JsBigInt):
        new = _JsBigInt(old.value + delta)
    else:
        new = _js_num(old + delta)
    return new if prefix else old


def _js_delete_sloppy(obj, key):
    """J105-MOX (Q-MOR-1 (A)): `delete obj[key]` in sloppy code: `false` where strict code throws
    Node's TypeError (an own key of a frozen object, an export of a module namespace object),
    else `_js_delete`. J105-G1CY (G1CR B1): a non-configurable own property of a `_JsObj` or a class
    instance with a side record (frozen, sealed, or defined so) is `false` too."""
    if (type(obj) is _JsObj or isinstance(obj, _JS_OBJECT_CLASS)) and obj._js_side is not None:
        class_side, arguments, own, _find = _js_write_ob_names()
        if type(obj._js_side) is not class_side and arguments.get(id(obj)) is not obj:
            prop = own(obj, key if type(key) is str or type(key) is _JsSymbol else _js_str(key))
            if prop is not None and not prop.configurable:
                return False
    if isinstance(obj, dict):
        name = key if isinstance(key, str) else _js_str(key)
        if name in obj and (
            isinstance(obj, _JsModuleNs) or (_JS_FROZEN and id(obj) in _JS_FROZEN)
        ):
            return False
    return _js_delete(obj, key)


def _js_private_get(obj, attr):
    """`o.#x` of a private field (instance or static)."""
    own = getattr(obj, "__dict__", None)
    if own is not None and attr in own:
        return own[attr]
    raise _js_private_brand(obj, attr, False)


def _js_private_set(obj, attr, value):
    """`o.#x = value` of a private field (instance or static), answering `value`."""
    own = getattr(obj, "__dict__", None)
    if own is None or attr not in own:
        raise _js_private_brand(obj, attr, True)
    if isinstance(obj, type):
        setattr(obj, attr, value)
    else:
        own[attr] = value
    return value


def _js_private_update(obj, attr, delta, prefix):
    """`o.#x++` / `--o.#x` ...: ToNumeric of the field, plus or minus one written back; the new
    value (prefix) or the old one as a number."""
    old = _js_to_numeric(_js_private_get(obj, attr))
    new = _js_inc(old) if delta > 0 else _js_dec(old)
    _js_private_set(obj, attr, new)
    return new if prefix else old


def _js_private_in(obj, attr, cls, brand=None):
    """`#x in obj`: a field's slot (`cls` None), else an instance of `cls` (a method or accessor);
    V8's TypeError for a primitive."""
    if obj is None or obj is _JS_UNDEFINED or isinstance(
        obj, (bool, int, float, str, _JsBigInt, _JsSymbol)
    ):
        # J105-SYX (B5): a symbol is a primitive too, printed as V8 prints it (`Symbol(s)`).
        text = _js_symbol_text(obj) if type(obj) is _JsSymbol else _js_str(obj)
        raise _JsTypeError(f"Cannot use 'in' operator to search for '#{attr[15:]}' in {text}")
    if cls is not None:
        return isinstance(obj, cls) and (brand is None or brand in obj.__dict__)
    own = getattr(obj, "__dict__", None)
    return own is not None and attr in own


def _js_private_receiver(obj, cls, attr):
    """V8's TypeError for a private method or accessor of `cls` reached through `obj`."""
    if obj is None or obj is _JS_UNDEFINED:
        # V8 names the class's brand here, not the member.
        return _JsTypeError(f"Cannot read properties of {_js_str(obj)} (reading '{cls._js_name}')")
    return _JsTypeError(f"Receiver must be an instance of class {cls._js_name}")


def _js_private_method(obj, cls, attr, brand=None):
    """`obj.#m` of an instance method, to be called. `brand`: the slot a class that extends a
    compiled class writes once its constructor has added the methods (none: an instance is)."""
    if isinstance(obj, cls) and (brand is None or brand in obj.__dict__):
        return getattr(obj, attr)
    raise _js_private_receiver(obj, cls, attr)


def _js_private_static_method(obj, cls, attr):
    """`obj.#m` of a static method of `cls` (only `cls` itself has it), to be called."""
    if obj is cls:
        return getattr(cls, attr)
    raise _JsTypeError(f"Receiver must be class {cls._js_name}")


def _js_private_accessor(op, obj, cls, attr, brand, *value):
    """`obj.#x` of a private accessor, read (`op` is `getattr`) or written (`setattr`, answering
    the value written); `brand` as for `_js_private_method`."""
    if not (isinstance(obj, cls) and (brand is None or brand in obj.__dict__)):
        raise _js_private_receiver(obj, cls, attr)
    if value:
        setattr(obj, attr, value[0])
        return value[0]
    return getattr(obj, attr)


def _js_function_return_this(_source):
    """`Function('return this')`, the fixed phrase: a NEW function on every evaluation (so two
    evaluations are not `===`, as in Node), which takes any arguments and answers the global object."""

    def anonymous(*_args):
        return _JS_GLOBAL_THIS

    return anonymous


def _js_make_error(message=_JS_UNDEFINED):
    """`Error(message)` and `new Error(message)`: the message is ToString of the argument, none
    when it is `undefined`."""
    return _JsError(message)


def _js_make_type_error(message=_JS_UNDEFINED):
    """`TypeError(message)` and `new TypeError(message)`, as `_js_make_error`."""
    return _JsTypeError(message)


def _js_make_range_error(message=_JS_UNDEFINED):
    """`RangeError(message)` and `new RangeError(message)`, as `_js_make_error`."""
    return _JsRangeError(message)


def _js_make_syntax_error(message=_JS_UNDEFINED):
    """`SyntaxError(message)` and `new SyntaxError(message)`, as `_js_make_error`."""
    return _JsSyntaxError(message)


def _js_make_eval_error(message=_JS_UNDEFINED):
    """`EvalError(message)` and `new EvalError(message)`, as `_js_make_error`."""
    return _JsEvalError(message)


class _JsTdzMark:
    """J105-SCX: what a shadowing local holds before its declaration has run, when a function
    made before it may read it (`_js_tdz_read`)."""

    __slots__ = ()


_JS_TDZ_MARK: _Final = _JsTdzMark()


def _js_tdz_read(value, name):
    """J105-SCX: a closure's read of a shadowing local that may be in its dead zone."""
    if value is _JS_TDZ_MARK:
        _js_tdz(name)
    return value


def _js_cell_put(cell, value):
    """J105-SCX: `x = value` as an expression, `x` a loop binding's per-iteration cell."""
    cell[0] = value
    return value


def _js_tdz_after(value, name):
    """J105-SCX: `x = value` in `x`'s dead zone: JS evaluates the value, then throws."""
    _js_tdz(name)


class _JsTdzRef:
    """J105-SCX: the target of a write in a shadowing declaration's dead zone (`_JS_TDZ["x"]`):
    reading it (a compound assignment, an update) or storing to it is Node's ReferenceError."""

    __slots__ = ()

    def __getitem__(self, name):
        _js_tdz(name)

    def __setitem__(self, name, value):
        _js_tdz(name)


_JS_TDZ: _Final = _JsTdzRef()


_JS_CJS_GLOBAL_LIKE = ("require", "module", "exports", "__filename", "__dirname")


def _js_esm_scope(error):
    """J105-MOX (MOR M3): Node's decoration of an error that escapes a module's evaluation
    (`explainCommonJSGlobalLikeNotDefinedError`, Node 26): a JS error whose `name` reads
    `ReferenceError` and whose `message` is exactly `<g> is not defined`, `g` a CommonJS global,
    gets ` in ES module scope` (and `, you can use import instead` for `require`), on the same
    object; the decorated text no longer matches, so an outer module leaves it. Node's further
    hint for a root `.js` file under `"type": "module"` names the host's package.json path: not
    reproduced (docs/compiler/subset.md)."""
    if not isinstance(error, _JS_ERROR_CLASS):
        return
    if _js_get(error, "name") != "ReferenceError":
        return
    message = _js_get(error, "message")
    if not isinstance(message, str) or message not in [f"{g} is not defined" for g in _JS_CJS_GLOBAL_LIKE]:
        return
    message += " in ES module scope"
    if message.startswith("require "):
        message += ", you can use import instead"
    _js_put(error, "message", message)
    error.args = (message,)


def _js_make_uri_error(message=_JS_UNDEFINED):
    """`URIError(message)` and `new URIError(message)`, as `_js_make_error`."""
    return _JsUriError(message)

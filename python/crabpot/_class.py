# crabpot runtime submodule `_class` (C06 class heritage): what a class that extends a compiled class

# needs beyond Python's own inheritance. `super.x` in an instance member is [[Get]] of `x` from the base's
# prototype on, with `this` as the receiver. A class that extends a constructor function.
# `Symbol.prototype`, an object built from `_object`'s
# pieces as an accessor literal's is (`_object.py` is at its size limit, and a submodule of its own needs the
# core's index). A program loads this file only when one of these helpers runs.
# Every name here is also a name of the core (`__all__`).
from .runtime import (  # noqa: F401
    _js_b_next, _js_b_tuple, _js_call_loose, _js_method_of, _js_method_value, _js_str, _js_with_this, _JS_ERROR_CLASS,
    _JS_OBJECT_CLASS, _JS_FN_PROPS, _JS_FROZEN, _JS_UNDEFINED, _JS_OBJECT_PROTO_FACES, _JS_PROTOTYPES,
    _JS_SYM_TO_PRIMITIVE, _JS_SYM_TO_STRING_TAG, _JsAggregateError, _JsObj, _JsProxyBase, _JsPyArgsError, _JsSymbol,
    _js_symbol_text, _js_this_fn, _js_define_field, _js_b_classmethod, _js_b_hasattr, _js_b_issubclass,
    _js_b_property, _js_b_staticmethod, _js_b_zip, _js_class_in, _js_class_names, _js_get, _js_num_str, _js_getter_only,
    _js_helper, _js_in, _js_is_primitive, _js_own_keys, _js_py_args_late, _js_shadowable, _js_static_accessor,
    _js_submodule, _js_typeof, _js_code, _js_is_fn, _js_sys, _JsTypeError, _js_not_fn, _js_re,
)

__all__ = [
    "_js_cls_super_get", "_js_cls_heritage", "_js_cls_super_static", "_js_cls_ctor_return", "_JsClsAnswer",
    "_JsClsNew", "_JsClsFnNew", "_JsClsMember", "_js_cls_fn_accessor", "_js_cls_proto_accessor", "_js_cls_called_on",
    "_js_cls_fields", "_JsClsErrorAccessor", "_js_cls_error_cause", "_js_cls_method", "_js_cls_names",
    "_js_cls_apply", "_js_cls_this_error", "_js_cls_error_accessor", "_js_cls_keys", "_js_cls_for_in",
    "_js_cls_no_new", "_js_cls_invoke", "_JS_CLS_PROTOCOL", "_JS_CLS_FN_BASES", "_js_cls_fn_base",
    "_js_cls_answers_through", "_js_cls_rebound", "_JsClsGet", "_JsClsSet", "_js_cls_obj_build", "_JS_CLS_OB",
    "_js_cls_symbol_method", "_js_cls_symbol_proto", "_js_cls_symbol_same", "_js_cls_symbol_text",
]


def _js_cls_super_get(cls, obj, key):
    """`super.key` read in an instance member of compiled class `cls`, `obj` its `this`: the member
    `key` of the first class after `cls` (in JS, the base's prototype chain) that declares it, a
    getter run on `obj`, a method as a function value; past the compiled classes, Object.prototype's
    member (or `undefined`). `super.constructor` is the base class."""
    for klass in cls.__mro__[1:]:
        if klass is _JS_OBJECT_CLASS or klass is _JS_ERROR_CLASS:
            break
        if "_js_fn_base" in klass.__dict__:
            return _js_cls_called_on(_js_submodule.__globals__["_js_ob_get"](klass._js_proto, key, obj), obj)
        own = klass.__dict__.get("_js_own")
        if own is None or key not in own or key not in klass.__dict__:
            continue
        member = klass.__dict__[key]
        if isinstance(member, _js_b_property):
            return _JS_UNDEFINED if member.fget is None else member.fget(obj)
        if isinstance(member, (_js_b_staticmethod, _js_b_classmethod)):
            continue
        if _js_b_hasattr(member, "__get__"):
            return member.__get__(obj, type(obj))
        return member
    if key == "constructor":
        return cls.__mro__[1]
    if _js_b_issubclass(cls, _JS_ERROR_CLASS):
        # Error.prototype's own `name` and `message`; its `toString`, run on `obj`.
        if key == "name":
            return "Error"
        if key == "message":
            return ""
        if key == "toString":
            return _JS_ERROR_CLASS.toString.__get__(obj, type(obj))
    # `Object.prototype`'s method value, with `obj` as its `this`.
    return _js_with_this(_js_get({}, key), obj)


def _js_cls_heritage(value, text):
    """`class C extends <value>` where the compiler does not know `value` as a class: a compiled class
    is the base; any other value V8's TypeError, naming it as V8 does (a primitive as its string, a
    plain object `#<Object>`, an instance `#<Class>`, an Error `name: message`, an array `[object Array]`). A constructor
    function's is `_js_cls_fn_base`'s; any other function or builtin is outside the subset."""
    if isinstance(value, type) and _js_b_issubclass(value, _JS_OBJECT_CLASS) and "_js_own" in value.__dict__:
        return value
    _js_submodule("_object")
    if _js_submodule.__globals__["_js_ob_is_ctor"](value):
        return _js_cls_fn_base(value)
    if value is _JS_UNDEFINED or isinstance(value, (str, bool)):
        shown = "undefined" if value is _JS_UNDEFINED else ("true" if value is True else "false" if value is False else value)
    elif isinstance(value, (int, float)):
        shown = _js_num_str(value)
    elif type(value) is dict:
        shown = "#<Object>"
    elif type(value) is list:
        shown = "[object Array]"
    elif isinstance(value, _JS_ERROR_CLASS):
        # V8 names an Error by its `name: message` (Error.prototype.toString's
        # text), not `#<Error>`.
        shown = _JS_ERROR_CLASS.toString(value)
    elif isinstance(value, _JS_OBJECT_CLASS) and not isinstance(value, type) and not callable(value):
        shown = f"#<{value._js_name}>"
    else:
        raise TypeError(f"crabpot: class extends {text} (not a compiled class) is outside the subset")
    raise _JsTypeError(f"Class extends value {shown} is not a constructor or null")


def _js_cls_super_static(cls, key):
    """`super.key` in a static method of compiled class `cls`: `key` of the first class after `cls`
    that has it as a static member (a static method bound to `cls` as its `this`, a static field's
    value); `undefined` past the compiled classes."""
    for klass in cls.__mro__[1:]:
        if klass is _JS_OBJECT_CLASS or klass is _JS_ERROR_CLASS:
            break
        names = klass.__dict__
        if "_js_fn_base" in names:
            return _js_cls_called_on(type(klass)._js_read(cls, key), cls)
        slot = "_js_s_" + key
        if slot in names:
            member = names[slot]
            if type(member) is _js_static_accessor:
                return member.fget() if member.fget else _JS_UNDEFINED
            return member.__get__(None, cls) if _js_b_hasattr(member, "__get__") and not callable(member) else member
        if key in names and key not in names.get("_js_own", ()):
            member = names[key]
            return member.__get__(None, cls) if _js_b_hasattr(member, "__get__") else member
    return _JS_UNDEFINED


def _js_cls_ctor_return(this, value, cls=None):
    """`return value` in the constructor of a class that extends no other: `None`
    (`__init__`'s answer, `this` stays the result of `new`) for `this` itself and for a primitive, as
    JS ignores those. An object is the answer of `new`: (as in semver's `new
    SemVer(version)` answering `version`), when `this` was made by `new` of the class `cls` itself
    (whose metaclass `_JsClsNew` answers it), it ends the constructor with `_JsClsAnswer`. For a class
    that extends `cls` it would be what that class's `super()` binds `this` to, which a Python
    constructor cannot give: outside the subset, loudly. A compiled class that extends `cls`
    takes the object as its `this` too (`_js_cls_rebound`, in its constructor's `super()` branch)."""
    if value is this or value is None or _js_typeof(value) not in ("object", "function"):
        return None
    if cls is not None and _js_cls_answers_through(type(this), cls):
        raise _JsClsAnswer(value)
    raise TypeError("crabpot: a constructor's return of an object other than this is outside the subset")


class _JsClsAnswer(BaseException):
    """The object a base class's constructor returned, on its way to `_JsClsNew.__call__`. A
    `BaseException`, so no lowered `catch` (`except Exception`) takes it; a `finally` still runs, as JS
    runs it on a `return`."""

    def __init__(self, value):
        BaseException.__init__(self)
        self.value = value


class _JsClsNew(type):
    """The metaclass of a compiled class whose constructor returns a value (the compiler
    writes `metaclass=_JsClsNew` only on such a class): `new C(...)` (a call of `C`) answers the object
    the constructor returned (`_js_cls_ctor_return`), else the instance, as JS's [[Construct]] does."""

    def __call__(cls, *args, **kwargs):
        try:
            return type.__call__(cls, *args, **kwargs)
        except _JsClsAnswer as answer:
            return answer.value


class _JsClsFnNew(_JsClsNew):
    """The metaclass of a class that extends a constructor function `F` (`_js_cls_fn_base`), whose
    [[Prototype]] `F` is: a property the class chain does not declare is `F`'s, read live, a getter run on the class.
    What `F` has as an accessor or read-only is not written through the class, loudly."""

    def _js_read(cls, key):
        core = _js_submodule.__globals__
        prop = core["_js_ob_own"](cls._js_fn_base, key)
        if prop is not None:
            if not prop.accessor:
                return prop.value
            return _JS_UNDEFINED if prop.get is _JS_UNDEFINED else core["_js_call_this"](prop.get, cls, ())
        if cls._js_has(key):
            raise TypeError(f"crabpot: reading {key!r} of a class that extends a function is outside the subset")
        return _JS_UNDEFINED

    def _js_has(cls, key):
        return _js_submodule.__globals__["_js_ob_fn_in"](key, cls._js_fn_base)

    def __setattr__(cls, name, value):
        if name[:6] == "_js_s_":
            prop = _js_submodule.__globals__["_js_ob_own"](cls._js_fn_base, name[6:])
            if prop is not None and (prop.accessor or not prop.writable):
                raise TypeError(f"crabpot: assigning {name[6:]!r}, which the function a class extends has, is outside the subset")
        type.__setattr__(cls, name, value)


class _JsClsMember:
    """A data property of a function's prototype chain, on the class made for it: read as it is
    (Python would bind a function to the instance; a JS call passes `this` itself), but for a method the runtime
    itself looks for and calls (`_JS_CLS_PROTOCOL`), which is bound. Read off the class it is itself."""

    __slots__ = ("value", "bound")

    def __init__(self, value, bound):
        self.value = value
        self.bound = bound

    def __get__(self, obj, _owner=None):
        return self if obj is None else _js_with_this(self.value, obj) if self.bound else self.value


def _js_cls_fn_accessor(prop):
    """An accessor of a function's prototype chain as a Python property, each half run on the instance."""
    call = _js_submodule.__globals__["_js_call_this"]
    get, set_ = prop.get, prop.set
    return _js_b_property(
        None if get is _JS_UNDEFINED else lambda obj: call(get, obj, ()),
        None if set_ is _JS_UNDEFINED else lambda obj, value: call(set_, obj, (value,)),
    )


def _js_cls_proto_accessor(proto, key, desc):
    """A new accessor, not enumerable, on the prototype object of a compiled class that nothing extends yet:
    one of the Python class, which an own property shadows. False (a loud stop) for anything else."""
    core = _js_submodule.__globals__
    klass = core["_JS_OB_CLASS_OF"].get(id(proto), type)
    side = proto._js_side
    if (
        not _js_b_issubclass(klass, _JS_OBJECT_CLASS)
        or core["_js_ob_of_runtime"](klass)
        or klass.__subclasses__()
        or not (side.extensible and desc.is_accessor())
        or type(key) is not str
        or key[:1] == "_"
        or key in ("stack", "cause")
        or key in side.props
        or key in _js_class_names(klass, "_js_own") - _js_class_names(klass, "_js_own_methods")
    ):
        return False
    prop = core["_js_ob_validate_and_apply"](None, desc, True, key)
    if prop.enumerable:
        return False
    side.order.append(key)
    side.props[key] = prop
    own = {key}
    setattr(klass, key, _js_shadowable(_js_cls_fn_accessor(prop), key))

    # What a base class does for a new subclass runs first (`object`'s own does nothing: `id` stands for it).
    before = getattr(klass.__init_subclass__, "__func__", id)

    def made(cls):
        before(cls)
        if key in _js_cls_fields(cls):
            raise TypeError("crabpot: a field over a late accessor is outside the subset")

    klass.__init_subclass__ = _js_b_classmethod(made)
    klass._js_own |= own
    klass._js_own_methods |= own & _JS_CLS_PROTOCOL
    core["_JS_CLASS_NAMES"].clear()
    return True


def _js_cls_called_on(value, this):
    """`super.m`, `m` found past a function base: a function as called with `this`, else the value."""
    return value if isinstance(value, type) or _js_typeof(value) != "function" else _js_with_this(value, this)


def _js_cls_fields(cls):
    """The names of `cls`'s own `_js_own` that are fields: a method or an accessor is in the class's dict
    under its name (a static method may share a field's)."""
    own = cls.__dict__
    return {k for k in own.get("_js_own", ()) if k not in own or type(own[k]) is _js_b_staticmethod}


class _JsClsErrorAccessor(_js_shadowable):
    """An accessor `message`, `stack` or `cause` of an Error subclass. V8's Error constructor DEFINES an own
    data property of the name on the instance (`message` when one is passed, `cause` when the options have one,
    `stack` always), so a read finds that first and a write goes to it; the getter and setter answer only without
    it. The text of a `stack` is not modelled: a loud stop."""

    def _js_is_own(self, obj):
        own = obj.__dict__
        key = self._js_key
        if key in own or key == "stack":
            return True
        if key == "cause":
            # A `[[python_args]]` error's
            return len(obj.args) > 1
        if isinstance(obj, _JsPyArgsError) and obj.args:
            # Made at its first read
            own[key] = _js_py_args_late(obj.args[0])
            return True
        return False

    def __get__(self, obj, owner=None):
        if obj is None:
            return self
        if self._js_is_own(obj):
            own = obj.__dict__
            if self._js_key in own:
                return own[self._js_key]
            raise TypeError(f"crabpot: reading an Error's {self._js_key!r} is outside the subset")
        return _JS_UNDEFINED if self.fget is None else self.fget(obj)

    def __set__(self, obj, value):
        if self._js_is_own(obj):
            obj.__dict__[self._js_key] = value
        elif self.fset is None:
            raise _js_getter_only(obj, self._js_key)
        else:
            self.fset(obj, value)


def _js_cls_error_cause(error, options):
    """InstallErrorCause: when `options` is an object with a `cause` property (an inherited one too), its
    value is an own, non-enumerable `cause` of `error`; one a subclass declares as a field is defined again by the
    field, enumerable."""
    if _js_is_primitive(options) or type(options) is _JsSymbol or not _js_in("cause", options):
        return
    value = _js_get(options, "cause")
    if not any("cause" in _js_cls_fields(cls) for cls in type(error).__mro__):
        # The side record first: it lists the error's keys as they are.
        side = _js_helper("_js_ob_side")(error)
        for key in ("cause", "errors") if isinstance(error, _JsAggregateError) else ("cause",):
            side.order.append(key)
            side.props[key] = _js_helper("_JsObProp")(False, _JS_UNDEFINED, None, None, True, False, True)
    error.__dict__["cause"] = value


def _js_cls_method(obj, key):
    """`obj.key`, a method of `obj`'s class the compiler could not name (`const { send } = m`), as the one
    `_JsMethodValue` of the class and name. A kept async method (an `async def`, or the `def` that runs it to its end)
    stays a loud stop."""
    cls = _js_b_next(c for c in type(obj).__mro__ if key in c.__dict__)
    fn = cls.__dict__[key]
    code = _js_code(fn)
    if not code or code.co_flags & 128 or "_js_run_sync" in _js_cls_names(cls, fn):
        raise _js_method_value(key)
    return _js_method_of(obj, key, None, None)


def _js_cls_names(cls, fn):
    """The names the code of a method uses: its own, that of the functions in it, of its async body (`_js_ab_m`) and of
    the module function its one line forwards to (`_js_method_C_m`)."""
    codes = [_js_code(fn)]
    names = getattr(fn, "__globals__", None) or _js_sys.modules[fn.__module__].__dict__
    for code in codes:
        for n in code.co_names:
            f = cls.__dict__.get(n) if n[:7] == "_js_ab_" else n[:11] == "_js_method_" and names.get(n)
            if f and _js_code(f) not in codes:
                codes.append(_js_code(f))
        codes += [c for c in code.co_consts if type(c) is type(code)]
    return {n for code in codes for n in code.co_names}


def _js_cls_apply(value, this, args):
    """The method value `value` called with a `this` that is no instance of its class. A nullish one runs the method:
    its first `this.x` raises, as in JS (`_js_cls_this_error`), and any other runs one that never reads `this`;
    the rest is a loud stop, and so is a method that says something else for `undefined` than JS: `type(self)`
    (`this.constructor`), `super`, a private name."""
    import dis

    fn = value._js_fn
    # What an instruction names, two names in one of 3.13's.
    said = [i.argval for i in dis.get_instructions(_js_code(fn))]
    if this is None or this is _JS_UNDEFINED or not any("self" in (a if type(a) is _js_b_tuple else [a]) for a in said):
        if not any(n in ("type", "super", "_js_private_in") or n[:6] == "_js_p_" for n in _js_cls_names(value._js_owner, fn)):
            try:
                return _js_call_loose(fn, [this, *args])
            except AttributeError as error:
                raise _js_cls_this_error(error) or error from None
    raise TypeError(
        f"crabpot: calling the method {getattr(value._js_owner, '_js_name', '?')}.{value._js_name}"
        " with a this that is not an instance of its class is outside the subset"
    )


def _js_cls_this_error(error):
    """V8's TypeError for the Python `AttributeError` of `self.x`, `self` a nullish `this`, and for the `TypeError` of
    `f()`, `f` no function; None for any other one."""
    import dis
    import opcode

    tb = error.__traceback__
    while tb.tb_next:
        tb = tb.tb_next
    code = tb.tb_frame.f_code
    if type(error) is TypeError:
        # The call that failed is in compiled code (inlined, the runtime has the same globals), and the
        # widest expression that starts where it does, or after a `(`, is a name of `_JS_CALLED`.
        names = tb.tb_frame.f_globals.get("_JS_CALLED")
        if not names or str(error)[-16:] != " is not callable" or not _js_re.match(r"_js(_(fn|static|top)\d|_(ab|kept|tla|s[gms]|typed_body)_|_method_+[A-Z]|[vx])|(?!_[jJ][sS])", code.co_qualname):
            return None
        found, ops, last = [], [], None
        for i in dis.get_instructions(code):
            if i.opname == "EXTENDED_ARG":
                continue
            name = i.argval
            if i.opname == "PUSH_NULL":
                # From 3.13 on, one instruction may bind a name and load the callee: this one says where that is.
                name = last[-1] if type(last) is _js_b_tuple else ""
            else:
                ops.append((i.opname[:4], name))
            last = i.argval
            if name != "" and "JUMP" not in i.opname and i.positions and i.positions.col_offset is not None:
                found.append((i.offset, len(ops), str(name), *i.positions))
        for offset, after, _, line, _, at, stop in found:
            if offset == tb.tb_lasti:
                name, end, start, k = max(
                    ((name, end, at - start, k) for _, k, name, top, low, start, end in found if top == line == low and 0 <= start - at < 2 and end < stop),
                    key=lambda x: (x[2], x[1]), default=("", 0, 0, 0),
                )
                if name in names and end + start - at == len(name.encode()):
                    # `_js_for_of(f(), "f", True)`: V8 has other words where the answer is iterated.
                    text = names[name]
                    kinds, args = _js_b_zip(*ops[after : after + 2], ("", ""), ("", ""))
                    iterated = _js_re.fullmatch("_js_(for_of|spread_list|destructure(_rest|_open)?)", str(ops[k - 2][1]))
                    if iterated and (kinds[:2] == ("LOAD", "LOAD") and text in args or kinds[0] == "LOAD" and kinds[1] in ("CALL", "PREC")):
                        text += "()"
                    if ops[k - 2][1] == "_js_gen_all" and str(args[0])[:6] == "yield*":
                        text = args[0]
                    return _js_not_fn(text)
        return None
    # Python 3.11 and 3.12 set no `error.name` for a store.
    kind, _, name = str(error).partition(" has no attribute '")
    name = name.partition("'")[0]
    this = tb.tb_frame.f_locals.get("self", tb)
    put = None
    if this is tb and kind in ("'NoneType' object", "'_JsUndefined' object"):
        # The frame of a function compiled with mypyc holds nothing but its line.
        put = _js_helper("_js_md_put")(tb, name)
        if put is not None:
            this = None if kind[1] == "N" else _JS_UNDEFINED
    if this is not None and this is not _JS_UNDEFINED or not name or name[:3] == "_js":
        return None
    if put is None:
        op, arg = code.co_code[tb.tb_lasti :][:2]
        # A field named like a Python keyword is written by `setattr`, the one call with three arguments.
        put = (op := opcode.opname[op]) == "STORE_ATTR" or op == "CALL" and arg == 3
    how = "set" if put else "read"
    return _JsTypeError(f"Cannot {how} properties of {_js_str(this)} ({how}{'t' * put}ing '{name}')")


def _js_cls_error_accessor(cls, key):
    """The accessor `key` of the Error subclass `cls`, made to give way to the instance's own property."""
    setattr(cls, key, _JsClsErrorAccessor(cls.__dict__[key], key))


def _js_cls_keys(cls):
    """`Object.keys(C)` of a compiled class: its own static fields and expandos (an accessor and a method
    are not enumerable). In JS's order: array indices, a static field named `length` or `name` (a class has
    both from the start), then the others as they were defined."""
    names = [k[6:] for k, v in cls.__dict__.items() if k[:6] == "_js_s_" and type(v) is not _js_static_accessor]
    return _js_own_keys([k for k in ("length", "name") if k in names] + [k for k in names if k not in ("length", "name")])


def _js_cls_for_in(value):
    """`for (k in value)` of an instance of a class that extends a function: its own keys, then the enumerable
    ones of the function's prototype chain; of the class itself (its statics, then the function's), a loud stop.
    Of any other compiled class: its enumerable statics, then each base's that no nearer class hides (a
    static method or accessor hides one too, and a class's own `name`, `length` and `prototype` always do)."""
    if not isinstance(value, type):
        return _js_submodule.__globals__["_js_ob_for_in"](value)
    if _js_b_hasattr(value, "_js_fn_base"):
        raise TypeError("crabpot: for-in over a class that extends a function is outside the subset")
    if _js_b_issubclass(value, _JS_ERROR_CLASS):
        # An Error class inherits V8's enumerable `Error.stackTraceLimit`.
        raise TypeError("crabpot: for-in over an Error class is outside the subset")
    seen: set = set()
    keys = []
    for klass in value.__mro__:
        if klass is _JS_OBJECT_CLASS:
            break
        own = klass.__dict__
        if "_js_own" not in own and any(
            k[:1] != "_" and not callable(v) and not _js_b_hasattr(type(v), "__get__") for k, v in own.items()
        ):
            raise TypeError("crabpot: for-in over a function or class with keys of its own is outside the subset")
        keys += [k for k in _js_cls_keys(klass) if k not in seen]
        seen.update(k[6:] for k in own if k[:6] == "_js_s_")
        seen.update(k for k, v in own.items() if type(v) is _js_b_staticmethod)
        seen.update(("length", "name", "prototype"))
    return (k for k in keys if _js_class_in(value, k))


def _js_cls_no_new(fn, *args):
    """A class called without `new`: Node's TypeError for a compiled one. `Error` and its
    native subclasses (the core's) make an error."""
    if fn.__module__ == _JS_ERROR_CLASS.__module__ and _js_b_issubclass(fn, _JS_ERROR_CLASS) and fn._js_name != "AggregateError":
        return fn(*args)
    if "_js_own_methods" in fn.__dict__:
        raise _JsTypeError(f"Class constructor {fn._js_name} cannot be invoked without 'new'")
    raise TypeError("crabpot: calling a class without new is outside the subset")


def _js_cls_invoke(receiver, name, args):
    """`receiver.name(...args)`, `name` also a method of a compiled class the receiver is no instance of (a
    plain object, ...): the function `[[Get]]` finds, called with `this` = `receiver`; anything else is a loud stop,
    and so is a call with arguments whose member a getter or a `get` trap answers: JS runs that before the arguments."""
    # A function of the prototype chain a class extends, which no own property hides.
    fn = getattr(type(receiver), name, None)
    if type(fn) is _JsClsMember and callable(fn.value) and receiver._js_side is None and name not in receiver.__dict__:
        return _js_helper("_js_call_this")(fn.value, receiver, args)
    fn = _js_get(receiver, name)
    late = isinstance(fn, type) or _js_typeof(fn) != "function"
    if args and not late and type(receiver) is not dict:
        at = receiver
        while isinstance(at, _JsProxyBase):
            late = late or _js_in("get", at._px_handler)
            at = at._px_target
        if _js_is_fn(at):
            at = _JS_FN_PROPS.get(at)
        late = late or isinstance(getattr(type(at), name, None), _js_b_property) or _js_b_hasattr(at, "_js_s_" + name)
        if type(at) is _JsObj:
            found = _js_helper("_js_ob_chain_find")(at, name)
            late = late or found and found[1].accessor
        elif side := getattr(at, "_js_side", None):
            late = late or name in side.props and side.props[name].accessor
    if late:
        raise _js_helper("_js_outside")(name, receiver)
    return _js_helper("_js_call_this")(fn, receiver, args)


# The methods a conversion or `await` finds on an instance through its class's `_js_own_methods`.
_JS_CLS_PROTOCOL: frozenset = frozenset({"toString", "valueOf", "toJSON", "then"})
# A constructor function a class extended -> (its `prototype` then, the class made for it).
_JS_CLS_FN_BASES: dict = {}


def _js_cls_fn_base(fn):
    """Object model 6.6: `class C extends F`, `F` a constructor function: the Python class `C` is
    made on, one for each `F` and `F.prototype`. Its constructor (`super(...)`) runs `F` with `this` the instance
    and `new.target` its class; the properties along `F.prototype`'s chain are its members, and the objects of that
    chain take no change from here on (`_JsObClassSide`: a loud stop), so the members stay what JS would find.
    `F` returning another object, its own `Symbol.hasInstance`, a symbol key, a read-only property, a conversion method that is none, and a chain through anything but objects
    made by the program stop loudly."""
    core = _js_submodule.__globals__
    proto = _js_get(fn, "prototype")
    made = _JS_CLS_FN_BASES.get(fn)
    if made is not None and made[0] is proto:
        return made[1]
    if proto is not None and not core["_js_ob_is_object"](proto):
        raise _JsTypeError(f"Class extends value does not have valid prototype property {core['_js_str'](proto)}")
    name = _js_get(fn, "name")
    if core["_js_ob_own"](fn, core["_JS_SYM_HAS_INSTANCE"]) is not None:
        raise TypeError(f"crabpot: class extends {name}, which has a Symbol.hasInstance of its own, is outside the subset")
    members = {}
    levels = []
    walk = proto
    while walk is not core["_JS_OBJECT_PROTOTYPE"]:
        if type(walk) is not _JsObj or core["_js_ob_class_of"](walk) is not None:
            raise TypeError(f"crabpot: class extends {name}, whose prototype chain is not plain objects, is outside the subset")
        levels.append(walk)
        for key in core["_js_ob_own_keys"](walk):
            prop = core["_js_ob_own"](walk, key)
            bound = key in _JS_CLS_PROTOCOL
            if (
                type(key) is _JsSymbol
                or key[:2] == "__"
                or key[:4] == "_js_"
                or not (prop.accessor or prop.writable)
                or bound and (prop.accessor or _js_typeof(prop.value) != "function")
            ):
                raise TypeError(f"crabpot: class extends {name}, whose prototype has a member the subset does not carry over, is outside the subset")
            if key != "constructor" and key not in members:
                members[key] = _js_cls_fn_accessor(prop) if prop.accessor else _JsClsMember(prop.value, bound)
        walk = walk._js_proto
    code = core["_js_fn_key"](fn)

    def init(self, *args):
        passed = {}
        if core["_js_takes_this"](fn):
            passed["_js_this"] = self
        if code in core["_JS_OB_NT_FNS"]:
            passed["_js_new_target"] = type(self)
        result = fn(*args, **passed)
        if result is not self and core["_js_ob_is_object"](result):
            raise TypeError("crabpot: a function a class extends returning another object is outside the subset")

    def missing(self, key):
        # A property no level has: `undefined` (`this.x` is a Python attribute read).
        if key[:2] == "__" or key[:4] == "_js_":
            return _JS_OBJECT_CLASS.__getattr__(self, key)
        side = self._js_side
        prop = None if side is None else side.props.get(key)
        return _JS_UNDEFINED if prop is None else core["_js_ob_getattr"](self, prop)

    own = frozenset(members)
    members.update(
        _js_fn_base=fn, _js_proto=proto, _js_name=name, _js_own=own, _js_own_methods=own & _JS_CLS_PROTOCOL, __init__=init, __getattr__=missing
    )
    base = _JsClsFnNew(name, (_JS_OBJECT_CLASS,), members)
    for level in levels:
        side = core["_js_ob_side"](level)
        level._js_side = locked = core["_JsObClassSide"](side.order)
        locked.props = side.props
        locked.extensible = side.extensible
        core["_JS_OB_CLASS_OF"][id(level)] = type(name, (), {"_js_name": name})
    core["_JS_OB_CLASS_PROTOS"][base] = proto
    _JS_CLS_FN_BASES[fn] = (proto, base)
    return base


def _js_cls_answers_through(klass, cls):
    """Whether every class from `klass` up to `cls` is compiled (each has its `_js_own`):
    each takes `cls`'s returned object in its `super()` branch. A hand-written Python subclass does
    not, so the object stays refused for it."""
    for each in klass.__mro__:
        if each is cls:
            return True
        if "_js_own" not in each.__dict__:
            return False
    return False


def _js_cls_rebound(obj, fields):
    """A derived class's fields, defined on `obj`, the object a base constructor returned,
    which is `this` from that `super()` on (JS [[DefineOwnProperty]], in order). `fields` is `None`
    when the class needs more of `this` than its public fields (an initializer that names `this`, a
    private member, statements after `super()`): that would run on an object that is no instance of
    the class, outside the subset."""
    if fields is None:
        raise TypeError(
            "crabpot: a derived constructor that uses this after a base constructor returned another"
            " object is outside the subset"
        )
    if type(obj) is dict:
        for key, value in fields:
            if id(obj) in _JS_FROZEN:
                raise _JsTypeError(f"Cannot define property {key}, object is not extensible")
            obj[key] = value
        return
    if isinstance(obj, _JS_OBJECT_CLASS) and obj._js_side is None:
        for key, value in fields:
            _js_define_field(obj, key, value)
        return
    raise TypeError(
        "crabpot: a class field defined on an object a base constructor returned, other than a plain"
        " object or a class instance, is outside the subset"
    )


class _JsClsGet:
    """The get half of an object literal's accessor, `get k() {...}`."""

    __slots__ = ("fn",)

    def __init__(self, fn):
        self.fn = fn


class _JsClsSet:
    """The set half of an object literal's accessor, `set k(v) {...}`."""

    __slots__ = ("fn",)

    def __init__(self, fn):
        self.fn = fn


def _js_cls_obj_build(*pairs):
    """An object literal with an accessor: a `_JsObj`, each `(key, value)` in source
    order defined as PropertyDefinitionEvaluation does: a data property by CreateDataPropertyOrThrow,
    an accessor half (`_JsClsGet` / `_JsClsSet`) by DefinePropertyOrThrow of `{get | set, enumerable:
    true, configurable: true}`, which keeps the other half of an accessor already there; a
    `__proto__: v` sets the prototype (an object or `null`). A data property of a string key no
    accessor holds is stored as `_js_ob_build` stores it (the define's answer, without its checks)."""
    names = _JS_CLS_OB
    if not names:
        _js_submodule("_object")
        core = _js_submodule.__globals__
        # Resolve privately, then publish once, as in _js_write_ob_names.
        names[:] = [core[n] for n in ("_JsObDesc", "_js_ob_define", "_js_ob_key", "_js_ob_build", "_JS_OB_PROTO_KEY", "_js_ob_is_object")]
    desc_type, define, to_key, build, proto_key, is_object = names
    obj = build()
    for key, value in pairs:
        if key is proto_key:
            if value is None or is_object(value):
                obj._js_proto = value
            continue
        kind = type(value)
        if kind is not _JsClsGet and kind is not _JsClsSet:
            key = to_key(key)
            side = obj._js_side
            if type(key) is str and (side is None or key not in side.props):
                if side is not None and key not in obj:
                    side.order.append(key)
                dict.__setitem__(obj, key, value)
                continue
        desc = desc_type()
        if kind is _JsClsGet:
            desc.get = value.fn
        elif kind is _JsClsSet:
            desc.set = value.fn
        else:
            desc.value = value
            desc.writable = True
        desc.enumerable = desc.configurable = True
        define(obj, to_key(key), desc, True)
    return obj


# The `_object` names `_js_cls_obj_build` uses, read once.
_JS_CLS_OB: list = []


def _js_cls_symbol_method(name, length, what, answer):
    """A method of `Symbol.prototype`: `answer(thisSymbolValue(this))`, else V8's
    TypeError; it takes `this` (`.call`), and its text, `name` and `length` are V8's (the core's one
    table of builtin faces, `_JS_OBJECT_PROTO_FACES`)."""

    def method(*_args, _js_this=_JS_UNDEFINED):
        if type(_js_this) is not _JsSymbol:
            raise _JsTypeError(f"Symbol.prototype{what} requires that 'this' be a Symbol")
        return answer(_js_this)

    _js_this_fn(method)
    _JS_OBJECT_PROTO_FACES[method] = (name, length)
    return method


def _js_cls_symbol_proto():
    """Object model 4.1: `Symbol.prototype`, which `Symbol.prototype`
    and `Object.getPrototypeOf(symbol)` both answer: one `_JsObj` made at the first read and kept in
    the core's table of builtin prototypes, whose own properties are V8's, defined in V8's key order
    (`Reflect.ownKeys`), each non-enumerable and configurable: `constructor` (the `Symbol` value),
    `toString`, `valueOf`, the getter `description`, `[Symbol.toStringTag]` and
    `[Symbol.toPrimitive]`. Every other answer about it is `_object`'s for any `_JsObj`."""
    proto = _JS_PROTOTYPES.get("_JsSymbol")
    if type(proto) is _JsObj:
        return proto
    _js_submodule("_object")
    core = _js_submodule.__globals__
    desc_type, define = core["_JsObDesc"], core["_js_ob_define"]
    proto = core["_js_ob_build"]()
    same = _js_cls_symbol_same
    for key, value, writable in (
        ("constructor", core["_JS_OB_SYMBOL"], True),
        ("toString", _js_cls_symbol_method("toString", 0, ".toString", _js_symbol_text), True),
        ("valueOf", _js_cls_symbol_method("valueOf", 0, ".valueOf", same), True),
        ("description", _js_cls_symbol_method("get description", 0, ".description", _js_cls_symbol_text), None),
        (_JS_SYM_TO_STRING_TAG, "Symbol", False),
        (_JS_SYM_TO_PRIMITIVE, _js_cls_symbol_method("[Symbol.toPrimitive]", 1, " [ @@toPrimitive ]", same), False),
    ):
        desc = desc_type()
        if writable is None:
            desc.get = value
        else:
            desc.value = value
            desc.writable = writable
        desc.enumerable = False
        desc.configurable = True
        define(proto, key, desc, True)
    _JS_PROTOTYPES["_JsSymbol"] = proto
    return proto


def _js_cls_symbol_same(symbol):
    """`valueOf` and `[Symbol.toPrimitive]`: the symbol itself."""
    return symbol


def _js_cls_symbol_text(symbol):
    """`get description`: the symbol's description, or `undefined`."""
    return symbol.description

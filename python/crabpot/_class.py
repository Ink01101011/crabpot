# crabpot runtime submodule `_class` (J105-SY2, C06 class heritage): what a class that extends a compiled class
# needs beyond Python's own inheritance. `super.x` in an instance member is [[Get]] of `x` from the base's
# prototype on, with `this` as the receiver. A program loads this file only when one of these helpers runs.
# Every name here is also a name of the core (`__all__`).
from .runtime import (  # noqa: F401
    _JS_ERROR_CLASS,
    _JS_OBJECT_CLASS,
    _JS_UNDEFINED,
    _js_get,
)

__all__ = [
    "_js_cls_super_get",
]


def _js_cls_super_get(cls, obj, key):
    """`super.key` read in an instance member of compiled class `cls`, `obj` its `this`: the member
    `key` of the first class after `cls` (in JS, the base's prototype chain) that declares it, a
    getter run on `obj`, a method as a function value; past the compiled classes, Object.prototype's
    member (or `undefined`). `super.constructor` is the base class."""
    for klass in cls.__mro__[1:]:
        if klass is _JS_OBJECT_CLASS or klass is _JS_ERROR_CLASS:
            break
        own = klass.__dict__.get("_js_own")
        if own is None or key not in own or key not in klass.__dict__:
            continue
        member = klass.__dict__[key]
        if isinstance(member, property):
            return _JS_UNDEFINED if member.fget is None else member.fget(obj)
        if isinstance(member, (staticmethod, classmethod)):
            continue
        if hasattr(member, "__get__"):
            return member.__get__(obj, type(obj))
        return member
    if key == "constructor":
        return cls.__mro__[1]
    if issubclass(cls, _JS_ERROR_CLASS):
        # Error.prototype's own `name` and `message`; its `toString`, run on `obj`.
        if key == "name":
            return "Error"
        if key == "message":
            return ""
        if key == "toString":
            return _JS_ERROR_CLASS.toString.__get__(obj, type(obj))
    return _js_get({}, key)

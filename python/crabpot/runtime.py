# crabpot runtime support: the JavaScript semantics the generated code leans on.
# Pure standard library. Every name starts with `_js_`, `_Js` or `_JS_`, and crabpot refuses a
# TypeScript identifier with one of those prefixes, so nothing here can be shadowed by source.
import array as _js_arraylib
import base64 as _js_base64
import bisect as _js_bisect
import decimal as _js_decimal
import errno as _js_errno
import functools as _js_functools
import gc as _js_gc
import importlib as _js_importlib
import itertools as _js_itertools
import json as _js_jsonlib
import math as _js_math
import operator as _js_operator
import os as _js_os
import re as _js_re
import struct as _js_struct
import sys as _js_sys
import time as _js_time
import types as _js_types
import unicodedata as _js_unicodedata
import weakref as _js_weakref
from typing import TYPE_CHECKING as _JS_TYPE_CHECKING
from typing import Any as _JsAny  # noqa: F401 -- re-exported to the generated modules
from typing import ClassVar as _ClassVar
from typing import Final as _Final

# J105-FX2: the builtins the runtime reads at call time that a generated module's own name can
# spell (`export function map`, `sum`, `next`, `format`, ...): the generated code follows this text
# in an inlined module, so each is read through its own alias, bound here before any of it runs.
# The builtins a source name is kept off (pyfmt.rs `RUNTIME_BUILTINS`) are read directly.
_js_b_bytearray = bytearray
_js_b_bytes = bytes
_js_b_classmethod = classmethod
_js_b_filter = filter
_js_b_format = format
_js_b_GeneratorExit = GeneratorExit
_js_b_globals = globals
_js_b_hasattr = hasattr
_js_b_issubclass = issubclass
_js_b_map = map
_js_b_memoryview = memoryview
_js_b_NameError = NameError
_js_b_next = next
_js_b_open = open
_js_b_OSError = OSError
_js_b_OverflowError = OverflowError
_js_b_property = property
_js_b_RecursionError = RecursionError
_js_b_round = round
_js_b_RuntimeError = RuntimeError
_js_b_slice = slice
_js_b_staticmethod = staticmethod
_js_b_StopAsyncIteration = StopAsyncIteration
_js_b_StopIteration = StopIteration
_js_b_sum = sum
_js_b_tuple = tuple
_js_b_UnicodeEncodeError = UnicodeEncodeError
_js_b_zip = zip


# J90-P7 (#316 G4): the runtime and the generated modules compile with mypyc as they stand. Only
# mypyc reads `_mypyc_attr` (it knows the name as `mypy_extensions.mypyc_attr`); at run time that
# decorator returns the class unchanged, and so does the stand-in where `mypy_extensions` is absent.
def _js_late(fn):
    """J90-P7: the identity, as a decorator: mypyc calls a decorated function through the module's
    globals, so a shim that rebinds the name (`lib.rs`' `REBOUND`) reaches compiled callers."""
    return fn


def _js_identity(cls):
    return cls


def _js_no_mypyc_attr(*_args, **_kwargs):
    return _js_identity


try:
    from mypy_extensions import mypyc_attr as _mypyc_attr
except ImportError:
    _mypyc_attr = _js_no_mypyc_attr  # type: ignore


class _JsUndefined:
    """`undefined`: one sentinel, distinct from `None` (which is `null`)."""

    __slots__ = ()

    def __repr__(self):
        return "undefined"

    def __bool__(self) -> bool:
        return False


_JS_UNDEFINED: _Final = _JsUndefined()


def _js_is_nullish(value):
    """`value == null`: `null` and `undefined` alike, nothing else."""
    return value is None or value is _JS_UNDEFINED


_JS_HOST_AWAITABLE: _Final = (
    "crabpot: a callback answered a Python coroutine (or other awaitable) where JS expects a value "
    "or a promise: hand compiled code a JsPromise"
)


def _js_host_answer(value):
    """J105-ASX (ASR M1): the answer of a host's callback, called by compiled code: a Python
    coroutine or awaitable that is not a JsPromise stops loudly here, whatever JS does with it
    next (stores it, ignores it), instead of never running."""
    kind = type(value)
    if _js_b_hasattr(kind, "__await__") and getattr(kind, "_js_tag", None) != "Promise":
        if _js_b_hasattr(value, "close"):
            value.close()
        raise TypeError(_JS_HOST_AWAITABLE)
    return value


def _js_typeof(value):
    """`typeof value`. A Python bool is `boolean`, never `number`."""
    # J89-2: the exact types first (a `str` and a `dict` are what JSON rows hold).
    kind = type(value)
    if kind is str:
        return "string"
    if kind is dict or kind is list or kind is _JsNullProto:
        return "object"
    if value is _JS_UNDEFINED:
        return "undefined"
    if value is None:
        return "object"
    if isinstance(value, bool):
        return "boolean"
    if isinstance(value, (int, float)):
        return "number"
    if isinstance(value, str):
        return "string"
    if isinstance(value, _JsBigInt):
        return "bigint"
    if kind is _JsSymbol:
        return "symbol"
    if callable(value):
        return "function"
    return "object"


def _js_boolean(value=_JS_UNDEFINED):
    """J105-FM2b: `Boolean(value)`, ToBoolean (`_js_truthy`); no argument is `false`."""
    return _js_truthy(value)


def _js_truthy(value):
    """ToBoolean: `0`, `NaN`, `""`, `null`, `undefined`, `false` are falsy; `[]` and `{}` truthy."""
    # J90-P: the exact types first, each the answer of its branch below.
    kind = type(value)
    if kind is bool:
        return value
    if kind is str:
        return value != ""
    if kind is int:
        return value != 0
    if kind is list or kind is dict or kind is _JsNullProto:
        return True
    # J103-D7: a float, the `isinstance` branch below (NaN and both zeros falsy).
    if kind is float:
        return value == value and value != 0
    if value is None or value is _JS_UNDEFINED:
        return False
    if isinstance(value, bool):
        return value
    if isinstance(value, (int, float)):
        return value == value and value != 0
    if isinstance(value, str):
        return value != ""
    if isinstance(value, _JsBigInt):
        return value.value != 0
    return True


def _js_or(left, right):
    """`left || right`, `right` a thunk evaluated only when `left` is falsy."""
    return left if _js_truthy(left) else right()


def _js_and(left, right):
    """`left && right`, `right` a thunk evaluated only when `left` is truthy."""
    return right() if _js_truthy(left) else left


def _js_recv(o, k):
    return _js_get(o, k) if _js_is_nullish(o) else o


def _js_coalesce(left, right):
    """`left ?? right`, `right` a thunk evaluated only when `left` is null or undefined."""
    return right() if _js_is_nullish(left) else left


def _js_or_value(left, right):
    """`left || right` where `right` has no side effect, so it may be evaluated eagerly."""
    return left if _js_truthy(left) else right


def _js_and_value(left, right):
    """`left && right` where `right` has no side effect."""
    return right if _js_truthy(left) else left


def _js_coalesce_value(left, right):
    """`left ?? right` where `right` has no side effect."""
    return right if _js_is_nullish(left) else left


# J86-5: the ints a double holds exactly. A fast path below takes an int only inside this range,
# where `_js_num` would return it unchanged, so it never skips a rounding JS would do.
_JS_SAFE_MIN: _Final = -(2**53)
_JS_SAFE_MAX: _Final = 2**53


def _js_num(value):
    """A number as a JS double holds it; anything that is not a number is returned unchanged.

    An int beyond +-2^53 rounds to the nearest double (ties to even), as `Number()` would, and one
    past the double range is +-Infinity. Within +-2^53 an int is already exact and stays an int.
    J105-FX2 row 3: so is an integral float within +-2^53 (-0 stays a float), the number model's
    spelling: `_js_num(a + b)` of two numbers that sum to 1 is `1`, not `1.0`.
    """
    kind = type(value)
    if kind is int:
        if -(2**53) <= value <= 2**53:
            return value
        try:
            number = float(value)
        except _js_b_OverflowError:
            return _js_math.inf if value > 0 else -_js_math.inf
        # J105-DX3a: rounding that lands on +-2^53 exactly is within the exact range: an int.
        return int(number) if abs(number) == 9007199254740992.0 else number
    if (
        kind is float
        and value.is_integer()
        and -9007199254740992.0 <= value <= 9007199254740992.0
        and (value or _js_math.copysign(1.0, value) > 0)
    ):
        return int(value)
    return value


def _js_strict_eq(left, right):
    """`left === right`: no coercion, so `true !== 1`; numbers by value, objects by identity."""
    # J86-5 fast paths, each the answer the general path below gives for exactly these types: two
    # `str` compare by value; two plain ints inside the exact range compare by value (`_js_num`
    # would return both unchanged). `type(...) is` excludes bool and every subclass.
    kind = type(left)
    if kind is str and type(right) is str:
        return left == right
    if (
        kind is int
        and type(right) is int
        and _JS_SAFE_MIN <= left <= _JS_SAFE_MAX
        and _JS_SAFE_MIN <= right <= _JS_SAFE_MAX
    ):
        return left == right
    if isinstance(left, bool) or isinstance(right, bool):
        return isinstance(left, bool) and isinstance(right, bool) and left == right
    if isinstance(left, (int, float)) and isinstance(right, (int, float)):
        return _js_num(left) == _js_num(right)
    if isinstance(left, str) and isinstance(right, str):
        return left == right
    if isinstance(left, _JsBigInt) and isinstance(right, _JsBigInt):
        return left.value == right.value
    return left is right


def _js_is_number(value):
    # J103-D7: the exact types first, each the `isinstance` test's answer.
    kind = type(value)
    if kind is int or kind is float:
        return True
    return isinstance(value, (int, float)) and not isinstance(value, bool)


def _js_number_is_integer(value):
    """`Number.isInteger`: `3.0` is an integer, `True` is not a number at all.

    The value is first read as the double JS holds (`_js_num`), so an int past the double range
    (a 309-digit literal, which `JSON.parse` reads as Infinity) is not an integer, as in JS.
    """
    # J90-P2: a plain int a double holds exactly, the general path's answer (True) at once.
    if type(value) is int and _JS_SAFE_MIN <= value <= _JS_SAFE_MAX:
        return True
    if not _js_is_number(value):
        return False
    value = _js_num(value)
    if isinstance(value, int):
        return True
    return _js_math.isfinite(value) and value.is_integer()


def _js_is_array(value):
    """`Array.isArray`: a Python list, and only a list (J105-RF2: or a proxy of one, IsArray)."""
    if isinstance(value, _JsProxyBase):
        return value._px_is_array()
    return isinstance(value, list)


def _js_num_str(value):
    """`String(number)`: Number::toString, so `3.0` is `3`, `1e21` is `1e+21`, `1e-7` is `1e-7`."""
    value = _js_num(value)
    if isinstance(value, int):
        return str(value)
    if value != value:
        return "NaN"
    if value == _js_math.inf:
        return "Infinity"
    if value == -_js_math.inf:
        return "-Infinity"
    if value == 0:
        return "0"
    if value < 0:
        return "-" + _js_num_str(-value)
    text = repr(value)
    mantissa, _, exponent = text.partition("e")
    whole, _, fraction = mantissa.partition(".")
    raw = whole + fraction
    stripped = raw.lstrip("0")
    point = len(whole) + (int(exponent) if exponent else 0) - (len(raw) - len(stripped))
    digits = stripped.rstrip("0")
    k = len(digits)
    if k <= point <= 21:
        return digits + "0" * (point - k)
    if 0 < point <= 21:
        return digits[:point] + "." + digits[point:]
    if -6 < point <= 0:
        return "0." + "0" * (-point) + digits
    power = point - 1
    sign = "+" if power >= 0 else "-"
    head = digits if k == 1 else digits[0] + "." + digits[1:]
    return head + "e" + sign + str(abs(power))


class _JsNullProto(dict):
    """DR-TX1F1 (M3): an object with no prototype, as the `groups` of a match is: a `dict` in every
    way the subset reads one, except that ToPrimitive on it is Node's TypeError (it has neither
    `toString` nor `valueOf`)."""

    __slots__ = ()


@_mypyc_attr(native_class=False)
class _JsObj(dict):
    """J105-RF1 (docs/compiler/object-model.md 2.2-2.4): a promoted plain object. The dict holds its
    plain own properties; `_js_side` is `None` or `_object.py`'s `_JsObSide` record of the others
    (and the key order); `_js_proto` its prototype. Without a side record it is exactly a dict."""

    _js_side = None
    # `_JS_OBJECT_PROTOTYPE`, set where that is defined
    _js_proto = None


class _JsModuleNs(_JsNullProto):
    """J105-MA1: a module namespace object (`import * as ns`), keys in code-unit order. Node
    refuses every write and delete with a TypeError."""

    __slots__ = ()

    def __setitem__(self, key, value):
        raise _JsTypeError(f"Cannot assign to property '{key}' of [object Module]")

    def __delitem__(self, key):
        raise _JsTypeError(f"Cannot delete property '{key}' of [object Module]")

    def pop(self, key, *default):
        if key in self:
            self.__delitem__(key)
        return default[0] if default else None

    def update(self, *args, **kwargs):
        for key in dict(*args, **kwargs):
            self.__setitem__(key, None)

    def setdefault(self, key, value=None):
        self.__setitem__(key, value)


def _js_is_primitive(value):
    return (
        value is None
        or value is _JS_UNDEFINED
        or isinstance(value, (bool, int, float, str, _JsBigInt))
    )


def _js_own_callable(obj, name):
    """The function `obj.name` is when `obj` (a plain object or a compiled class instance) has it
    as an own member or a class method, else `None` (JS then reads `Object.prototype`'s)."""
    if type(obj) is dict or type(obj) is _JsNullProto or type(obj) is _JsObj and obj._js_side is None:
        value = obj.get(name)
    elif type(obj) is _JsObj:
        value = _js_ob_get_own_value(obj, name)
    elif name in _js_class_names(type(obj), "_js_own_methods"):
        value = getattr(obj, name)
    elif obj._js_side is not None:
        value = _js_ob_get_own_value(obj, name)
    else:
        value = obj.__dict__.get(name)
    return value if callable(value) else None


def _js_to_string(value):
    """J105-TF1X (B3): ToString: ToPrimitive with the hint `string`, then the primitive's text; a
    Symbol (one a `toString` / `valueOf` answered, or the value itself) is JS's TypeError, as a
    template literal, `+` and String.prototype's methods throw it."""
    value = _js_to_primitive(value, "string")
    if type(value) is _JsSymbol:
        raise _JsTypeError("Cannot convert a Symbol value to a string")
    return _js_str(value)


def _js_str(value):
    """`String(value)`, as a template literal stringifies a substitution."""
    if isinstance(value, str):
        return value
    # J90-PF: a plain int a double holds exactly is its own `_js_num`, so `_js_num_str` below
    # answers `str(value)`; `type(...) is` excludes bool.
    if type(value) is int and _JS_SAFE_MIN <= value <= _JS_SAFE_MAX:
        return str(value)
    if value is None:
        return "null"
    if value is _JS_UNDEFINED:
        return "undefined"
    if isinstance(value, bool):
        return "true" if value else "false"
    if isinstance(value, (int, float)):
        return _js_num_str(value)
    if isinstance(value, list):
        return _js_from_units(
            ",".join("" if _js_is_nullish(item) else _js_str(item) for item in value)
        )
    if type(value) is dict:
        # J105-RF2: a plain object first, ahead of the checks below for the kinds RF2 added.
        return _js_to_string(value)
    if isinstance(value, _JsBigInt):
        # J105-BI1: any length (`str()` refuses past 4,300 digits; `_js_int_to_radix` does not).
        return _js_int_to_radix(value.value, 10)
    if isinstance(value, _JS_OBJECT_CLASS):
        return _js_to_string(value)
    if isinstance(value, _JsMap):
        return "[object Map]"
    if isinstance(value, _JsSet):
        return "[object Set]"
    if isinstance(value, (_JsWeakMap, _JsWeakSet, _JsWeakRef)):
        # J105-RF2: `Object.prototype.toString`'s tag (7.3).
        return f"[object {type(value).__name__[3:]}]"
    if isinstance(value, dict):
        return _js_to_string(value)
    if isinstance(value, _JsProxyBase):
        return _js_str(value._px_to_primitive("string"))
    unwrap = getattr(type(value), "_js_unwrap", None)
    if unwrap is not None:
        return _js_str(unwrap(value))
    if isinstance(value, _JsRegExp):
        return _js_regexp_to_string(value)
    if isinstance(value, _JsViewBase):
        return value._js_text()
    if callable(value):
        return _js_function_source(value)
    if type(value) is _JsSymbol:
        # J105-CM1 (row B): JS's String(symbol) answers `Symbol(desc)` where a template literal and
        # `+` throw; this helper serves all three, so the conversion is refused.
        raise TypeError("crabpot: converting a Symbol to a string is outside the subset")
    raise TypeError(f"crabpot: String() of {type(value).__name__} is outside the subset")


# DR20: a function's source text comes from the sidecar the compiler wrote beside its module, read
# on the first conversion of a function of that module (`{module: {qualname: (line, text)}}`).
_JS_FN_TABLES: dict = {}
_JS_FN: _Final = _js_types.FunctionType
_JS_BOUND_METHOD: _Final = _js_types.MethodType


def _js_function_table(module):
    """The module's sidecar table, `{}` when it is missing, malformed or stale (its `source_sha256`
    is not the `# source-sha256:` header of the `.py` beside it)."""
    import os.path as ospath

    table = {}
    path = getattr(_js_sys.modules.get(module), "__file__", None)
    if type(path) is str:
        head, tail = ospath.split(path)
        base = ospath.join(head, tail.split(".")[0])
        try:
            with _js_b_open(base + ".crabpot-src.json", encoding="utf-8") as handle:
                data = _js_jsonlib.load(handle)
            with _js_b_open(base + ".py", encoding="utf-8") as handle:
                top = handle.read(2000)
            if data["crabpot_function_sources"] == 1 and (
                "\n# source-sha256: " + data["source_sha256"] + "\n" in top
            ):
                for item in data["functions"]:
                    name, line, text = item["qualname"], item["line"], item["text"]
                    # J105-FM2b: the function's JS face, where the compiler knows it.
                    face, length = item.get("name"), item.get("length")
                    if (
                        type(name) is not str
                        or type(line) is not int
                        or (text is not None and type(text) is not str)
                        or (face is not None and type(face) is not str)
                        or (length is not None and type(length) is not int)
                    ):
                        raise ValueError(name)
                    # a qualname given twice names nothing
                    table[name] = None if name in table else (line, text, face, length)
        except Exception:
            table = {}
    _JS_FN_TABLES[module] = table
    return table


def _js_function_source(f):
    # DR20.1: `String(f)` of a function or class is its sidecar text. A function the sidecar does
    # not name (a wrapper, a helper, a mypyc nested function, a stale sidecar) or a class with a
    # static `toString` or `valueOf` refuses, uncatchably.
    if type(f) is _JsBound:
        # J105-FM3 (FM1 spec 5.4): V8's text for every bound function.
        return "function () { [native code] }"
    if type(f) is _JsMethodValue:
        f = f._js_fn
    face = _JS_OBJECT_PROTO_FACES.get(f) if type(f) is _JS_FN else None
    if face is not None:
        return f"function {face[0]}() {{ [native code] }}"
    if type(f) is _JsBuiltin and f._js_label != "File":
        # J105-FM4: V8's text for a builtin function.
        return f"function {f._js_label}() {{ [native code] }}"
    if f is _JS_FUNCTION_PROTOTYPE:
        # J105-RF2 (5.5): `Function.prototype` is a builtin function with no name.
        return "function () { [native code] }"
    entry = _js_function_entry(f)
    if entry is not None and entry[1] is not None:
        return entry[1]
    raise TypeError(_JS_FN_REFUSAL)


def _js_function_entry(f):
    # The sidecar entry `(line, text, name, length)` of a function or class (`None` when the
    # sidecar does not name it, or a class has a static `toString` or `valueOf`).
    name = getattr(f, "__qualname__", None)
    if name is None:
        name = getattr(_js_code(f), "co_qualname", None)
    module = getattr(f, "__module__", None)
    if type(name) is str and type(module) is str and not isinstance(f, _JS_BOUND_METHOD):
        table = _JS_FN_TABLES.get(module)
        entry = (_js_function_table(module) if table is None else table).get(name)
        if entry is not None:
            if isinstance(f, type):
                for base in f.__mro__:
                    for key in ("toString", "valueOf"):
                        if isinstance(base.__dict__.get(key), _js_b_staticmethod):
                            raise TypeError(_JS_FN_REFUSAL)
                want = getattr(f, "__firstlineno__", None)
            else:
                want = getattr(_js_code(f), "co_firstlineno", None)
            if want is None or want == entry[0]:
                return entry
    return None


def _js_function_face(f, key):
    # J105-FM2b (FM1 spec 2.2): `f.name` / `f.length` of a function the compiler wrote, from its
    # sidecar entry (the compiler's NamedEvaluation name and syntactic length); any other callable
    # keeps the loud stop.
    if type(f) is _JsBound or type(f) is _JsMethodValue or type(f) is _JsBuiltin or type(f) is _JsAdoptFn:
        return f._js_face(key)
    face = _JS_OBJECT_PROTO_FACES.get(f) if type(f) is _JS_FN else None
    if face is not None:
        return face[0] if key == "name" else face[1]
    if key == "name" and isinstance(f, type) and _js_b_issubclass(f, _JS_OBJECT_CLASS):
        # J105-FM3: a compiled class's `name` (its `length` stays loud: `__init__` keeps none).
        name = f.__dict__.get("_js_name")
        if isinstance(name, str):
            return name
    entry = None if isinstance(f, type) else _js_function_entry(f)
    value = None if entry is None else entry[2] if key == "name" else entry[3]
    if value is None:
        # J105-AS1: a runtime function object that knows its own face (a promise's resolve).
        face = getattr(type(f), "_js_face", None)
        if face is not None and not isinstance(f, type):
            return face(f, key)
        raise TypeError(f"crabpot: reading {key!r} of a function is outside the subset")
    return value


_JS_FN_REFUSAL: _Final = (
    "crabpot: String() of a function whose source text is not known is outside the subset"
)


def _js_add(left, right):
    """`left + right`: string concatenation when either side is a string, else numeric addition."""
    # J86-5: two plain ints inside the exact range add exactly; `_js_num` rounds the sum as the
    # general path does.
    if (
        type(left) is int
        and type(right) is int
        and _JS_SAFE_MIN <= left <= _JS_SAFE_MAX
        and _JS_SAFE_MIN <= right <= _JS_SAFE_MAX
    ):
        return _js_num(left + right)
    # J89-2: two floats are two doubles; their IEEE sum is the general path's `_js_num(l + r)`.
    if type(left) is float and type(right) is float:
        return left + right
    if type(left) is str and type(right) is str:
        # J105-RFX (RFR M2): each its own ToPrimitive and ToString.
        return _js_cat(left, right)
    # J103-D7: two BigInts are their own ToNumeric; their sum is the last branch's.
    if type(left) is _JsBigInt and type(right) is _JsBigInt:
        return _JsBigInt(left.value + right.value)
    left = _js_to_primitive(left, "default")
    right = _js_to_primitive(right, "default")
    if isinstance(left, str) or isinstance(right, str):
        if type(left) is _JsSymbol or type(right) is _JsSymbol:
            # J105-TF1X (B3): ToString of a Symbol primitive (a `toString` may answer one).
            raise _JsTypeError("Cannot convert a Symbol value to a string")
        return _js_cat(_js_str(left), _js_str(right))
    if _js_is_number(left) and _js_is_number(right):
        return _js_num(_js_num(left) + _js_num(right))
    if isinstance(left, _JsBigInt) or isinstance(right, _JsBigInt):
        a, b = _js_bigint_operands(left, right)
        return _JsBigInt(a + b)
    # DR-T13: neither side is a string or a BigInt: both primitives (a boolean, `null`,
    # `undefined`, a number) go through ToNumber, so `1 + true` is 2 and `1 + undefined` NaN.
    return _js_num(_js_num(_js_to_number(left)) + _js_num(_js_to_number(right)))


# StrWhiteSpaceChar: WhiteSpace and LineTerminator, what ToNumber trims off a string.
_JS_WHITESPACE: _Final = (
    "\t\n\v\f\r \u00a0\u1680\u2000\u2001\u2002\u2003\u2004\u2005\u2006\u2007\u2008\u2009\u200a"
    "\u2028\u2029\u202f\u205f\u3000\ufeff"
)
_JS_DECIMAL: _Final = _js_re.compile(
    r"[+-]?(?:Infinity|(?:[0-9]+\.?[0-9]*|\.[0-9]+)(?:[eE][+-]?[0-9]+)?)\Z", _js_re.ASCII
)
_JS_RADIX: _Final = _js_re.compile(r"0(?:[xX][0-9a-fA-F]+|[oO][0-7]+|[bB][01]+)\Z", _js_re.ASCII)


def _js_to_number(value):
    """ToNumber, for a value already through ToPrimitive (`_js_to_primitive`)."""
    if _js_is_number(value):
        return _js_num(value)
    if isinstance(value, _JsBigInt):
        # J103-UX2 (e3): ToNumber of a BigInt throws (ECMA-262 7.1.4), as `+x` does.
        raise _JsTypeError("Cannot convert a BigInt value to a number")
    if value is _JS_UNDEFINED:
        return _js_math.nan
    if type(value) is _JsSymbol:
        # J105-RF1 (4.1): ToNumber of a symbol throws (one a `valueOf` / `toString` answered, too).
        raise _JsTypeError("Cannot convert a Symbol value to a number")
    if value is None:
        return 0
    if isinstance(value, bool):
        return int(value)
    text = value.strip(_JS_WHITESPACE)
    if text == "":
        return 0
    if _JS_RADIX.match(text):
        return _js_num(int(text[2:], {"x": 16, "o": 8, "b": 2}[text[1].lower()]))
    if _JS_DECIMAL.match(text):
        if text.lstrip("+-") == "Infinity":
            return -_js_math.inf if text[0] == "-" else _js_math.inf
        return float(text)
    return _js_math.nan


def _js_to_primitive(value, hint="number"):
    # ToPrimitive in the subset. A plain object or a compiled class instance is
    # OrdinaryToPrimitive: `valueOf` then `toString` (hint `number` or `default`), `toString` then
    # `valueOf` (hint `string`); a method that is not a function (an own member shadows
    # `Object.prototype`) or answers an object is skipped, and a primitive answer is the result
    # as it is (DR-T13F1). With no own `toString` it is `Object.prototype`'s, `[object Object]`;
    # with neither method answering a primitive, JS's TypeError. An array, Map or Set is its
    # `String()`; the `groups` of a match has neither method, a TypeError. J105-TF1X (B3): a Symbol
    # is a primitive here, as in ECMA-262 (a Symbol is its own ToPrimitive, and a `toString` /
    # `valueOf` answering one is the result); each caller converts it with its own error
    # (`_js_to_number`, `_js_to_string`, a property key).
    if _js_is_primitive(value) or type(value) is _JsSymbol:
        return value
    kind = type(value)
    if kind is dict or kind is not _JsObj and kind is not _JsNullProto and isinstance(value, dict):
        # J105-RFX (RFR M2): a plain object, its own members read inline (`_js_own_callable`);
        # a `dict` subclass is one, a module namespace inherits no `toString`.
        for name in ("toString", "valueOf") if hint == "string" else ("valueOf", "toString"):
            method = value.get(name)
            if method is None or not callable(method):
                if name == "toString" and name not in value and kind is not _JsModuleNs:
                    return "[object Object]"
                continue
            result = _js_call_this(method, value, ())
            if _js_is_primitive(result) or type(result) is _JsSymbol:
                return result
        raise _JsTypeError("Cannot convert object to primitive value")
    if kind is _JsObj or kind is _JsNullProto or isinstance(value, _JS_OBJECT_CLASS):
        if kind is not _JsNullProto and (value._js_side is not None or kind is _JsObj and value._js_proto is not _JS_OBJECT_PROTOTYPE and value._js_proto is not None):
            # J105-RF1 (4.3, o26): own @@toPrimitive / @@toStringTag; J105-PM: inherited ones.
            return _js_ob_to_primitive(value, hint)
        for name in ("toString", "valueOf") if hint == "string" else ("valueOf", "toString"):
            method = _js_own_callable(value, name)
            if method is None:
                if name == "toString" and kind is not _JsNullProto and not _js_has_own_member(value, name):
                    if kind is _JsObj and value._js_proto is None:
                        # J105-RF2 (5.4): no inherited `toString` either.
                        continue
                    return "[object Object]"
                continue
            result = _js_call_this(method, value, ())
            if _js_is_primitive(result) or type(result) is _JsSymbol:
                return result
        raise _JsTypeError("Cannot convert object to primitive value")
    if isinstance(value, _JsProxyBase):
        # J105-RF2 (7.1): ToPrimitive through the proxy's [[Get]].
        return value._px_to_primitive(hint)
    unwrap = getattr(type(value), "_js_unwrap", None)
    if unwrap is not None:
        # J105-RF2 (5.6): `Object(primitive)`'s wrapper is its primitive.
        return unwrap(value)
    if hint == "number" and isinstance(value, _JsTimeBase):
        # J105-DT1: a Date's @@toPrimitive: the number hint is `valueOf`, the default and string hints `toString`.
        return value._js_time()
    if isinstance(value, _JsViewBase):
        # J105-AS2: a Timeout's / Immediate's @@toPrimitive answers its id for every hint.
        primitive = getattr(value, "_js_primitive", None)
        if primitive is not None:
            return primitive(hint)
    if hint != "string" and callable(value):
        # job105: a function's own `valueOf`, a class's static one. (Its own `toString` or @@toPrimitive stops when assigned.)
        method = None
        if isinstance(value, type):
            method = _js_class_get(value, "valueOf")
        elif _js_is_fn(value) or type(value) is _JsBound:  # no builtin holds own members
            method = _js_helper("_js_ob_fn_get")(value, "valueOf")
        if callable(method):
            result = _js_call_this(method, value, ())
            if _js_is_primitive(result) or type(result) is _JsSymbol:
                return result
    return _js_str(value)


def _js_has_own_member(obj, name):
    """Whether a plain object or compiled class instance has `name` as its own member or a class
    method (a non-function one shadows `Object.prototype`'s)."""
    if type(obj) is dict:
        return name in obj
    if type(obj) is not _JsObj and name in _js_class_names(type(obj), "_js_own_methods"):
        return True
    if obj._js_side is not None:
        return _js_ob_has_own(obj, name)
    return name in (obj if type(obj) is _JsObj else obj.__dict__)


def _js_less(left, right, swapped=False):
    """IsLessThan(left, right): True, False, or None for JS `undefined` (a NaN operand).
    `swapped`: `left` is the source's RIGHT operand (`a > b` and `a <= b` ask `b < a`).

    Two strings compare by UTF-16 code unit, as JS does; Python's `<` compares code points, which
    orders an astral character (one surrogate pair) after U+E000..U+FFFF instead of before it.
    Anything else is compared as numbers after ToNumber, so `"10" < 9` is false and `null < 1` true.
    """
    # J86-5: two plain ints inside the exact range are their own ToNumber, never NaN.
    if (
        type(left) is int
        and type(right) is int
        and _JS_SAFE_MIN <= left <= _JS_SAFE_MAX
        and _JS_SAFE_MIN <= right <= _JS_SAFE_MAX
    ):
        return left < right
    # J103-D7: a float against a float or a safe int, either order: each is its own ToNumber (a
    # safe int is an exact double, and Python compares an int with a float exactly), so the answer
    # is the last lines' (None when either is NaN).
    kind_l, kind_r = type(left), type(right)
    if (kind_l is float or kind_l is int and _JS_SAFE_MIN <= left <= _JS_SAFE_MAX) and (
        kind_r is float or kind_r is int and _JS_SAFE_MIN <= right <= _JS_SAFE_MAX
    ):
        if left != left or right != right:
            return None
        return left < right
    source_left, source_right = left, right
    if swapped:
        # The source's left operand is converted first.
        right = _js_to_primitive(right)
        left = _js_to_primitive(left)
    else:
        left, right = _js_to_primitive(left), _js_to_primitive(right)
    if isinstance(left, str) and isinstance(right, str):
        if left.isascii() and right.isascii():
            return left < right
        return _js_utf16(left) < _js_utf16(right)
    if isinstance(left, _JsBigInt) or isinstance(right, _JsBigInt):
        # J105-BIX (B1): V8 v26.13.0, not the spec: when the source's RIGHT operand is an object
        # whose primitive is a string and the left one's primitive is a BigInt, the string is read
        # with ToNumber (`1n < ["1.5"]` is true, `1n < "1.5"` false; docs/compiler/bigint.md).
        if swapped:
            if type(left) is str and type(right) is _JsBigInt and not _js_is_primitive(source_left):
                left = _js_to_number(left)
        elif type(right) is str and type(left) is _JsBigInt and not _js_is_primitive(source_right):
            right = _js_to_number(right)
        return _js_bigint_less(left, right)
    left, right = _js_to_number(left), _js_to_number(right)
    if left != left or right != right:
        return None
    return left < right


def _js_lt(left, right):
    """`left < right`."""
    # J86-5: `_js_less`'s exact-int fast path, taken here to save the call.
    if (
        type(left) is int
        and type(right) is int
        and _JS_SAFE_MIN <= left <= _JS_SAFE_MAX
        and _JS_SAFE_MIN <= right <= _JS_SAFE_MAX
    ):
        return left < right
    return _js_less(left, right) is True


def _js_gt(left, right):
    """`left > right`."""
    # J86-5: `_js_less`'s exact-int fast path, taken here to save the call.
    if (
        type(left) is int
        and type(right) is int
        and _JS_SAFE_MIN <= left <= _JS_SAFE_MAX
        and _JS_SAFE_MIN <= right <= _JS_SAFE_MAX
    ):
        return left > right
    return _js_less(right, left, True) is True


def _js_le(left, right):
    """`left <= right`: false when `right < left` or either side is NaN."""
    # J86-5: `_js_less`'s exact-int fast path, taken here to save the call.
    if (
        type(left) is int
        and type(right) is int
        and _JS_SAFE_MIN <= left <= _JS_SAFE_MAX
        and _JS_SAFE_MIN <= right <= _JS_SAFE_MAX
    ):
        return left <= right
    return _js_less(right, left, True) is False


def _js_ge(left, right):
    """`left >= right`: false when `left < right` or either side is NaN."""
    # J86-5: `_js_less`'s exact-int fast path, taken here to save the call.
    if (
        type(left) is int
        and type(right) is int
        and _JS_SAFE_MIN <= left <= _JS_SAFE_MAX
        and _JS_SAFE_MIN <= right <= _JS_SAFE_MAX
    ):
        return left >= right
    # J103-D7: a float against a float or a safe int, either order: `_js_less`'s J103-D7 branch
    # inline (NaN on either side is false).
    kind_l, kind_r = type(left), type(right)
    if (kind_l is float or kind_l is int and _JS_SAFE_MIN <= left <= _JS_SAFE_MAX) and (
        kind_r is float or kind_r is int and _JS_SAFE_MIN <= right <= _JS_SAFE_MAX
    ):
        return left >= right
    return _js_less(left, right) is False


def _js_index_key(key):
    """An array index from a property key, or None when the key is not one."""
    if isinstance(key, bool):
        return None
    if isinstance(key, int):
        return key
    if isinstance(key, float) and key.is_integer():
        return int(key)
    if isinstance(key, str) and key.isascii() and key.isdigit() and (key == "0" or key[0] != "0"):
        return int(key)
    if type(key) is _JsBigInt and key.value >= 0:
        # J105-BIX (M1): ToPropertyKey of a BigInt is its decimal text, canonical, so a
        # non-negative one is an index (`-0n` is `0n`); a negative one names no element.
        return key.value
    return None


def _js_get(obj, key):
    # `obj[key]` / `obj.key`: missing keys read as `undefined`; nullish receivers throw.
    # J90-P: a plain object (`dict`) read by a `str` key, the general path's dict branch for
    # exactly that pair of types, ahead of every other test.
    if type(obj) is dict and type(key) is str:
        value = obj.get(key, _JS_UNDEFINED)
        if value is _JS_UNDEFINED and key in _JS_OBJECT_PROTO_NAMES and key not in obj:
            if key == "constructor":
                # J105-FMX (gate: minimist `typeof obj[key] === 'function'`): a plain object's
                # inherited constructor is the `Object` builtin value (FM4).
                return _JS_V_OBJECT
            return _js_inherited_read(key)
        return value
    # J86-5: an index into a string or an array by a plain int, the general path's answer for
    # exactly that pair of types (`_js_index_key` returns such an int as itself).
    if type(key) is int:
        if type(obj) is str:
            units = obj if obj.isascii() else _js_code_units(obj)
            return units[key] if 0 <= key < len(units) else _JS_UNDEFINED
        if isinstance(obj, list):
            return obj[key] if 0 <= key < len(obj) else _JS_UNDEFINED
    if isinstance(obj, dict):
        # J105-RF1 (2.4): a side record, or a symbol key (no `dict` holds one); J105-PM: a chain.
        if type(obj) is _JsObj and (obj._js_side is not None or obj._js_proto is not _JS_OBJECT_PROTOTYPE):
            return _js_ob_get(obj, key, obj)
        if not isinstance(key, str):
            if type(key) is _JsSymbol:
                # A namespace's @@toStringTag (J105-RFX, mo1 r2_tag).
                return "Module" if key is _JS_SYM_TO_STRING_TAG and type(obj) is _JsModuleNs else _JS_UNDEFINED
            if type(key) is not int and type(key) is not float:
                # J105-G1RT3: an object's ToPropertyKey may be a symbol.
                return _js_get(obj, _js_helper("_js_ob_key")(key))
            key = _js_str(key)
        value = obj.get(key, _JS_UNDEFINED)
        if value is _JS_UNDEFINED and key in _JS_OBJECT_PROTO_NAMES and key not in obj:
            # J105-RF2 (5.4): a null-prototype object inherits nothing.
            if isinstance(obj, _JsNullProto) or (type(obj) is _JsObj and obj._js_proto is None):
                return _JS_UNDEFINED
            if key == "constructor":
                # J105-FMX (gate: minimist `typeof obj[key] === 'function'`): a plain object's
                # inherited constructor is the `Object` builtin value (FM4).
                return _JS_V_OBJECT
            return _js_inherited_read(key)
        return value
    if isinstance(obj, str):
        if key == "length" and isinstance(key, str):
            return _js_len(obj)
        if type(key) is _JsSymbol:
            return _js_get_symbol(obj, key)
        index = _js_index_key(key)
        if index is None:
            if type(key) is not str:
                return _js_get(obj, _js_helper("_js_ob_key")(key))
            if key in _JS_STRING_METHODS:
                raise _js_method_value(key)
            return _JS_UNDEFINED
        # J86: a string is indexed by UTF-16 code unit, so an astral character reads as its lead
        # or trail surrogate, as in JS.
        units = _js_code_units(obj)
        return units[index] if 0 <= index < len(units) else _JS_UNDEFINED
    if isinstance(obj, list):
        if key == "length" and isinstance(key, str):
            return _js_len(obj)
        if type(key) is _JsSymbol:
            return _js_get_symbol(obj, key)
        index = _js_index_key(key)
        if index is not None and 0 <= index < len(obj):
            return obj[index]
        if index is None and type(key) is not str:
            return _js_get(obj, _js_helper("_js_ob_key")(key))
        if key in ("index", "input") and isinstance(obj, _JS_MATCH_ARRAY_CLASS):
            return getattr(obj, key)
        if key in ("groups", "indices") and isinstance(obj, _JS_MATCH_ARRAY_CLASS):
            return getattr(obj, key, _JS_UNDEFINED)
        if key in _JS_ARRAY_METHODS:
            return _js_helper("_js_member_array_method")(key)
        return _js_xp_props(obj).get(_js_str(key), _JS_UNDEFINED) if _JS_ARRAY_PROPS else _JS_UNDEFINED
    if type(key) is _JsSymbol:
        # J105-RF1: a symbol key (a string's or an array's: in its branch above).
        return _js_get_symbol(obj, key)
    if isinstance(obj, _JsProxyBase):
        # J105-RF2 (7.1): a proxy's [[Get]], its receiver the proxy.
        return obj._px_get(key, obj)
    if obj is None or obj is _JS_UNDEFINED:
        if type(key) is not str and not _js_is_primitive(key):
            raise _js_helper("_js_member_null")(obj, key)
        raise _JsTypeError(f"Cannot read properties of {_js_str(obj)} (reading '{_js_str(key)}')")
    if isinstance(obj, _JsRegExp):
        return _js_regexp_get(obj, key)
    if isinstance(obj, _JsLiveIter):
        if key == "next":
            return obj._js_next
        what = ".length" if key == "length" else "[i]" if type(key) is int else repr(key)
        raise TypeError(f"crabpot: {what} of an iterator is outside the subset")
    if isinstance(obj, _JS_BYTES):
        # J88-2: a Buffer (`bytes`, `bytearray` or a `memoryview` sharing one): `length` and an
        # index in range are the byte; anything else is outside the subset.
        if key == "length":
            return len(obj)
        index = _js_index_key(key)
        if index is not None:
            return obj[index] if 0 <= index < len(obj) else _JS_UNDEFINED
        raise TypeError(f"crabpot: reading {key!r} of a Buffer is outside the subset")
    if isinstance(obj, _JsViewBase):
        # J105-VR3: an ArrayBuffer, a typed array, a DataView or `crypto` (`_binary`) answers itself.
        return obj._js_read(key)
    if obj is _JS_GLOBAL_THIS and (key in _JS_GLOBAL_THIS_KEYS or _js_global_own(obj, key)):
        # J105-VR3, J105-NGX (NGR m4): the very objects the globals name (a submodule loads here).
        name = _JS_GLOBAL_THIS_KEYS.get(key)
        if name is None:
            return _JS_UNDEFINED
        if type(name) is _js_b_tuple:
            return name[0]
        return _JS_GLOBAL_THIS if name == "_JS_GLOBAL_THIS" else _js_helper(name)
    if isinstance(obj, BaseException) and not isinstance(obj, _JS_OBJECT_CLASS):
        # J88-2: a Python exception a `catch` holds (an adapter's OSError, the runtime's JS-worded
        # TypeError) or a hand-written caller passed. Its `code` is what JS reads: an fs error's is
        # libuv's errno name, the C errno's name CPython records in `errno.errorcode`; any other
        # has none. Every other property (`message`, `errno`, `path`) is spelled differently by
        # Node and CPython, so reading one is outside the subset.
        if key == "code":
            errno = getattr(obj, "errno", None) if isinstance(obj, _js_b_OSError) else None
            name = _js_errno.errorcode.get(errno) if isinstance(errno, int) else None
            return _JS_UNDEFINED if name is None else name
        raise TypeError(
            f"crabpot: reading {_js_str(key)!r} of a Python exception is outside the subset"
        )
    if isinstance(obj, (_JsMap, _JsSet)) and key == "size":
        return len(obj)
    if isinstance(obj, _JS_OBJECT_CLASS):
        if obj._js_side is not None:
            return _js_ob_get(obj, key, obj)
        return _js_object_get(obj, key) if isinstance(key, str) else _js_get(obj, _js_helper("_js_ob_key")(key))
    if type(obj) is _JsBuiltin:
        # J105-FM4 (FM1 spec 7.1): a builtin read as a value answers its face and its statics.
        return obj._js_read(key)
    if obj is _JS_OBJECT_PROTOTYPE and key in _JS_OBJECT_PROTO_NAMES:
        # J105-RF2 (5.5): its methods; its `constructor` FM4's `Object` value.
        if key == "constructor":
            return _JS_V_OBJECT
        return _js_inherited_read(key)
    if type(obj) is _JsPrototype and obj is not _JS_OBJECT_PROTOTYPE:
        # J105-G1X (G1R M1): a builtin's prototype stand-in (`Object.getPrototypeOf([])`) reads as
        # `Array.prototype.<key>` does, or stops loudly (`_rare.py`).
        _js_submodule("_rare")
        return _js_member_stand_in(obj, key)
    if obj is _JS_FUNCTION_PROTOTYPE and key == "toString":
        # J105-RF2 (7.2): `Function.prototype.toString` read off the prototype value.
        _js_submodule("_object")
        return _js_ob_fn_proto_tostring
    if isinstance(obj, type) and _js_b_issubclass(obj, _JS_OBJECT_CLASS) and isinstance(key, str):
        # J105-CM1 (row A), J105-SYX (B4): `C.X` of a compiled class (`_js_class_get`).
        found = _js_class_get(obj, key)
        if found is not _JS_ABSENT:
            return found
    if isinstance(obj, type) and _js_b_issubclass(obj, _JsViewBase):
        # J105-BYX (BYR B2): a `_binary` class read as a value (`Buffer.poolSize`, `B.from`), here
        # past every branch an instance takes, so no instance read pays for it.
        return obj._js_static_read(key)
    if key == "constructor" and isinstance(obj, type) and _js_b_issubclass(obj, _JS_OBJECT_CLASS):
        # J105-FMX: a compiled class's `constructor` (it declares no static one) is `Function`.
        return _JS_BUILTIN_VALUES["Function"]
    if key == "prototype" and isinstance(obj, type) and _js_b_issubclass(obj, _JS_OBJECT_CLASS) or (type(obj) is _JS_FN or _js_is_fn(obj)) and (key == "prototype" or obj in _JS_FN_PROPS) or type(obj) is _JsBound and obj in _JS_FN_PROPS:
        # J105-PM: a function's or class's own properties (6.2, 6.7)
        _js_submodule("_object")
        value = _js_ob_fn_get(obj, key)
        if value is not _JS_OB_MISSING:
            return value
    reader = getattr(type(obj), "_js_read", None)
    if reader is not None:
        # J105-RF1: a runtime value that answers its own members (`Symbol` read as a value).
        return reader(obj, key)
    if isinstance(key, str) and key in _js_methods_of(obj):
        if key == "constructor":
            return _js_constructor_of(obj)
        raise _js_method_value(key)
    if isinstance(key, str):
        # J103-UX (review F4): a property JS answers on a function (`name`, `length`) or a regular
        # expression (`source`, `flags`, `global`, ...) has no faithful Python reading (a lowered
        # name, a translated pattern; `g` lives in the call), so the read is refused, not
        # `undefined`. Any other key is `undefined` on both runtimes.
        if isinstance(obj, _JsRegExp):
            if key in _JS_REGEXP_PROPS:
                raise TypeError(
                    f"crabpot: reading {key!r} of a regular expression is outside the subset"
                )
        elif callable(obj) and key in _JS_FUNCTION_PROPS:
            if key == "name" or key == "length":
                return _js_function_face(obj, key)
            raise TypeError(f"crabpot: reading {key!r} of a function is outside the subset")
    if type(obj) is _JsSymbol:
        # J105-CM1 (row B): a symbol's `description`; its methods read as values are refused.
        if key == "description":
            return obj.description
        if key in _JS_OBJECT_PROTO_NAMES or key == "toString":
            raise _js_method_value(key)
        proto = _JS_PROTOTYPES.get("_JsSymbol")
        if type(proto) is not _JsObj:
            # J105-G1CY (G1CR B2): else a made Symbol.prototype answers, `this` the symbol
            return _JS_UNDEFINED
        return _js_ob_chain_get(proto, key, obj)
    if not _js_is_subset_leaf(obj):
        # J103-U1: a hand-written Python object (a dataclass, a plain instance) that crossed into
        # compiled code unconverted. JS would read its property; answering `undefined` here would
        # mis-answer silently, so the read is refused (SUBSET.md *Values*: the crossing rule).
        raise _js_python_object(obj, f"reading {_js_str(key)!r} of")
    return _JS_UNDEFINED


_JS_FUNCTION_PROPS: _Final = frozenset(
    {"name", "length", "prototype", "caller", "arguments", "call", "apply", "bind"}
)
_JS_REGEXP_PROPS: _Final = frozenset(
    {
        "source",
        "flags",
        "global",
        "ignoreCase",
        "multiline",
        "sticky",
        "unicode",
        "unicodeSets",
        "dotAll",
        "hasIndices",
        "lastIndex",
    }
)


def _js_set(obj, key, value):
    """`obj[key] = value` used as a value (J105-OP2): `_js_put`, answering the value assigned (never
    a re-read of the property)."""
    _js_put(obj, key, value)
    return value


def _js_put_error(obj, key):
    """J105-OPX: the TypeError a write `obj[key] = value` throws in strict code where `obj` is
    `null`, `undefined`, a primitive or a `Map` / `Set` (writing `size`), with Node's sentence; `None`
    for any other receiver (the write is then outside the subset)."""
    if obj is None or obj is _JS_UNDEFINED:
        return _JsTypeError(f"Cannot set properties of {_js_str(obj)} (setting '{_js_str(key)}')")
    if isinstance(obj, (_JsMap, _JsSet)):
        if key == "size" and type(key) is str:
            return _JsTypeError(
                f"Cannot set property size of #<{'Map' if isinstance(obj, _JsMap) else 'Set'}> which has only a getter"
            )
        return None
    if isinstance(obj, str):
        name = _js_str(key)
        index = _js_index_key(key)
        own = name == "length" or (
            index is not None and _js_str(index) == name and 0 <= index < _js_len(obj)
        )
        if own:
            return _JsTypeError(f"Cannot assign to read only property '{name}' of string '{obj}'")
        return _JsTypeError(f"Cannot create property '{name}' on string '{obj}'")
    if isinstance(obj, bool):
        kind = "boolean"
    elif isinstance(obj, (int, float)):
        kind = "number"
    elif isinstance(obj, _JsBigInt):
        kind = "bigint"
    else:
        return None
    return _JsTypeError(f"Cannot create property '{_js_str(key)}' on {kind} '{_js_str(obj)}'")


def _js_put(obj, key, value):
    """`obj.key = value` on a plain object. J89-2: `xs[i] = value` on an array, `i` an index
    within it or exactly its length (an append); one past the end would leave a hole, and any
    other key on an array is a property, both outside the subset."""
    if _JS_FROZEN and (type(obj) is list or isinstance(obj, (dict, list))):
        _js_frozen_write(obj, key)
    if type(obj) is dict and type(key) is str:
        # J105-RF1: a plain object's string key, first (what the checks below end in for it).
        if key == "__proto__":
            raise TypeError("crabpot: assigning __proto__ is outside the subset")
        obj[key] = value
        return
    if type(obj) is _JsRegExp:
        _js_regexp_put(obj, key, value)
        return
    if type(obj) is list:
        if type(key) is int and 0 <= key < len(obj):
            obj[key] = value
            return
        if key == "length" and type(key) is str:
            _js_set_length(obj, value)
            return
        index = _js_index_key(key)
        canonical = index is not None and _js_str(index) == _js_str(key)
        if canonical and -1 < index < 2**32 - 1:
            if index < len(obj):
                obj[index] = value
                return
            if index == len(obj):
                obj.append(value)
                return
        _js_submodule("_rare")
        _js_xp_put(obj, key, value)
        return
    if type(obj) is _JS_HOLEY_CLASS:
        _js_put_holey(obj, key, value)
        return
    if isinstance(obj, _JsViewBase) and type(key) is not _JsSymbol:
        # J105-VR3: an element of a typed array (converted as JS converts it); any other key of a
        # `_binary` value is refused by the value itself.
        obj._js_write(key, value)
        return
    if type(key) is _JsSymbol or (
        type(obj) is not dict
        and (type(obj) is _JsObj or isinstance(obj, _JS_OBJECT_CLASS))
        and (
            obj._js_side is not None
            or type(obj) is _JsObj
            and (obj._js_proto is not _JS_OBJECT_PROTOTYPE or key == "__proto__")
        )
    ):
        # J105-RF1 (2.4, 4.2): a side record's [[Set]], or a symbol key anywhere.
        if isinstance(obj, _JsProxyBase):
            # a falsish answer throws (RFR B5)
            obj._px_set(key, value, obj, True)
            return
        _js_submodule("_object")
        _js_ob_put(obj, key, value)
        return
    if not isinstance(key, str):
        if type(key) is not int and type(key) is not float:
            if (obj is None or obj is _JS_UNDEFINED) and not _js_is_primitive(key):
                raise _js_helper("_js_member_null")(obj, key, "set", "setting")
            return _js_put(obj, _js_helper("_js_ob_key")(key), value)
        key = _js_str(key)
    if isinstance(obj, _JS_OBJECT_CLASS):
        if key in _JS_OBJECT_PROTO_NAMES or key[:1] == "_" and key not in _js_class_names(type(obj), "_js_own"):
            return _js_helper("_js_member_put")(obj, key, value)
        # J105-CMX (B3): found in the class dicts without running a descriptor: `getattr` ran a
        # static getter of the same name, which JS never calls here.
        # `next` through its alias: an inlined runtime shares a module's globals (J105-FX2).
        accessor = _js_b_next(
            (k.__dict__[key] for k in type(obj).__mro__ if key in k.__dict__), None
        )
        if type(accessor) is _js_b_property and accessor.fset is None:
            # A getter-only accessor: Node's strict-mode TypeError, not Python's AttributeError.
            raise _js_getter_only(obj, key)
        setattr(obj, key, value)
        return
    if not isinstance(obj, dict):
        if isinstance(obj, _JsProxyBase):
            # J105-RF2 (7.1): a proxy's [[Set]], after the objects' paths.
            # a falsish answer throws (RFR B5)
            obj._px_set(key, value, obj, True)
            return
        if isinstance(obj, type) and _js_b_issubclass(obj, _JS_OBJECT_CLASS):
            # J105-SY1 (row 2) / J105-SYX (B4, M1): a property of a compiled class (past the dict
            # test, so a plain object's write pays nothing for it). The class's own static field,
            # the common write, is set here; anything else through `_js_class_put`.
            slot = "_js_s_" + key
            member = obj.__dict__.get(slot, _JS_ABSENT)
            if member is _JS_ABSENT or type(member) is _js_static_accessor:
                _js_class_put(obj, key, value)
            else:
                setattr(obj, slot, value)
            return
        if _js_global_own(obj, key):
            _JS_GLOBAL_THIS_KEYS[key] = (value,)
            return
        error = _js_put_error(obj, key)
        if error is not None:
            raise error
        if callable(obj) and not isinstance(obj, type):
            # J105-PM (6.7)
            _js_submodule("_object")
            return _js_ob_fn_put(obj, key, value)
        raise TypeError("crabpot: property assignment on a non-object is outside the subset")
    if key == "__proto__" and not (
        isinstance(obj, _JsNullProto) or (type(obj) is _JsObj and obj._js_proto is None)
    ):
        # `o.__proto__ = v` sets the prototype in JS; a null-prototype object's is an own key (o35).
        raise TypeError("crabpot: assigning __proto__ is outside the subset")
    obj[key] = value


# ADLC B3 (#27): the most a hole array may grow to through `length` (V8 allows 2**32 - 1; filling
# that many slots would exhaust memory, so past this the write is outside the subset).
_JS_HOLE_GROWTH_MAX: _Final = 2**24


def _js_define_data(obj, key, value):
    """J105-RF1 (2.3): `Object.defineProperty`, default descriptor (`_object.py`)."""
    if "_object" not in _JS_LOADED:
        _js_submodule("_object")
    return _js_ob_define_data(obj, key, value)


def _js_set_length(obj, value):
    """ADLC B3 (#27), X5: `xs.length = value` on an array (the frozen guard has run). `value` must
    be a whole number in [0, 2**32 - 1] once converted (ToNumber of a primitive), else V8's
    `RangeError: Invalid array length`; an object is outside the subset (its `valueOf` would run
    twice in V8). A shorter length cuts the array in place (an alias sees it); the same length
    changes nothing; a longer one adds holes, which only an array made by `new Array(n)` can hold,
    so on any other array it is outside the subset."""
    if not (value is None or value is _JS_UNDEFINED or isinstance(value, (bool, int, float, str, _JsBigInt))):
        raise TypeError("crabpot: assigning an object to an array's length is outside the subset")
    number = _js_to_number(value)
    if not (number == number and float(number).is_integer() and 0 <= number <= 4294967295):
        raise _JsRangeError("Invalid array length")
    n = int(number)
    size = len(obj)
    if n == size:
        return
    if n < size:
        del obj[n:]
        if type(obj) is _JS_HOLEY_CLASS:
            del obj._js_hole_at[n:]
            obj._js_holes = obj._js_hole_at.count(1)
        return
    _js_submodule("_rare")
    _js_xp_grow(obj, n)


def _js_delete(obj, key):
    # J94-8: `delete obj[key]` / `delete obj.key` on a plain object: its own key removed when
    # there (written again later, it is appended last, where JS puts a re-added property), and
    # `true` either way, as JS answers for a configurable or missing own property. A nullish
    # receiver throws Node's TypeError; anything else (an array, a class instance, a Map) is outside
    # the subset.
    if type(obj) is dict and type(key) is str:
        # J105-RFX: a plain object and a string key first (the dict branch below).
        if _JS_FROZEN and id(obj) in _JS_FROZEN and key in obj:
            raise _JsTypeError(f"Cannot delete property '{key}' of #<Object>")
        obj.pop(key, None)
        return True
    if (type(obj) is _JsObj or isinstance(obj, _JS_OBJECT_CLASS)) and obj._js_side is not None:
        # J105-RF1: a side record's [[Delete]] (a non-configurable property throws).
        return _js_ob_delete(obj, key)
    if isinstance(obj, _JsProxyBase):
        # J105-RF2 (7.1): a proxy's [[Delete]]; a falsish answer throws in strict code.
        return obj._px_delete_strict(key)
    if isinstance(obj, dict):
        if not isinstance(key, str):
            key = _js_str(key) if type(key) is int else _js_helper("_js_ob_key")(key)
        if type(key) is _JsSymbol:
            return True
        if _JS_FROZEN and id(obj) in _JS_FROZEN and key in obj:
            raise _JsTypeError(f"Cannot delete property '{key}' of #<Object>")
        obj.pop(key, None)
        return True
    if obj is None or obj is _JS_UNDEFINED:
        raise _JsTypeError("Cannot convert undefined or null to object")
    if isinstance(obj, _JsHostObject):
        # J105-NG1: `delete process.env.NAME`.
        return obj._js_remove(key)
    if (_js_is_fn(obj) or type(obj) is _JsBound) and obj in _JS_FN_PROPS:
        return _js_ob_fn_delete(obj, key)
    if type(obj) is _JsRegExp:
        return _js_regexp_delete(obj, key)
    raise TypeError("crabpot: delete on anything but a plain object is outside the subset")


def _js_len(value):
    """`value.length`: UTF-16 code units for a string, element count for an array."""
    # J90-P: a plain list first (its element count, the branch below).
    if type(value) is list:
        return len(value)
    if isinstance(value, str):
        # J86-5: one code unit per character of `_js_code_units` (an ASCII string is its own),
        # the count the UTF-16 encoding gives, without encoding the string on every read.
        return len(value) if value.isascii() else len(_js_code_units(value))
    if isinstance(value, (list, _JS_BYTES)):
        return len(value)
    return _js_get(value, "length")


# J87 (#316): helpers for a receiver the compiler PROVED to be a `str` or a `list` (SUBSET.md,
# Types). Each returns exactly what the general helper named in its docstring returns for that
# receiver; it only skips the type dispatch the proof made redundant, and takes the general path for
# any argument its own fast case does not cover.


def _js_is_double(value):
    """The guard of a parameter annotated `number`: an int a double holds exactly, or a float."""
    kind = type(value)
    return kind is float or (kind is int and _JS_SAFE_MIN <= value <= _JS_SAFE_MAX)


def _js_str_len(text):
    """`_js_len(text)` for a `str`: UTF-16 code units."""
    return len(text) if text.isascii() else len(_js_code_units(text))


def _js_str_at(text, key):
    """`_js_get(text, key)` for a `str`: the UTF-16 code unit at a plain int index."""
    if type(key) is int:
        units = text if text.isascii() else _js_code_units(text)
        return units[key] if 0 <= key < len(units) else _JS_UNDEFINED
    return _js_get(text, key)


def _js_units_at(units, text, key):
    """`_js_str_at(text, key)` given `units`, the hoisted `_js_code_units(text)`."""
    if type(key) is int:
        return units[key] if 0 <= key < len(units) else _JS_UNDEFINED
    return _js_get(text, key)


def _js_units_index_of(units, search, position=0):
    """`_js_m_indexOf(text, search, position)` given `units`, the hoisted `_js_code_units(text)`,
    and an ASCII `search` (its own code units)."""
    if type(position) is int:
        return units.find(search, min(max(position, 0), len(units)))
    return units.find(search, int(min(max(_js_to_integer(position), 0), len(units))))


def _js_units_slice(units, start=_JS_UNDEFINED, end=_JS_UNDEFINED):
    """`_js_m_slice(text, start, end)` given `units`, the hoisted `_js_code_units(text)`."""
    length = len(units)
    if type(start) is int and (end is _JS_UNDEFINED or type(end) is int):
        lo = max(length + start, 0) if start < 0 else min(start, length)
        if end is _JS_UNDEFINED:
            hi = length
        else:
            hi = max(length + end, 0) if end < 0 else min(end, length)
    else:
        lo = _js_slice_bound(start, length, 0)
        hi = _js_slice_bound(end, length, length)
    return _js_from_units(units[lo:hi])


def _js_list_join(items, separator):
    """`_js_m_join(items, separator)` for a `list` and a `str` separator: when every element is a
    `str` (the only elements `str.join` accepts), joining them is the same join."""
    try:
        joined = separator.join(items)
    except TypeError:
        return _js_m_join(items, separator)
    return _js_from_units(joined)


def _js_list_at(items, key):
    """`_js_get(items, key)` for a `list`: the element at a plain int index."""
    if type(key) is int:
        try:
            size = len(items)
        except TypeError:
            if type(items) is _JsLiveIter:
                raise TypeError(_JS_ITER_INDEX_REFUSAL) from None
            raise
        return items[key] if 0 <= key < size else _JS_UNDEFINED
    return _js_get(items, key)


def _js_str_includes(text, search):
    """`_js_m_includes(text, search)` for two `str`s: by UTF-16 code unit."""
    if text.isascii() and search.isascii():
        return search in text
    return _js_code_units(search) in _js_code_units(text)


def _js_str_starts_with(text, prefix):
    """`_js_m_startsWith(text, prefix)` for two `str`s."""
    if text.isascii() and prefix.isascii():
        return text.startswith(prefix)
    return _js_code_units(text).startswith(_js_code_units(prefix))


def _js_str_index_of(text, search, position=0):
    """`_js_m_indexOf(text, search, position)` for two `str`s (a missing position is 0, which is
    what ToIntegerOrInfinity makes of `undefined`)."""
    if type(position) is int and text.isascii() and search.isascii():
        return text.find(search, min(max(position, 0), len(text)))
    return _js_m_indexOf(text, search, position)


def _js_str_slice(text, start=_JS_UNDEFINED, end=_JS_UNDEFINED):
    """`_js_m_slice(text, start, end)` for a `str`; an ASCII string cut at plain int bounds is its
    own code units, so the cut is Python's."""
    if (
        text.isascii()
        and type(start) is int
        and (end is _JS_UNDEFINED or type(end) is int)
    ):
        length = len(text)
        lo = max(length + start, 0) if start < 0 else min(start, length)
        if end is _JS_UNDEFINED:
            hi = length
        else:
            hi = max(length + end, 0) if end < 0 else min(end, length)
        return text[lo:hi]
    return _js_m_slice(text, start, end)


def _js_size(value):
    """`value.size` of a Map or Set."""
    if isinstance(value, (_JsMap, _JsSet)):
        return len(value)
    return _js_get(value, "size")


def _js_key(key):
    """A dict key that keeps JS SameValueZero apart where Python would merge it.

    `true` and `1` are different Map keys in JS and equal ones in Python, so a bool is tagged; NaN
    equals NaN; an array or object is keyed by identity. A tuple never appears as a JS value, so
    the tags cannot collide with a real key.

    J90-RF2: `-0` is the key `0`. SameValueZero already finds one under the other (Python's
    `-0.0 == 0`), but a Map or Set also STORES `+0` for a `-0` key (ECMA-262 `Map.prototype.set`
    and `Set.prototype.add`, step "If key is -0, set key to +0"), so `[...m.keys()]` gives `0`.
    The tag of `-0.0` is the int `0`, and `set` / `add` store the tag as the key whenever the tag
    is an int that is not the key itself (only `-0.0` gives one).
    """
    # J90-P: a `str` is its own key, and so is a plain int a double holds exactly (`_js_num`
    # returns it unchanged); `type(...) is` excludes bool and every subclass.
    kind = type(key)
    if kind is str or (kind is int and _JS_SAFE_MIN <= key <= _JS_SAFE_MAX):
        return key
    if kind is float:
        if key != key:
            return (_JsMap, "NaN")
        if key == 0.0 and _js_math.copysign(1.0, key) < 0.0:
            return 0
        return key
    if isinstance(key, bool):
        return (_JsMap, key)
    if isinstance(key, float) and key != key:
        return (_JsMap, "NaN")
    if isinstance(key, int):
        return _js_num(key)
    if isinstance(key, (list, dict)):
        return (_JsSet, id(key))
    return key


@_mypyc_attr(allow_interpreted_subclasses=True)
class _JsMap:
    """`Map`: insertion-ordered, keyed by SameValueZero, missing key reads as `undefined`.

    J90-P: `_entries` maps each key's `_js_key` tag to its value. A key that is its own tag (a
    string, a number, `null`, an instance) is the dict's key itself; any other (a bool, NaN, an
    array or object, an int past 2^53) is kept in `_keys` beside it, by tag, as first set.
    `_keys` is `_JS_REORDER` while `_entries` holds the right entries in a pending order (a Map
    built from an object whose array-index keys come first in JS): the first iteration or write
    puts them in `_js_own_keys`' order (`_settle`); a read by key needs no order."""

    __slots__ = ("_entries", "_keys", "_watch")

    def __init__(self, entries=None):
        self._entries = {}
        self._keys = None
        self._watch = None
        # J90-P: a list of `[str, value, ...]` lists (what `Object.entries` of a plain object
        # makes) at C speed: the loop below's answer for exactly those entries, a repeated key
        # keeping its first position and its last value.
        if (
            type(entries) is list
            and entries
            and set(_js_b_map(type, entries)) == _JS_LIST_ONLY
            and min(_js_b_map(len, entries)) >= 2
        ):
            keys = list(_js_b_map(_js_item0, entries))
            if set(_js_b_map(type, keys)) == _JS_STR_ONLY:
                self._entries = dict(_js_b_zip(keys, _js_b_map(_js_item1, entries), strict=False))
                return
        # G9-1 (J97-4): `new Map(undefined)` is an empty Map, as `new Map(null)` is; an optional
        # `entries` parameter left out reaches here as `_JS_UNDEFINED`.
        if entries is not None and entries is not _JS_UNDEFINED:
            held = self._entries
            # ADLC B3 (#27), X3: iterated as JS does (a plain object is not iterable), each entry
            # an object.
            for entry in _js_iterable(entries):
                # J90-2: a `[key, value]` list with a string key, the common entry, set inline (a
                # string is its own `_js_key`); anything else through `set`, as before.
                if type(entry) is list and len(entry) >= 2 and type(entry[0]) is str:
                    held[entry[0]] = entry[1]
                else:
                    _js_map_entry(entry)
                    self.set(_js_get(entry, 0), _js_get(entry, 1))

    def has(self, key):
        return _js_key(key) in self._entries

    def get(self, key):
        return self._entries.get(_js_key(key), _JS_UNDEFINED)

    def _settle(self):
        entries = self._entries
        keys = _js_own_keys(entries)
        self._entries = dict(_js_b_zip(keys, _js_b_map(entries.__getitem__, keys), strict=False))
        self._keys = None

    def set(self, key, value):
        if self._keys is _JS_REORDER:
            self._settle()
        tag = _js_key(key)
        entries = self._entries
        if tag is not key and type(tag) is int:
            # J90-RF2: `-0.0`, whose tag `0` is the key JS stores. Nothing goes in `_keys`, and a
            # key `0.0` the dict already holds stays its key (it prints as `0` too).
            key = tag
        elif tag is not key and tag not in entries:
            if self._keys is None:
                self._keys = {}
            self._keys[tag] = key
        entries[tag] = value
        return self

    def delete(self, key):
        # J90-2: `Map.prototype.delete`: whether the key was there. A later `set` of it appends.
        if self._keys is _JS_REORDER:
            self._settle()
        tag = _js_key(key)
        if self._keys is not None:
            self._keys.pop(tag, None)
        found = self._entries.pop(tag, _JS_ABSENT) is not _JS_ABSENT
        # J105-HP1: `_watch` is read with a default: a host subclass that skips `__init__` has not set it.
        if found and getattr(self, "_watch", None) is not None:
            for gone in self._watch:
                gone.add(tag)
        return found

    def __len__(self):
        return len(self._entries)

    def __iter__(self):
        # ADLC B3 (#27), X6: walked live as V8's table walk is (`_js_live_walk`): an entry added
        # during the loop is visited, one deleted before the loop reaches it is not, one set
        # meanwhile is visited with that value.
        for key, value in _js_live_walk(self):
            yield [key, value]


_JS_ABSENT: _Final = object()
_JS_REORDER: _Final = object()


class _JsSet:
    """`Set`: insertion-ordered, SameValueZero membership."""

    __slots__ = ("_items", "_watch")

    def __init__(self, items=None):
        self._items = {}
        self._watch = None
        # J90-P4: a list of `str`s (each its own `_js_key`) at once: the loop's dict, a repeated
        # string keeping its first position (its value an equal string).
        if type(items) is list and set(_js_b_map(type, items)) <= _JS_STR_ONLY:
            self._items = dict(_js_b_zip(items, items, strict=True))
            return
        if items is not None and items is not _JS_UNDEFINED:
            # ADLC B3 (#27), X3: iterated as JS does (a plain object is not iterable).
            for item in _js_iterable(items):
                self.add(item)

    def has(self, item):
        return _js_key(item) in self._items

    def add(self, item):
        tag = _js_key(item)
        # J90-RF2: a `-0.0` item is stored as `0`, its tag (the only int tag that is not the item).
        self._items.setdefault(tag, tag if tag is not item and type(tag) is int else item)
        return self

    def delete(self, item):
        # J90-2: `Set.prototype.delete`: whether the item was there.
        tag = _js_key(item)
        if tag in self._items:
            del self._items[tag]
            if getattr(self, "_watch", None) is not None:
                for gone in self._watch:
                    gone.add(tag)
            return True
        return False

    def __len__(self):
        return len(self._items)

    def __iter__(self):
        # ADLC B3 (#27), X6: walked live (`_js_live_walk`), as a JS Set iterator is.
        for item, _ in _js_live_walk(self):
            yield item


class _JsProxyBase:
    """J105-RF2 (7.1): the base of `_proxy`'s Proxy objects, tested on slow branches only."""

    __slots__ = ("__weakref__",)


def _js_weak_key(key):
    """ADLC B3 (#27): a value JS lets be a weak key (never a primitive; a bound method, made afresh
    at each access, is outside the subset). J105-RF2 (7.3): an unregistered symbol too."""
    if isinstance(key, (dict, list, _JsMap, _JsSet, _JS_OBJECT_CLASS, _JsProxyBase)):
        return True
    # J105-NG1: a prototype stand-in, a RegExp, a weak collection, a binary or host value and the
    # global object are objects; a symbol made by `Symbol()` can be held
    # weakly too (ES2023), one from `Symbol.for` cannot.
    if isinstance(key, (_JsPrototype, _JsRegExp, _JsWeakMap, _JsWeakSet, _JsViewBase, _JsLiveIter, _JsGlobalThis)):
        return True
    if type(key) is _JsSymbol:
        return _JS_SYMBOL_REGISTRY.get(key.description) is not key
    if callable(key):
        if isinstance(key, _JS_BOUND_METHOD):
            raise TypeError("crabpot: a bound method as a WeakMap/WeakSet key is outside the subset")
        return True
    return False


class _JsWeakMap:
    """ADLC B3 (#27): `WeakMap`, keyed by identity; J105-RF2 (7.3): keys held weakly where Python
    can, symbol keys, an iterable of entries."""

    __slots__ = ("_entries", "__weakref__")

    def __init__(self, entries=None):
        self._entries = {}
        _js_submodule("_object")
        _js_ob_weak_entries(entries, self.set, "map")

    def __iter__(self):
        raise TypeError("crabpot: iterating a WeakMap is outside the subset")

    def get(self, key):
        hit = self._entries.get(id(key)) if _js_weak_key(key) else None
        return _JS_UNDEFINED if hit is None else hit[1]

    def set(self, key, value):
        if not _js_weak_key(key):
            raise _JsTypeError("Invalid value used as weak map key")
        _js_ob_weak_hold(self._entries, key, value)
        return self

    def has(self, key):
        return _js_weak_key(key) and id(key) in self._entries

    def delete(self, key):
        return _js_weak_key(key) and self._entries.pop(id(key), None) is not None


class _JsWeakSet:
    """ADLC B3 (#27): `WeakSet`, by identity, its items held as `_JsWeakMap`'s keys are."""

    __slots__ = ("_items", "__weakref__")

    def __init__(self, items=None):
        self._items = {}
        _js_submodule("_object")
        _js_ob_weak_entries(items, self.add, "set")

    def __iter__(self):
        raise TypeError("crabpot: iterating a WeakSet is outside the subset")

    def add(self, item):
        if not _js_weak_key(item):
            raise _JsTypeError("Invalid value used in weak set")
        _js_ob_weak_hold(self._items, item, True)
        return self

    def has(self, item):
        return _js_weak_key(item) and id(item) in self._items

    def delete(self, item):
        return _js_weak_key(item) and self._items.pop(id(item), None) is not None


class _JsWeakRef:
    """J105-RF2 (7.3): `new WeakRef(target)` (`_object.py`'s `_js_ob_weak_ref_*`)."""

    __slots__ = ("_ref", "_strong")

    def __init__(self, target=_JS_UNDEFINED):
        _js_submodule("_object")
        _js_ob_weak_ref_init(self, target)

    def _js_read(self, key):
        return _js_ob_weak_ref_read(key)

    def deref(self):
        return _js_ob_weak_ref_deref(self)


def _js_outside(method, receiver):
    if receiver is None or receiver is _JS_UNDEFINED:
        return _JsTypeError(f"Cannot read properties of {_js_str(receiver)} (reading '{method}')")
    return TypeError(f"crabpot: .{method}() on {type(receiver).__name__} is outside the subset")


def _js_chain_method(receiver, name, args):
    # J105-PM: a method found along the chain
    _js_submodule("_object")
    return _js_ob_chain_method(receiver, name, args)


def _js_m_has(receiver, key, *more):
    # J90-P: a `str` key is its own `_js_key`, so the lookup is the dict's. J90-PF: so is a plain
    # int a double holds exactly (`_js_key` returns it as it is).
    if type(key) is str or (type(key) is int and _JS_SAFE_MIN <= key <= _JS_SAFE_MAX):
        kind = type(receiver)
        if kind is _JsMap:
            return key in receiver._entries
        if kind is _JsSet:
            return key in receiver._items
    if isinstance(receiver, (_JsMap, _JsSet, _JsWeakMap, _JsWeakSet)):
        return receiver.has(key)
    if isinstance(receiver, _JsViewBase) and receiver._js_params:
        # J105-NG2: a URLSearchParams (`_url`) answers its own `has`.
        return receiver._js_method("has")(key, *more[:1])
    return _js_chain_method(receiver, "has", (key, *more) if more else (key,))


def _js_m_delete(receiver, key, *more):
    """J90-2: `m.delete(k)` on a Map or a Set (a second argument ignored, as JS does)."""
    if isinstance(receiver, (_JsMap, _JsSet, _JsWeakMap, _JsWeakSet)):
        return receiver.delete(key)
    if isinstance(receiver, _JsViewBase) and receiver._js_params:
        # J105-NG2: a URLSearchParams (`_url`) answers its own `delete`.
        return receiver._js_method("delete")(key, *more[:1])
    return _js_chain_method(receiver, "delete", (key, *more))


def _js_m_get(receiver, key):
    # J90-P: `_JsMap.get` inline for a `str` key (its own `_js_key`). J90-PF: and a plain int a
    # double holds exactly, also its own `_js_key`.
    if type(receiver) is _JsMap and (
        type(key) is str or (type(key) is int and _JS_SAFE_MIN <= key <= _JS_SAFE_MAX)
    ):
        return receiver._entries.get(key, _JS_UNDEFINED)
    if isinstance(receiver, (_JsMap, _JsWeakMap)):
        return receiver.get(key)
    if isinstance(receiver, _JsViewBase) and receiver._js_params:
        # J105-NG2: a URLSearchParams (`_url`) answers its own `get`.
        return receiver._js_method("get")(key)
    return _js_chain_method(receiver, "get", (key,))


def _js_m_set(receiver, key, value=_JS_UNDEFINED):
    # J90-P: `_JsMap.set` inline for a `str` key (its own `_js_key`). J90-PF: and a plain int a
    # double holds exactly, also its own `_js_key` (so `set` would keep nothing in `_keys`).
    if (
        type(receiver) is _JsMap
        and (type(key) is str or (type(key) is int and _JS_SAFE_MIN <= key <= _JS_SAFE_MAX))
        and receiver._keys is None
    ):
        receiver._entries[key] = value
        return receiver
    if isinstance(receiver, (_JsMap, _JsWeakMap)):
        return receiver.set(key, value)
    if isinstance(receiver, _JsViewBase):
        # J105-VR3: `typed.set(source, offset)` (`_binary`): copies into it, answers `undefined`.
        return receiver._js_set_from(key, value)
    return _js_chain_method(receiver, "set", (key, value))


def _js_m_add(receiver, item):
    # J90-P: `_JsSet.add` inline for a `str` item (its own `_js_key`).
    if type(receiver) is _JsSet and type(item) is str:
        receiver._items.setdefault(item, item)
        return receiver
    if isinstance(receiver, (_JsSet, _JsWeakSet)):
        return receiver.add(item)
    return _js_chain_method(receiver, "add", (item,))


def _js_same_value_zero(left, right):
    if isinstance(left, float) and isinstance(right, float) and left != left and right != right:
        return True
    return _js_strict_eq(left, right)


def _js_m_includes(receiver, item):
    # J105-TF1: two exact `str`s, the str branch's answer for exactly them, ahead of its RegExp
    # test (no `str` is a RegExp); a plain list goes straight to its branch. J105-TF1X (M1): an
    # ASCII needle is found in the code points exactly where it is in the UTF-16 units (an astral
    # character's surrogates are never ASCII), so only a non-ASCII needle takes the units.
    kind = type(receiver)
    if kind is str and type(item) is str:
        if item.isascii():
            return True if item in receiver else False
        return True if _js_code_units(item) in _js_code_units(receiver) else False
    if kind is not list:
        if isinstance(receiver, _JS_BYTES):
            # J94-5: `buf.includes(value)` is `buf.indexOf(value) !== -1` (lib/buffer.js).
            return _js_buffer_index_of(receiver, item, _JS_UNDEFINED) != -1
        if isinstance(receiver, str):
            if isinstance(item, _JsRegExp):
                # J105-TF1: IsRegExp(searchString) is Node's TypeError, not a search for its text.
                raise _js_regexp_search("includes")
            needle = _js_to_string(item)
            if needle.isascii():
                return needle in receiver
            return _js_code_units(needle) in _js_code_units(receiver)
        if not isinstance(receiver, list):
            return _js_other_receiver(receiver, "includes", (item,))
    if type(item) is str:
        # J86-5: SameValueZero against a `str` is true for a `str` element of equal value
        # and for nothing else (a bool, number, BigInt or object is never one).
        for element in receiver:
            if isinstance(element, str) and element == item:
                return True
        return False
    return any(_js_same_value_zero(element, item) for element in receiver)


def _js_includes_from(receiver, item, position):
    """J105-TF1 (row `method.includes.position`): `x.includes(item, position)`. A string: `item` must not be a
    RegExp (Node's TypeError), then ToString, and the search starts at ToIntegerOrInfinity of the
    position clamped to [0, length] in UTF-16 units (an empty needle is found at any start). An
    array: an empty one answers false before the position is converted; else the position is
    ToIntegerOrInfinity, +Infinity answers false, a negative one counts from the end (clamped to
    0), and elements from there are compared by SameValueZero (NaN is found; a hole reads as
    `undefined`). A Buffer is `indexOf(item, position) !== -1`."""
    if isinstance(receiver, _JS_BYTES):
        return _js_buffer_index_of(receiver, item, position) != -1
    if isinstance(receiver, str):
        if isinstance(item, _JsRegExp):
            raise _js_regexp_search("includes")
        needle = _js_to_string(item)
        units = _js_code_units(receiver)
        start = _js_clamp_position(position, len(units))
        if units is receiver and needle.isascii():
            # An ASCII receiver is its own units; an ASCII needle is its own too.
            return receiver.find(needle, start) != -1
        return units.find(_js_code_units(needle), start) != -1
    if isinstance(receiver, list):
        size = len(receiver)
        if size == 0:
            return False
        n = position if type(position) is int else _js_to_integer(position)
        if n == _js_math.inf:
            return False
        if n < 0:
            n = max(size + n, 0)
        for index in range(int(n), size):
            if _js_same_value_zero(receiver[index], item):
                return True
        return False
    return _js_other_receiver(receiver, "includes", (item, position))


def _js_m_startsWith(receiver, prefix, position=_JS_UNDEFINED):
    # J105-TF1: two exact `str`s and no position, the branch below's answer for exactly them,
    # ahead of its RegExp test (as `_js_m_endsWith`'s J90-P4 branch). J105-TF1X (M1): an ASCII
    # prefix matches the code points exactly where it matches the UTF-16 units (an astral
    # character's surrogates are never ASCII), so the receiver needs no scan.
    if type(receiver) is str and type(prefix) is str and position is _JS_UNDEFINED:
        if prefix.isascii():
            return True if receiver.startswith(prefix) else False
        return True if _js_code_units(receiver).startswith(_js_code_units(prefix)) else False
    if isinstance(receiver, str):
        if isinstance(prefix, _JsRegExp):
            # J105-TF1: IsRegExp of the argument is Node's TypeError.
            raise _js_regexp_search("startsWith")
        prefix = _js_to_string(prefix)
        if position is _JS_UNDEFINED:
            if prefix.isascii():
                return receiver.startswith(prefix)
            return _js_code_units(receiver).startswith(_js_code_units(prefix))
        # J103-U6 (B1a): `s.startsWith(prefix, position)`: the position is ToIntegerOrInfinity,
        # clamped to [0, length] in UTF-16 code units, and the prefix compared from there.
        units = _js_code_units(receiver)
        return units.startswith(_js_code_units(prefix), _js_clamp_position(position, len(units)))
    raise _js_outside("startsWith", receiver)


def _js_regexp_search(method):
    """Node's TypeError for a RegExp given to `s.<method>(search)` (IsRegExp of the argument)."""
    return _JsTypeError(f"First argument to String.prototype.{method} must not be a regular expression")


def _js_clamp_position(position, length):
    """J103-U6: ToIntegerOrInfinity of a string position, clamped to [0, length] (the `start` of
    `startsWith` and the `end` of `endsWith`). ToNumber of a BigInt throws, as in JS."""
    if type(position) is int:
        return 0 if position < 0 else (length if position > length else position)
    n = _js_to_integer(position)
    return 0 if n < 0 else (length if n > length else int(n))


def _js_split_len(receiver, separator):
    """J94-4P: `len(_js_m_split(receiver, separator))`. For two `str`s and a non-empty separator,
    `_js_m_split` splits the receiver's UTF-16 units at each of the separator's, left to right and
    never overlapping, which is what `str.count` counts: one part more than that. An ASCII
    separator is counted in the receiver itself: the units differ from its characters only where
    an astral character is two surrogate units, and no ASCII unit is either of those."""
    if type(receiver) is str and type(separator) is str and separator:
        if separator.isascii():
            return receiver.count(separator) + 1
        return _js_code_units(receiver).count(_js_code_units(separator)) + 1
    return len(_js_m_split(receiver, separator))


def _js_m_search(receiver, pattern):
    """`s.search(re)`: the index of the first match, or -1. On a `_JsRegExp` it is `@@search`:
    `lastIndex` is saved, set to 0, and put back after the exec, so the observable `lastIndex` is
    unchanged (a `g` or `y` regex still runs from 0). A string, number, boolean, `null` or
    `undefined` is first made a RegExp (`new RegExp(x)`)."""
    text = _js_string_receiver("search", receiver)
    if isinstance(pattern, _JsRegExp):
        r = pattern
    elif isinstance(pattern, str) or pattern is _JS_UNDEFINED:
        r = _js_helper("_js_regexp_new")(pattern)
    else:
        return _js_helper("_js_member_by")("search", text, pattern)
    previous = r.last_index
    r.last_index = 0
    try:
        found = _js_regexp_match(r, _js_code_units(text))
    finally:
        r.last_index = previous
    if found is None:
        return -1
    return _js_regexp_span(r.program, found)[0]


def _js_m_split(receiver, separator):
    # J94-6P: two exact `str`s and a non-empty ASCII separator first (every split by a literal),
    # with the J94-4P test below inlined: no surrogate code point in the receiver, so the cuts are
    # `str.split`'s and each part is canonical. Anything else takes the steps below, as before.
    if type(receiver) is str and type(separator) is str and separator and separator.isascii():
        if receiver.isascii():
            return receiver.split(separator)
        try:
            receiver.encode("utf-8")
        except _js_b_UnicodeEncodeError:
            pass
        else:
            return receiver.split(separator)
    if isinstance(receiver, str) and isinstance(separator, _JsRegExp):
        return _js_regexp_split(receiver, separator)
    if isinstance(receiver, str) and isinstance(separator, str):
        if receiver.isascii() and separator.isascii():
            return list(receiver) if separator == "" else receiver.split(separator)
        # J94-4P: a non-empty ASCII separator and a receiver with no surrogate code point: the
        # cuts fall where they fall in its units (no ASCII unit is half of an astral character),
        # and each part, holding no surrogate, is canonical as `str.split` gives it.
        if separator and separator.isascii() and _js_lacks_surrogate(receiver):
            return receiver.split(separator)
        # J86: by UTF-16 code unit, so `""` splits an astral character into its two surrogates
        # and a separator that is half of a pair is found inside one, as in JS.
        units = _js_code_units(receiver)
        if separator == "":
            return list(units)
        parts = units.split(_js_code_units(separator))
        # J89-2: with no surrogate anywhere in the units, every part is already canonical
        # (`_js_from_units` would return it unchanged), so the per-part pass is skipped.
        if _js_lacks_surrogate(units):
            return parts
        return [_js_from_units(part) for part in parts]
    if isinstance(receiver, str) and separator is _JS_UNDEFINED:
        # J105-TF1: no separator: the whole string, one part.
        return [receiver]
    if isinstance(receiver, str):
        # J105-TF1: any other separator (null, a boolean, a number, a BigInt, an object) is its
        # ToString (an object's through ToPrimitive with the string hint; a Symbol throws).
        if type(separator) is int or _js_is_primitive(separator):
            return _js_m_split(receiver, _js_to_string(separator))
        return _js_helper("_js_member_by")("split", receiver, separator, _JS_UNDEFINED)
    return _js_other_receiver(receiver, "split", (separator,))


def _js_to_uint32(value):
    """ToUint32: ToNumber (after ToPrimitive), NaN and the infinities 0, else the integer part
    modulo 2**32."""
    if type(value) is int and 0 <= value <= 0xFFFFFFFF:
        return value
    number = _js_to_number(_js_to_primitive(value))
    if number != number or number in (_js_math.inf, -_js_math.inf):
        return 0
    return int(number) & 0xFFFFFFFF


def _js_split_limit(receiver, separator, limit):
    """J105-TF1 (row `method.split.limit`): `s.split(separator, limit)` (String.prototype.split, and RegExp.prototype
    [@@split] for a regex): the limit is ToUint32 (undefined is 2**32 - 1, -1 is 2**32 - 1, a
    fraction truncates, NaN and 0 answer `[]`), converted before the separator's ToString; the
    answer is the first `limit` parts of the split with no limit (each part, and each capture of a
    regex, counts as one), which is where the spec's loop stops."""
    if not isinstance(receiver, str):
        return _js_other_receiver(receiver, "split", (separator, limit))
    kind = type(separator)
    if kind is not str and kind is not int and kind is not _JsRegExp and not _js_is_primitive(separator):
        return _js_helper("_js_member_by")("split", receiver, separator, limit)
    lim = 4294967295 if limit is _JS_UNDEFINED else _js_to_uint32(limit)
    if isinstance(separator, _JsRegExp):
        return [] if lim == 0 else _js_regexp_split(receiver, separator)[:lim]
    if separator is not _JS_UNDEFINED and not isinstance(separator, str):
        separator = _js_to_string(separator)
    if lim == 0:
        return []
    if (
        type(separator) is str
        and separator
        and separator.isascii()
        and (receiver.isascii() or _js_lacks_surrogate(receiver))
    ):
        # J105-TF1X (m3): `_js_m_split`'s J94 cuts (a non-empty ASCII separator, no surrogate in
        # the receiver), stopping after `lim` parts: `maxsplit` keeps the rest in one more part,
        # which the slice drops (no copy when the limit kept every part).
        parts = receiver.split(separator, lim)
        return parts if len(parts) <= lim else parts[:lim]
    parts = _js_m_split(receiver, separator)
    return parts if len(parts) <= lim else parts[:lim]


# J86-5: `_js_code_units` of a non-ASCII string, remembered. The answer is a function of the
# string's value alone, so a remembered one is the one a fresh computation gives; the scanners
# index one string thousands of times, and each read recomputed it (an O(n) `max`) before.
# Bounded: cleared when full, and a long string is never kept.
_JS_UNITS: dict = {}
_JS_UNITS_ENTRIES: _Final = 512
_JS_UNITS_LONGEST: _Final = 1 << 16


def _js_code_units(text):
    """`text` with every astral character split into its two surrogates: the string as a JS regex
    without the `u` flag sees it, one UTF-16 code unit per Python character."""
    # J90-3: a string longer than `_JS_UNITS_LONGEST` is held by IDENTITY, the last one only: a
    # loop over one long text that is not ASCII (`charCodeAt` / `slice` at every index, the
    # tokenizer over an archived job's text) rescanned it at every call, quadratic (a 640 KB job
    # did not finish in 40 s). A str is immutable, so the same object has the same units; the pair
    # is replaced whole.
    held = _JS_UNITS_LAST[0]
    if text is held[0]:
        return held[1]
    if text.isascii():
        return text
    if len(text) > _JS_UNITS_LONGEST:
        # J96-P: a long text is never a key of `_JS_UNITS`, so it is not looked up there: the
        # lookup hashed the whole text (4 ms for a 10.8 M-character one) to miss.
        units = _js_code_units_of(text)
        _JS_UNITS_LAST[0] = (text, units)
        return units
    units = _JS_UNITS.get(text)
    if units is None:
        units = _js_code_units_of(text)
        if len(_JS_UNITS) >= _JS_UNITS_ENTRIES:
            _JS_UNITS.clear()
        _JS_UNITS[text] = units
    return units


_JS_UNITS_LAST: _Final = [(None, "")]


def _js_code_units_of(text):
    # J90-P: a string with no astral character is its own code units. CPython stores a str in the
    # narrowest of three widths that holds its largest character, so one stored 4 bytes wide is
    # exactly one that holds an astral character: its size answers at once (`_JS_STR_WIDTH`,
    # checked when the runtime loads), where `max(text)` reads every character.
    if _JS_STR_WIDTH is not None:
        if _js_sys.getsizeof(text) - _JS_STR_WIDTH < 4 * (len(text) + 1):
            return text
    elif max(text) < "\U00010000":
        return text
    # Each astral character as its surrogate pair; the rest kept, at C speed.
    return _JS_ASTRAL.sub(_js_surrogates, text)


def _js_surrogates(match):
    code = ord(match.group()) - 0x10000
    return chr(0xD800 + (code >> 10)) + chr(0xDC00 + (code & 0x3FF))


_JS_ASTRAL: _Final = _js_re.compile("[\U00010000-\U0010FFFF]")


def _js_str_width():
    """The header size of a compact non-ASCII str when `sys.getsizeof` measures one as that
    header plus `(len + 1) * width` (1, 2 or 4 bytes a character), else None (and `max` decides).
    A str that also caches its UTF-8 bytes measures larger, never smaller, so a size below the
    4-byte width's is always a narrower str."""
    try:
        if _js_sys.implementation.name != "cpython":
            return None
        head = _js_sys.getsizeof("".join(["\u0100", "\u0101", "\u0102"])) - 2 * 4
        samples = (
            ("".join(["\x80", "\x81", "\xff"]), 1),
            ("".join(["\u0100", "\uffff", "\x80", "a"]), 2),
            ("".join(["\U00010000", "\u0100"]), 4),
            ("".join(["a", "\U0010ffff", "b", "c"]), 4),
        )
        for sample, width in samples:
            if _js_sys.getsizeof(sample) - head != width * (len(sample) + 1):
                return None
        return head
    except (AttributeError, TypeError, ValueError):
        return None


_JS_STR_WIDTH: _Final = _js_str_width()


def _js_m_test(receiver, text):
    """`re.test(s)`: `_js_regexp_test` (the engine, or its fast path) over the subject's UTF-16 code
    units, so `.` and a class match one code unit, never a whole astral character."""
    if isinstance(receiver, _JsRegExp):
        quick = receiver.program.quick
        if quick is not None and type(text) is str:
            return quick.search(_js_code_units(text)) is not None
        return _js_regexp_test(receiver, text)
    raise _js_outside("test", receiver)


def _js_array(method, receiver):
    if not isinstance(receiver, list):
        if isinstance(receiver, _JsProxyBase):
            return _js_px_view(receiver, method)
        raise _js_outside(method, receiver)
    if type(receiver) is _JS_HOLEY_CLASS and receiver._js_holes and method not in _JS_HOLE_BLIND:
        raise _js_holes_outside(f".{method}()")
    return receiver


def _js_bounded(items):
    """ADLC B3 (#27): the elements of `items` up to the length it has now, each read live when
    reached (what a callback method visits: the length once, then `items[i]`); a comprehension over
    it ends early if the list shrinks, as the methods that skip a missing index do.
    J105-TF1X (B1): the list fact holds for a `_JsHoleyArray` too (`isinstance(v, list)`), so an
    inline `every` / `some` / `filter` reaches here with holes; those skip a missing index
    (HasProperty), and the inlined callback takes one plain parameter, so visiting only the
    present indices is JS's answer."""
    if type(items) is _JS_HOLEY_CLASS and items._js_holes:
        return _js_bounded_present(items)
    return _js_itertools.islice(items, len(items))


def _js_bounded_present(items):
    """J105-TF1X (B1): `_js_bounded` of an array with holes: each index below the length read at
    the start that is still there and not a hole, tested live (a callback may fill one)."""
    for index in range(len(items)):
        if index >= len(items):
            return
        if not _js_is_hole(items, index):
            yield items[index]


def _js_m_every(receiver, callback):
    items = _js_array("every", receiver)
    callback = _js_loosen(callback, 3)
    # ADLC B3 (#27): the length is read once; each step reads live, an index the callback made
    # disappear is skipped (HasProperty).
    for index in range(len(items)):
        if index < len(items) and not _js_truthy(callback(items[index], index, receiver)):
            return False
    return True


def _js_every_integer(receiver):
    """J90-2: `xs.every((x) => Number.isInteger(x))`. A list of Python ints only (no bool: its
    type is `bool`) is answered at once, every int being an integral JS number; any other list
    runs `Number.isInteger` on each element, as `_js_m_every` would with that callback."""
    items = _js_array("every", receiver)
    if set(_js_b_map(type, items)) <= _JS_INT_ONLY:
        return True
    return all(_js_number_is_integer(item) for item in items)


def _js_every_string(receiver):
    """J90-2: `xs.every((x) => typeof x === 'string')`: a list of Python `str` only is answered at
    once; any other list runs `typeof` on each element, as `_js_m_every` would."""
    items = _js_array("every", receiver)
    if len(items) < 8:
        # J94-9P: a short list is walked (cheaper than building the set): every item a `str` is
        # the set test's True; any other item leaves the answer to the paths below.
        for item in items:
            if type(item) is not str:
                break
        else:
            return True
    if set(_js_b_map(type, items)) <= _JS_STR_ONLY:
        return True
    return all(_js_typeof(item) == "string" for item in items)


_JS_INT_ONLY: _Final = frozenset({int})
_JS_LIST_ONLY: _Final = frozenset({list})
_js_item0 = _js_operator.itemgetter(0)
_js_item1 = _js_operator.itemgetter(1)
_JS_STR_ONLY: _Final = frozenset({str})


def _js_m_some(receiver, callback):
    items = _js_array("some", receiver)
    callback = _js_loosen(callback, 3)
    for index in range(len(items)):
        if index < len(items) and _js_truthy(callback(items[index], index, receiver)):
            return True
    return False


def _js_m_find(receiver, callback):
    """`.find`: the first match, or `undefined` — never `None`, which is `null`."""
    items = _js_array("find", receiver)
    callback = _js_loosen(callback, 3)
    # ADLC B3 (#27): the length is read once; find reads every index, one past the end as
    # `undefined`.
    for index in range(len(items)):
        item = items[index] if index < len(items) else _JS_UNDEFINED
        if _js_truthy(callback(item, index, receiver)):
            return item
    return _JS_UNDEFINED


def _js_m_map(receiver, callback):
    items = _js_array("map", receiver)
    callback = _js_loosen(callback, 3)
    # ADLC B3 (#27): the length is read once, each step reads live. An index the callback made
    # disappear is a hole in Node's answer, which crabpot has no typed list for: refused.
    out = []
    for index in range(len(items)):
        if index >= len(items):
            raise _js_map_shrunk()
        out.append(callback(items[index], index, receiver))
    return out


def _js_map_shrunk():
    return TypeError("crabpot: a receiver shrunk during map is outside the subset")


def _js_bounded_map(items):
    """ADLC B3 (#27): `_js_bounded` for a `map` comprehension: the receiver shrinking before its
    first-read length is reached is refused (Node's answer has a hole there). J105-TF1X (B1): so is
    a receiver with holes (the list fact holds for a `_JsHoleyArray`): `map` keeps a hole, which a
    comprehension cannot make; the text is the general path's (`_js_array("map", ...)`)."""
    if type(items) is _JS_HOLEY_CLASS and items._js_holes:
        raise _js_holes_outside(".map()")
    for index in range(len(items)):
        if index >= len(items):
            raise _js_map_shrunk()
        yield items[index]


def _js_m_flatMap(receiver, callback):
    """`.flatMap(cb)` (J93-3): `cb(item, index, a)` for each index below the length read at the
    start that is still present, as `.forEach` visits them; a result that is an array (IsArray: a
    `list`) has its elements appended, one level deep, and any other result is appended as it is."""
    items = _js_array("flatMap", receiver)
    callback = _js_loosen(callback, 3)
    out = []
    for index in range(len(items)):
        if index < len(items):
            value = callback(items[index], index, receiver)
            if (kind := type(value)) is list:
                out.extend(value)
            elif kind not in _JS_FLAT_PLAIN and isinstance(value, (list, _JsProxyBase)):
                # An array with holes, a proxy (J105-GF8).
                out += _js_m_flat([value])
            else:
                out.append(value)
    return out


def _js_m_at(receiver, index=_JS_UNDEFINED):
    """ADLC B3 (#27): `xs.at(i)` / `s.at(i)`: ToIntegerOrInfinity(i), a negative index counted
    from the end; out of range is `undefined`. A string answers its UTF-16 code unit there."""
    if isinstance(receiver, str):
        items = receiver if receiver.isascii() else _js_code_units(receiver)
    else:
        items = receiver if type(receiver) is list else _js_array("at", receiver)
    k = _js_to_integer(index)
    if k < 0:
        k += len(items)
    if not 0 <= k < len(items):
        return _JS_UNDEFINED
    return items[int(k)]


def _js_m_findIndex(receiver, callback):
    """ADLC B3 (#27): `.findIndex(cb)`: the first index whose `cb(item, index, a)` is truthy, else
    -1."""
    items = _js_array("findIndex", receiver)
    callback = _js_loosen(callback, 3)
    for index in range(len(items)):
        item = items[index] if index < len(items) else _JS_UNDEFINED
        if _js_truthy(callback(item, index, receiver)):
            return index
    return -1


def _js_m_flat(receiver, depth=_JS_UNDEFINED):
    """ADLC B3 (#27): `.flat(depth)`: `depth` (default 1, ToIntegerOrInfinity) levels of nested
    arrays spread into one new array; anything else is kept as it is."""
    items = _js_array("flat", receiver)
    levels = 1 if depth is _JS_UNDEFINED else _js_to_integer(depth)
    out = []
    # An explicit stack of (iterator, remaining depth). Node's own limit is a RangeError at a stack
    # depth that varies; crabpot answers up to 1000 levels (Node always does) and refuses past
    # that, and refuses an array that holds itself.
    stack = [(iter(items), levels)]
    open_ids = {id(items)}
    holders = [items]
    while stack:
        values, level = stack[-1]
        if level <= 0:
            # J105-PF2: nothing here is spread; the loop below finds `values` at its end.
            out.extend(values)
        for value in values:
            if (kind := type(value)) not in _JS_FLAT_PLAIN and (
                kind is list
                # J105-GF8: a proxied array spreads through its traps.
                or isinstance(value := _js_array(stack, value) if isinstance(value, _JsProxyBase) else value, list)
            ):
                if kind is _JS_HOLEY_CLASS:
                    _js_no_holes(".flat()", value)
                if (key := id(value)) in open_ids:
                    raise TypeError("crabpot: flat() of a cyclic array is outside the subset")
                if len(stack) >= 1000:
                    raise TypeError("crabpot: flat() deeper than 1000 levels is outside the subset")
                if level <= 1 and kind is list:
                    # J105-PF2: its elements stay as they are.
                    out += value
                    continue
                open_ids.add(key)
                holders.append(value)
                stack.append((iter(value), level - 1))
                break
            out.append(value)
        else:
            stack.pop()
            open_ids.discard(id(holders.pop()))
    return out


def _js_m_push(receiver, *items):
    if _JS_FROZEN and id(receiver) in _JS_FROZEN and isinstance(receiver, list):
        _js_frozen_array("push", receiver, items)
    if type(receiver) in (list, _JS_HOLEY_CLASS):
        # J86-5: `_js_array` passes a list unchanged.
        receiver.extend(items)
        return len(receiver)
    if isinstance(receiver, (dict, _JsProxyBase)):
        # J105-G1CXc: its own or inherited `push`
        return _js_chain_method(receiver, "push", items)
    _js_array("push", receiver).extend(items)
    return len(receiver)


def _js_slice_bound(value, length, default):
    if value is _JS_UNDEFINED:
        return default
    if type(value) is not int:
        # J103-UX2 (e3): ToIntegerOrInfinity (`null` is 0, a string its number, a BigInt throws).
        value = _js_to_integer(value)
        if value in (_js_math.inf, -_js_math.inf):
            return length if value > 0 else 0
    if value < 0:
        return max(length + value, 0)
    return min(value, length)


def _js_m_slice(receiver, start=_JS_UNDEFINED, end=_JS_UNDEFINED):
    # J90-P: a `str` cut at plain int bounds (or to its end): `_js_slice_bound` inline. An ASCII
    # string is its own code units and every cut of it is canonical.
    if type(receiver) is str and type(start) is int and (end is _JS_UNDEFINED or type(end) is int):
        ascii_ = receiver.isascii()
        units = receiver if ascii_ else _js_code_units(receiver)
        length = len(units)
        lo = max(length + start, 0) if start < 0 else min(start, length)
        if end is _JS_UNDEFINED:
            hi = length
        else:
            hi = max(length + end, 0) if end < 0 else min(end, length)
        return units[lo:hi] if ascii_ else _js_from_units(units[lo:hi])
    # J94-8P: a list cut at plain int bounds (or to its end) is Python's own list slice, which
    # clamps an int bound as `_js_slice_bound` does (a negative one counted from the end, then
    # into [0, length]) and answers a new list.
    if type(receiver) is list and type(start) is int and (end is _JS_UNDEFINED or type(end) is int):
        return receiver[start:] if end is _JS_UNDEFINED else receiver[start:end]
    if isinstance(receiver, str):
        # J86: string positions are UTF-16 code units; a cut through a pair leaves a lone surrogate.
        return _js_units_slice(_js_code_units(receiver), start, end)
    if isinstance(receiver, _JsViewBase):
        # J105-VR3: a typed array or an ArrayBuffer (`_binary`): a copy.
        return receiver._js_slice(start, end)
    items = _js_array("slice", receiver)
    length = len(items)
    return items[_js_slice_bound(start, length, 0) : _js_slice_bound(end, length, length)]


def _js_m_charAt(receiver, position=_JS_UNDEFINED):
    """`s.charAt(i)` (J105-VR1): the UTF-16 code unit at `i` as a one-unit string (half of an astral
    character stays a lone surrogate), `''` outside the string (not `undefined`, unlike `s[i]`);
    `i` is ToIntegerOrInfinity (missing or NaN is 0)."""
    text = _js_string_receiver("charAt", receiver)
    index = position if type(position) is int else _js_to_integer(position)
    units = text if text.isascii() else _js_code_units(text)
    return units[index] if 0 <= index < len(units) else ""


def _js_m_join(receiver, separator=_JS_UNDEFINED):
    items = _js_array("join", receiver)
    glue = "," if separator is _JS_UNDEFINED else _js_str(separator)
    return _js_from_units(
        glue.join("" if _js_is_nullish(item) else _js_str(item) for item in items)
    )


def _js_m_entries(receiver):
    if isinstance(receiver, list):
        return _JsLiveIter(_js_array_walk(receiver, 2))
    if isinstance(receiver, _JsMap):
        return _JsLiveIter(iter(receiver))
    if isinstance(receiver, _JsSet):
        return _JsLiveIter(([item, item] for item, _ in _js_live_walk(receiver)))
    if isinstance(receiver, _JsViewBase) and receiver._js_params:
        # J105-NG2: a URLSearchParams (`_url`) answers its own `entries`.
        return receiver._js_method("entries")()
    return _js_chain_method(receiver, "entries", ())


def _js_utf16(text):
    return text.encode("utf-16-be", "surrogatepass")


def _js_sorted_keys(value, compare):
    """J94-4P: `Object.keys(value).sort(compare)`, `compare` an adapter whose row promises
    code-point order (the compiler checks it). A dict whose keys are all `str`s has exactly those
    own keys, which code-point order (`str`'s own `<`; no two keys tie) puts in `sorted`'s order
    whatever order `Object.keys` gave them; anything else is the general lowering."""
    if type(value) is dict and set(_js_b_map(type, value)) <= _JS_STR_ONLY:
        return sorted(value)
    return _js_m_sort(_js_object_keys(value), compare)


def _js_m_sort(receiver, compare=_JS_UNDEFINED, *, _short=7):
    """`.sort`: stable, in place, returns the array; `undefined` last; NaN from `compare` is 0."""
    if type(receiver) is not list and isinstance(receiver, _JsViewBase) and receiver._js_params:
        # J105-NG2: a URLSearchParams (`_url`) sorts its pairs by name and answers `undefined`;
        # J105-NG2X (NG2R m2): a comparator is ignored, as Node ignores it (already evaluated).
        return receiver._js_method("sort")()
    items = _js_array("sort", receiver)
    if _JS_FROZEN and id(items) in _JS_FROZEN:
        _js_frozen_array("sort", items, () if compare is _JS_UNDEFINED else (compare,))
        return items
    present = [item for item in items if item is not _JS_UNDEFINED]
    missing = len(items) - len(present)
    if compare is _JS_UNDEFINED:
        present.sort(key=lambda item: _js_utf16(_js_str(item)))
    elif getattr(compare, "_js_codepoint_order", False) and all(type(x) is str for x in present):
        # J89-5: a comparator that IS code-point order on strings (`cmpCodepoint`'s adapter says
        # so) sorts strings exactly as Python's own `<` on `str` does; both sorts are stable and
        # two strings it ties are equal, so the order is the same and the comparator never runs.
        present.sort()
    else:
        # J90-P2: V8's own sort (`_js_v8_timsort`), so a comparator that is not a consistent order
        # (a NaN key, a comparator of the two values' parity) leaves V8's order, not CPython's.
        compare = _js_loosen(compare, 2)

        def order(left, right):
            result = compare(left, right)
            if type(result) is not int and type(result) is not float:
                # J105-BIX (M2): SortCompare is ToNumber of the answer: a boolean is 1 / 0, a
                # string its number, an object its primitive's, a BigInt V8's TypeError.
                result = _js_to_number(_js_to_primitive(result))
            if result != result:
                return 0
            return result

        _js_v8_timsort(present, order, _short)
    # J105-G1RT3: what the comparator pushed stays after them.
    items[: len(present) + missing] = present + [_JS_UNDEFINED] * missing
    return receiver


def _js_json_quote(text):
    # J95-P: a text with no surrogate is quoted at C speed. `encode_basestring` escapes exactly
    # what the loop below does for it (`"`, `\\`, the five short escapes, every other code below
    # U+0020 as a lowercase `\\u00xx`) and nothing else; `_js_json_stringify`'s list fast path
    # leans on the same equality. A lone surrogate (strict UTF-8 refuses it) takes the loop.
    if text.isascii() or _js_lacks_surrogate(text):
        return _js_json_encode_basestring(text)
    out = ['"']
    for char in text:
        code = ord(char)
        if char == '"':
            out.append('\\"')
        elif char == "\\":
            out.append("\\\\")
        elif char == "\b":
            out.append("\\b")
        elif char == "\f":
            out.append("\\f")
        elif char == "\n":
            out.append("\\n")
        elif char == "\r":
            out.append("\\r")
        elif char == "\t":
            out.append("\\t")
        elif code < 0x20 or 0xD800 <= code <= 0xDFFF:
            out.append(f"\\u{code:04x}")
        else:
            out.append(char)
    out.append('"')
    return "".join(out)


def _js_own_keys(obj):
    """OrdinaryOwnPropertyKeys: array-index keys ascending, then the rest in insertion order."""
    keys = list(obj)
    if not set(_js_b_map(type, keys)) <= _JS_STR_ONLY:
        keys = [key if isinstance(key, str) else _js_str(key) for key in keys]
    # J90-P: an array index is a canonical decimal (`0`, or ASCII digits not starting with `0`),
    # so only a key made of digits can be one; none, and the insertion order stands.
    indices = list(_js_b_filter(str.isascii, _js_b_filter(str.isdigit, keys)))
    if not indices:
        return keys
    # Sorted as text, the ones with a leading `0` come first, before "1"; of those only "0"
    # itself is canonical (and sorts first of them). Numeric order of canonical decimals is
    # length, then text: a second, stable sort by length. A canonical decimal of at most 9
    # digits is below 2^32 - 1.
    indices.sort()
    cut = _js_bisect.bisect_left(indices, "1")
    indices = (["0"] if cut and indices[0] == "0" else []) + indices[cut:]
    if indices and max(_js_b_map(len, indices)) > 9:
        indices = [key for key in indices if int(key) < 2**32 - 1]
    indices.sort(key=len)
    chosen = set(indices)
    return indices + list(_js_itertools.filterfalse(chosen.__contains__, keys))


def _js_json(value, key="", to_json=True):
    """SerializeJSONProperty, no replacer or gap. J105-FMX (M1): an object's `toJSON` is called
    first (`this` the object, `key` its argument as a string), once."""
    if value is None:
        return "null"
    if value is _JS_UNDEFINED or callable(value):
        return None
    if isinstance(value, bool):
        return "true" if value else "false"
    if isinstance(value, (int, float)):
        value = _js_num(value)
        if isinstance(value, float) and not _js_math.isfinite(value):
            return "null"
        return _js_num_str(value)
    if isinstance(value, str):
        return _js_json_quote(value)
    kind = type(value)
    if kind is _JsSymbol:
        # J105-RF1: a symbol value is skipped as a function is (`null` in an array).
        return None
    if isinstance(value, list):
        parts = [_js_json(item, index) for index, item in enumerate(value)]
        return "[" + ",".join("null" if part is None else part for part in parts) + "]"
    if to_json and (type(value) is not dict or "toJSON" in value) and (method := _js_to_json_of(value)) is not None:
        return _js_json(_js_call_this(method, value, (key if type(key) is str else str(key),)), key, False)
    if isinstance(value, (_JsMap, _JsSet, _JsWeakMap, _JsWeakSet, _JsWeakRef, _JsRegExp)):
        return _js_regexp_bare(value, "JSON") or "{}" if type(value) is _JsRegExp else "{}"
    if isinstance(value, _JsViewBase):
        return value._js_json_text()
    if kind is not dict and ((kind is _JsObj and value._js_side is not None) or isinstance(value, _JS_OBJECT_CLASS)):
        # J105-RF1 (3.3, o18, o75): a side record's or class instance's own keys.
        if "_object" not in _JS_LOADED:
            _js_submodule("_object")
        return _js_ob_json_own(value)
    if isinstance(value, dict):
        lookup = {key if isinstance(key, str) else _js_str(key): key for key in value}
        parts = []
        for key in _js_own_keys(value):
            part = _js_json(value[lookup[key]], key)
            if part is not None:
                parts.append(_js_json_quote(key) + ":" + part)
        return "{" + ",".join(parts) + "}"
    if isinstance(value, _JsProxyBase):
        # J105-RF2 (7.1, o58): through the proxy's traps.
        return value._px_json()
    if getattr(type(value), "_js_unwrap", None) is not None and not isinstance(value._js_unwrap(), _JsBigInt):
        # J105-RF2 (5.6): a String, Number or Boolean wrapper is its primitive.
        return _js_json(value._js_unwrap())
    if isinstance(value, _JsBigInt):
        # J105-BI1: SerializeJSONProperty step 10, as the indented form raises it.
        raise _JsTypeError("Do not know how to serialize a BigInt")
    raise TypeError(f"crabpot: JSON.stringify of {type(value).__name__} is outside the subset")


def _js_to_json_of(value):
    """J105-FMX (M1): a plain object's or compiled instance's callable `toJSON`, else `None`.
    J105-PMX (PMR B5): a promoted object's own or inherited one, read with [[Get]]."""
    if type(value) is _JsObj and (value._js_side is not None or value._js_proto is not _JS_OBJECT_PROTOTYPE):
        method = _js_get(value, "toJSON")
    elif isinstance(value, dict):
        method = value.get("toJSON")
    elif isinstance(value, _JS_OBJECT_CLASS):
        return _js_own_callable(value, "toJSON")
    else:
        return None
    return method if callable(method) else None


_JS_JSON_PLAIN: _Final = frozenset({str, bool, type(None), int, list})
_JS_FLAT_PLAIN: _Final = frozenset({str, bool, type(None), int, dict, float})


def _js_json_plain(values):
    """J90-PF: whether every value of `values` (a list) is a string, a boolean, null, a safe int
    (within 2^53) or a list of such, at any depth (64 levels at most, and no list twice in one
    level, so a list holding itself answers False and each level holds distinct lists). Checked a
    level at a time over all the values at once, at C speed. For such a
    value `json.dumps(..., ensure_ascii=False, separators=(",", ":"))` writes `_js_json`'s text
    but for a lone surrogate, which `_js_json_quote` escapes and `json.dumps` keeps (the caller
    checks the text for one): the same escapes (`\\"`, `\\\\`, `\\b\\f\\n\\r\\t`, `\\u00xx` for
    the other controls, lower-case hex), every other character as it is, `true` / `false` /
    `null`, an int's digits. A float (JS spells numbers its own way), a dict (JS orders an
    index-like key first), anything else answers False."""
    for _ in range(64):
        kinds = set(_js_b_map(type, values))
        if not kinds <= _JS_JSON_PLAIN:
            return False
        if int in kinds:
            ints = values if kinds == _JS_INT_ONLY else [v for v in values if type(v) is int]
            if not (_JS_SAFE_MIN <= min(ints) and max(ints) <= _JS_SAFE_MAX):
                return False
        if list not in kinds:
            return True
        lists = [v for v in values if type(v) is list]
        if len(set(_js_b_map(id, lists))) != len(lists):
            return False
        values = list(_js_itertools.chain.from_iterable(lists))
    return False


# J95-P: `json.dumps(value, ensure_ascii=False, separators=(",", ":"))` builds this same encoder
# on every call (any non-default argument does); held once, the text is the same.
_JS_JSON_ENCODER: _Final = _js_jsonlib.JSONEncoder(ensure_ascii=False, separators=(",", ":"))
_js_json_encode_basestring: _Final = _js_jsonlib.encoder.encode_basestring


def _js_json_stringify(value):
    """`JSON.stringify(value)`, byte for byte, for JSON-shaped values (and `undefined`)."""
    # J90-PF: a list of plain values (`_js_json_plain`) at C speed; a text holding a lone
    # surrogate (which strict UTF-8 refuses) is `_js_json`'s, which escapes it as JS does.
    if type(value) is list and _js_json_plain(value):
        text = _JS_JSON_ENCODER.encode(value)
        try:
            text.encode("utf-8")
        except _js_b_UnicodeEncodeError:
            pass
        else:
            return text
    try:
        text = _js_json(value)
    except _js_b_RecursionError:
        # J105-GF6: a cycle is the TypeError JS throws; a value that is only too deep, a loud stop.
        text = _js_json_full(value, None, "")
    return _JS_UNDEFINED if text is None else text


# ---------------------------------------------------------------- J86: strings as UTF-16

_JS_SURROGATE: _Final = _js_re.compile("[\\ud800-\\udfff]")
# J90-P7: no lone surrogate is spelled as a literal (mypyc writes literals as UTF-8, which has none).
_JS_LEAD_MIN: _Final = chr(0xD800)
_JS_LEAD_MAX: _Final = chr(0xDBFF)
_JS_TRAIL_MIN: _Final = chr(0xDC00)
_JS_TRAIL_MAX: _Final = chr(0xDFFF)


def _js_lacks_surrogate(text):
    """J94-4P: `_JS_SURROGATE.search(text) is None`: whether `text` holds no code point in
    U+D800..U+DFFF. Python's strict UTF-8 encoder refuses exactly those (`UnicodeEncodeError`) and
    encodes every other code point, and it runs several times faster than the regex scan."""
    try:
        text.encode("utf-8")
    except _js_b_UnicodeEncodeError:
        return False
    return True


def _js_from_units(text):
    """The canonical spelling of a JS string held as code units: every lead surrogate followed by a
    trail surrogate joined into its astral character, lone surrogates kept. Two halves that meet by
    concatenation form one character in JS, so they must here too."""
    if text.isascii() or _js_lacks_surrogate(text):
        return text
    return text.encode("utf-16-le", "surrogatepass").decode("utf-16-le", "surrogatepass")


def _js_cat(left, right):
    """`left + right` on two strings: a lead surrogate ending `left` and a trail surrogate starting
    `right` become one astral character, as two UTF-16 halves do in JS."""
    if (
        left
        and right
        and _JS_LEAD_MIN <= left[-1] <= _JS_LEAD_MAX
        and _JS_TRAIL_MIN <= right[0] <= _JS_TRAIL_MAX
    ):
        return _js_from_units(left + right)
    return left + right


def _js_to_integer(value):
    """ToIntegerOrInfinity: NaN is 0, a fraction truncates toward zero, an infinity stays."""
    value = _js_to_number(_js_to_primitive(value))
    if value != value:
        return 0
    if value in (_js_math.inf, -_js_math.inf):
        return value
    return int(value)


def _js_m_codePointAt(receiver, position=_JS_UNDEFINED):
    if not isinstance(receiver, str):
        raise _js_outside("codePointAt", receiver)
    units = _js_code_units(receiver)
    # J86-5: a plain int inside the exact range is its own ToIntegerOrInfinity.
    if type(position) is int and _JS_SAFE_MIN <= position <= _JS_SAFE_MAX:
        index = position
    else:
        index = _js_to_integer(position)
    if not 0 <= index < len(units):
        return _JS_UNDEFINED
    first = ord(units[index])
    if 0xD800 <= first <= 0xDBFF and index + 1 < len(units):
        second = ord(units[index + 1])
        if 0xDC00 <= second <= 0xDFFF:
            return 0x10000 + ((first - 0xD800) << 10) + (second - 0xDC00)
    return first


def _js_from_code_point(*points):
    """`String.fromCodePoint`: each argument an integer in 0..0x10FFFF, else RangeError."""
    out = []
    for point in points:
        if type(point) is int and 0 <= point <= 0x10FFFF:
            # J86-5: the one shape the check below passes without converting anything.
            out.append(chr(point))
            continue
        number = _js_to_number(_js_to_primitive(point))
        if not (
            _js_is_number(number)
            and number == number
            and number not in (_js_math.inf, -_js_math.inf)
            and number == int(number)
            and 0 <= number <= 0x10FFFF
        ):
            raise _JsRangeError(f"Invalid code point {_js_str(number)}")
        out.append(chr(int(number)))
    return _js_from_units("".join(out))


def _js_string_receiver(method, receiver):
    if not isinstance(receiver, str):
        raise _js_outside(method, receiver)
    return receiver


# ADLC B3 (#27, owner ruling 2026-12-18): ICU's root collation for ASCII, as Node 26.13.0's
# default locale (`en-US`) answers it: C0 controls and DEL are ignorable; every other character
# has the primary weight of its place below, a letter's upper case the same one as its lower case.
_JS_COLLATION_ORDER: _Final = (
    "\t\n\x0b\x0c\r _-,;:!?.'\"()[]{}@*/\\&#%`^+<=>|~$0123456789abcdefghijklmnopqrstuvwxyz"
)
_JS_COLLATION_PRIMARY: _Final = {ch: i + 1 for i, ch in enumerate(_JS_COLLATION_ORDER)}
_JS_COLLATION_PRIMARY.update(
    {ch.upper(): _JS_COLLATION_PRIMARY[ch] for ch in "abcdefghijklmnopqrstuvwxyz"}
)


def _js_m_localeCompare(receiver, that):
    """ADLC B3 (#27, owner ruling 2026-12-18): `s.localeCompare(t)` with no locales or options:
    -1, 0 or 1 by ICU's root collation, level by level: the primary weights of both strings
    (ignorables skipped), then the case of each letter (lower case first). A string outside ASCII
    is refused at run time: its order needs ICU's full tables, which the subset does not carry."""
    text = _js_string_receiver("localeCompare", receiver)
    other = that if isinstance(that, str) else _js_str(that)
    if not (text.isascii() and other.isascii()):
        raise TypeError("crabpot: localeCompare of text outside ASCII is outside the subset")
    primary = _JS_COLLATION_PRIMARY
    a = [primary[ch] for ch in text if ch in primary]
    b = [primary[ch] for ch in other if ch in primary]
    if a == b:
        a = [ch.isupper() for ch in text if ch in primary]
        b = [ch.isupper() for ch in other if ch in primary]
    if a == b:
        return 0
    return -1 if a < b else 1


def _js_m_indexOf(receiver, search, position=_JS_UNDEFINED):
    """`s.indexOf(search, position)` in UTF-16 code units (strings only). J89-2: also
    `buf.indexOf(byte, offset)` on a Buffer, `byte` a number. J93-3: also `a.indexOf(x, from)` on
    an array: the first index at or after `from` (ToIntegerOrInfinity; negative from the end,
    clamped at 0; +Infinity finds nothing) whose element is `===` to `x` (so NaN is never found
    and `1` is not `true`), else -1."""
    # J103-D7: an ASCII `str` is its own code units, and a needle that is not ASCII is found in it
    # nowhere, as its units are not; a missing position is 0 and an int one is clamped into
    # [0, length] (an int past 2**53 rounds to a double that clamps to the same end).
    if type(receiver) is str and type(search) is str and receiver.isascii():
        if position is _JS_UNDEFINED:
            return receiver.find(search)
        if type(position) is int:
            return receiver.find(search, min(max(position, 0), len(receiver)))
    if isinstance(receiver, _JS_BYTES):
        return _js_buffer_index_of(receiver, search, position)
    if not isinstance(receiver, str):
        if type(receiver) is not list:
            receiver = _js_array("indexOf", receiver)
        length = len(receiver)
        start = _js_to_integer(position)
        if start == _js_math.inf:
            return -1
        if start < 0:
            start = max(length + start, 0)
        for index in range(int(start), length):
            if _js_strict_eq(receiver[index], search):
                return index
        return -1
    units = _js_code_units(receiver)
    needle = _js_code_units(_js_str(search))
    start = min(max(_js_to_integer(position), 0), len(units))
    return units.find(needle, int(start))


def _js_m_lastIndexOf(receiver, search, position=_JS_UNDEFINED):
    """`s.lastIndexOf(search, position)` in UTF-16 code units; a NaN or missing position is
    +Infinity. J94-5: `buf.lastIndexOf(byte, offset)` on a Buffer, `byte` a number."""
    if isinstance(receiver, _JS_BYTES):
        return _js_buffer_last_index_of(receiver, search, position)
    units = _js_code_units(_js_string_receiver("lastIndexOf", receiver))
    needle = _js_code_units(_js_str(search))
    number = _js_to_number(_js_to_primitive(position))
    start = _js_math.inf if number != number else _js_to_integer(number)
    start = int(min(max(start, 0), len(units)))
    return units.rfind(needle, 0, start + len(needle))


def _js_pad(method, receiver, length, fill, at_start):
    units = _js_code_units(_js_string_receiver(method, receiver))
    target = _js_to_integer(length)
    if target <= len(units):
        return receiver
    filler = " " if fill is _JS_UNDEFINED else _js_code_units(_js_str(fill))
    if filler == "":
        return receiver
    need = int(target) - len(units)
    padding = (filler * (need // len(filler) + 1))[:need]
    return _js_from_units(padding + units if at_start else units + padding)


def _js_m_padStart(receiver, length, fill=_JS_UNDEFINED):
    return _js_pad("padStart", receiver, length, fill, True)


def _js_m_padEnd(receiver, length, fill=_JS_UNDEFINED):
    return _js_pad("padEnd", receiver, length, fill, False)


def _js_m_repeat(receiver, count=_JS_UNDEFINED):
    text = _js_string_receiver("repeat", receiver)
    times = _js_to_integer(count)
    if times < 0 or times == _js_math.inf:
        raise _JsRangeError(
            f"Invalid count value: {_js_str(_js_to_number(_js_to_primitive(count)))}"
        )
    return _js_from_units(text * int(times))


# J105-PY2: `toLowerCase()` is Unicode 17.0's, Node 26.13's (ICU). The lowercase mapping, Case_Ignorable,
# Cased and the combining classes of Unicode 17.0 are tables of the `_unidata` submodule (4 to 7, written
# by `scripts/gen-unidata.py` from Python 3.15.2; earlier, J88-2 / J89-7 / J95-4, hand-measured deltas
# against CPython 3.11 to 3.14, which left CPython 3.10's Unicode 13.0 answers in place). A CPython whose
# Unicode is 17.0.0 lowers and normalizes as Node does by itself: it loads `_unidata` only for the
# Final_Sigma of a U+03A3. An older one loads it at its first non-ASCII `toLowerCase()` or `normalize()`
# and keeps the code points whose answer it would get wrong (the lowercase or combining class of every one
# of them is in the table: Unicode only adds case pairs and never changes an assigned character's
# combining class; tests/dr_core_unicode.rs holds every code point to Node on 3.10, 3.12 and 3.15).
_JS_UNICODE_PINNED: _Final = "17.0.0"
_JS_LOWER: list = []
_JS_SIGMA: list = []


def _js_lower_fix():
    """`[table, search]`: the code points this CPython lowers otherwise than Unicode 17.0 as a
    `str.translate` table of their 17.0 lowercase, and the `search` of a class of them (None when
    there are none: always on a CPython whose Unicode is 17.0.0, which loads nothing)."""
    if not _JS_LOWER:
        fix = {}
        if _js_unicodedata.unidata_version != _JS_UNICODE_PINNED:
            for cp, low in _js_module_getattr("_js_unidata_table")(4).items():
                if chr(cp).lower() != chr(low):
                    fix[cp] = low
        ranges: list = []
        for cp in sorted(fix):
            if ranges and ranges[-1][1] == cp - 1:
                ranges[-1][1] = cp
            else:
                ranges.append([cp, cp])
        # J89-7b: a class of ranges (one of many single astral code points is slower to search than
        # `str.translate`), so a string without one never pays for `translate`.
        found = "".join(chr(lo) if lo == hi else chr(lo) + "-" + chr(hi) for lo, hi in ranges)
        # J105-PY2X: one atomic publish (a slice assignment), never two appends: threads racing this first
        # load must not leave a half-built or doubled table behind.
        _JS_LOWER[:] = (fix, _js_re.compile("[" + found + "]").search if fix else None)
    return _JS_LOWER


def _js_sigma_class(ch):
    """Unicode 17.0's class of `ch` for the Final_Sigma walk: 1 Case_Ignorable, 2 Cased (and not
    Case_Ignorable), 0 neither (`_unidata` tables 5 and 6, whatever this CPython's Unicode is)."""
    if not _JS_SIGMA:
        table = _js_module_getattr("_js_unidata_table")
        cased_ignorable, cased = table(5), table(6)
        # one atomic publish (J105-PY2X)
        _JS_SIGMA[:] = (cased_ignorable, cased)
    c = ord(ch)
    if _js_bisect.bisect_right(_JS_SIGMA[0], c) % 2:
        return 1
    return 2 if _js_bisect.bisect_right(_JS_SIGMA[1], c) % 2 else 0


def _js_final_sigma(text, at):
    """Unicode's Final_Sigma for the U+03A3 at `at`: a Cased code point before it, past any
    Case_Ignorable ones, and none after it, past the same."""
    j = at - 1
    while j >= 0 and _js_sigma_class(text[j]) == 1:
        j -= 1
    if j < 0 or _js_sigma_class(text[j]) != 2:
        return False
    j = at + 1
    while j < len(text) and _js_sigma_class(text[j]) == 1:
        j += 1
    return j == len(text) or _js_sigma_class(text[j]) != 2


def _js_lower_no_sigma(text):
    """`toLowerCase()` of text holding no U+03A3: context-free on both sides, so the fixes first."""
    fix, search = _js_lower_fix()
    if search is not None and search(text) is not None:
        text = text.translate(fix)
    return text.lower()


def _js_m_toLowerCase(receiver):
    """`s.toLowerCase()`: full Unicode lowercase mapping, Final_Sigma included. Outside U+03A3
    both sides lower one code point at a time, and `str.lower()` is Node's answer for every one
    but the ones `_js_lower_fix` maps first. Each U+03A3 is lowered here, by the Final_Sigma walk
    over Unicode 17.0's classes (J89-7b: never refused; J105-PY2: 0 answers apart from Node 26.13
    over every code point alone and in four sigma contexts, on CPython 3.10, 3.12 and 3.15)."""
    text = _js_string_receiver("toLowerCase", receiver)
    if text.isascii():
        return text.lower()
    if "\u03a3" not in text:
        return _js_lower_no_sigma(text)
    parts = text.split("\u03a3")
    out = [_js_lower_no_sigma(parts[0])]
    at = len(parts[0])
    last = len(parts) - 1
    for i in range(1, last + 1):
        part = parts[i]
        if part:
            out.append("\u03c2" if _js_final_sigma(text, at) else "\u03c3")
            out.append(_js_lower_no_sigma(part))
        elif i < last:
            # #334: the next code point is another U+03A3, which is Cased (class 2), so this one
            # is not final: no walk, no class lookup. All-U+03A3 text was ~80x `str.lower()`
            # through the walk.
            out.append("\u03c3")
        else:
            out.append("\u03c2" if _js_final_sigma(text, at) else "\u03c3")
        at += 1 + len(part)
    return "".join(out)


def _js_m_toUpperCase(receiver):
    """`s.toUpperCase()`: ASCII here, any other text by Unicode 17.0's mapping (`_unidata`)."""
    text = _js_string_receiver("toUpperCase", receiver)
    return text.upper() if text.isascii() else _js_helper("_js_unidata_upper")(text)


def _js_m_replace(receiver, pattern, replacement):
    """`s.replace(pattern, replacement)`: a string pattern replaces its first occurrence, a regex
    its first match, a `g` regex every match; matching runs over UTF-16 code units. The
    replacement is a function (called with Node's arguments), or anything else through ToString and
    GetSubstitution (DR-TX1)."""
    text = _js_string_receiver("replace", receiver)
    if isinstance(pattern, _JsRegExp):
        return _js_regexp_replace(pattern, text, replacement)
    if type(pattern) is not str and type(pattern) is not int and not _js_is_primitive(pattern):
        return _js_helper("_js_member_by")("replace", text, pattern, replacement)
    needle = _js_code_units(_js_str(pattern))
    plan = _js_replacement_plan(replacement, 0, False)
    units = _js_code_units(text)
    at = units.find(needle)
    if at == -1:
        return text
    return _js_replace_build(text, units, [(at, at + len(needle), [], None)], plan)


def _js_replacement_plan(replacement, ncaps, named):
    """DR-TX1: what a `replace` / `replaceAll` replacement is, decided before any search runs (JS
    reads the callable test, then ToString, first): `("fn", f)` for a function, `("lit", units)`
    for text with no `$`, else `("tpl", parts)`, the GetSubstitution template of `ncaps` captures
    (`named`: the pattern has named groups). A class is refused (JS throws; Python would build)."""
    if callable(replacement):
        if isinstance(replacement, type):
            raise TypeError("crabpot: a class as a replacement function is outside the subset")
        return ("fn", replacement)
    text = _js_code_units(_js_str(replacement))
    if "$" not in text:
        return ("lit", text)
    return ("tpl", _js_replacement_parts(text, ncaps, named))


def _js_replacement_parts(template, ncaps, named):
    """GetSubstitution as V8 reads `template` (code units): a list of literal `str`, capture
    numbers (`int`) and `(kind,)` / `("n", name)` tuples. `$n` / `$nn` stand only for a capture
    that exists (the two-digit form tried first), `$<` is literal unless the pattern has named
    groups and a closing `>`; anything else after `$` leaves the `$` as it is."""
    parts = []
    lit = []
    size = len(template)
    at = 0
    while True:
        dollar = template.find("$", at)
        if dollar < 0:
            lit.append(template[at:])
            break
        lit.append(template[at:dollar])
        nxt = template[dollar + 1] if dollar + 1 < size else ""
        if nxt == "$":
            lit.append("$")
            at = dollar + 2
        elif nxt in ("&", "`", "'"):
            parts.append("".join(lit))
            lit = []
            parts.append((nxt,))
            at = dollar + 2
        elif nxt and "0" <= nxt <= "9":
            one = ord(nxt) - 48
            after = template[dollar + 2] if dollar + 2 < size else ""
            two = one * 10 + ord(after) - 48 if after and "0" <= after <= "9" else 0
            if 1 <= two <= ncaps:
                parts.append("".join(lit))
                lit = []
                parts.append(two)
                at = dollar + 3
            elif 1 <= one <= ncaps:
                parts.append("".join(lit))
                lit = []
                parts.append(one)
                at = dollar + 2
            else:
                lit.append("$")
                at = dollar + 1
        elif nxt == "<" and named and template.find(">", dollar + 2) >= 0:
            close = template.find(">", dollar + 2)
            parts.append("".join(lit))
            lit = []
            parts.append(("n", template[dollar + 2 : close]))
            at = close + 1
        else:
            lit.append("$")
            at = dollar + 1
    parts.append("".join(lit))
    return parts


def _js_expand_replacement(parts, units, start, end, caps, groups):
    # The text of a template for the match `units[start:end]` with captures `caps` (code units, or
    # `None` for one that did not take part) and `groups` (name -> code units or `None`).
    out = []
    for part in parts:
        if type(part) is str:
            out.append(part)
        elif type(part) is int:
            capture = caps[part - 1]
            if capture is not None:
                out.append(capture)
        else:
            kind = part[0]
            if kind == "&":
                out.append(units[start:end])
            elif kind == "`":
                out.append(units[:start])
            elif kind == "'":
                out.append(units[end:])
            else:
                # the template is a string of code units, the group names are code points: a name
                # outside the BMP is a surrogate pair in the template (DR-T14F1 C1)
                value = groups.get(_js_from_units(part[1])) if groups is not None else None
                if value is not None:
                    out.append(value)
    return "".join(out)


def _js_takes(function):
    # How many arguments `function` takes; `None`: all (a rest parameter, a builtin, a class).
    skip = 0
    if type(function) is _JS_BOUND_METHOD:
        function = function.__func__
        skip = 1
    elif type(function) is _js_functools.partial and not function.args:
        # J105-FM3: one given its `this`
        function = function.func
    code = function.__code__ if type(function) is _JS_FN else _js_code(function)
    return None if code is None or code.co_flags & 4 else max(code.co_argcount - skip, 0)


def _js_call_loose(function, args):
    # DR-TX1F1 (M1): calls `function` as JS does: `undefined` for a parameter the call did not
    # pass, an argument it did not declare dropped (`_js_takes`).
    fn = function.__func__ if type(function) is _JS_BOUND_METHOD else function
    if type(fn) is _JS_FN:
        code = fn.__code__
        size = None if code.co_flags & 4 else code.co_argcount - (fn is not function)
    else:
        size = _js_takes(function)
    if size is not None:
        if len(args) > size:
            args = args[:size]
        elif len(args) < size:
            args = [*args, *([_JS_UNDEFINED] * (size - len(args)))]
    return function(*args)


def _js_loosen(function, count):
    # DR-T13: `function` as a callback slot that passes `count` arguments calls it (JS's own
    # arity rule, `_js_call_loose` once per slot instead of once per call): as it is when it takes
    # `count` or all (`_js_takes`), else wrapped to be padded with `undefined` or cut.
    size = _js_takes(function)
    if size is None or size == count:
        return function
    # J105-FM2 (FM1 spec 10.1): the cut is computed once per slot, not read again per call.
    if size < count:

        def cut(*args):
            if len(args) >= size:
                return function(*args[:size])
            return _js_call_loose(function, args)

        return cut

    def pad(*args):
        if len(args) <= size:
            return function(*args, *((_JS_UNDEFINED,) * (size - len(args))))
        return function(*args[:size])

    return pad


def _js_replace_build(text, units, hits, plan):
    """DR-TX1: the string `replace` / `replaceAll` make of `text` from `hits`, each
    `(start, end, caps, groups)` over `units` (the matches are all found before any replacer
    runs). A function sees `(match, ...captures, position, string[, groups])`; its answer goes
    through ToString. A hit that starts before the end of the last one is called for and then
    skipped, as the spec orders it."""
    kind, value = plan
    if kind == "lit" and not hits:
        return text
    pieces = []
    at = 0
    for start, end, caps, groups in hits:
        if kind == "fn":
            args = [_js_from_units(units[start:end])]
            args.extend(_JS_UNDEFINED if one is None else _js_from_units(one) for one in caps)
            args.append(start)
            args.append(text)
            if groups is not None:
                args.append(
                    _JsNullProto(
                        (name, _JS_UNDEFINED if one is None else _js_from_units(one))
                        for name, one in groups.items()
                    )
                )
            replaced = _js_code_units(_js_str(_js_call_loose(value, args)))
        elif kind == "lit":
            replaced = value
        else:
            replaced = _js_expand_replacement(value, units, start, end, caps, groups)
        if start >= at:
            pieces.append(units[at:start])
            pieces.append(replaced)
            at = end
    pieces.append(units[at:])
    return _js_from_units("".join(pieces))


@_mypyc_attr(native_class=False)
class _JsMatchArray(list):
    """What `re.exec(s)` returns: the match and its groups (`undefined` for one that did not take
    part), plus `index` (a UTF-16 position) and `input`."""

    __slots__ = ("index", "input", "groups", "indices")


# J90-P7: compiled, `isinstance(x, C)` of a non-native class C tests the exact type only (mypyc
# 2.4.1 takes it for a native one), so it misses every subclass; through a `type` variable it is
# the builtin. The runtime's isinstance of these classes reads these variables.
_JS_MATCH_ARRAY_CLASS: type = _JsMatchArray


def _js_m_exec(receiver, text):
    if isinstance(receiver, _JsRegExp):
        return _js_regexp_exec(receiver, text)
    raise _js_outside("exec", receiver)


class _JsRegExp:
    """A RegExp object made by `new RegExp(...)`: its shared `program`, its own `lastIndex`
    (`last_index`, as written) and its expandos (`props`, J105-PMX; `None` while it has none)."""

    __slots__ = ("program", "last_index", "props")

    def __init__(self, program):
        self.program = program
        self.last_index = 0
        self.props = None


# DR10: V8's plain-search `split` runs only while the regex's own `lastIndex` is a Smi >= 0 (an
# integer in 0..2**31-1, never -0); any other value sends it to the spec's sticky splitter.
_JS_SMI_MAX: _Final = 2**31 - 1


def _js_m_reverse(receiver):
    items = _js_array("reverse", receiver)
    if _JS_FROZEN and id(items) in _JS_FROZEN:
        _js_frozen_array("reverse", items, ())
        return items
    items.reverse()
    return receiver


def _js_m_pop(receiver):
    if isinstance(receiver, _JsProxyBase):
        # J105-RFX (RFR B3)
        return _js_px_array_method(receiver, "pop", ())
    items = _js_array("pop", receiver)
    if _JS_FROZEN and id(items) in _JS_FROZEN:
        _js_frozen_array("pop", items, ())
    return items.pop() if items else _JS_UNDEFINED


def _js_m_filter(receiver, callback):
    items = _js_array("filter", receiver)
    callback = _js_loosen(callback, 3)
    out = []
    for index in range(len(items)):
        if index < len(items):
            item = items[index]
            if _js_truthy(callback(item, index, receiver)):
                out.append(item)
    return out


# ---------------------------------------------------------------- J86: numbers

_JS_INFINITY: _Final = _js_math.inf
_JS_NAN: _Final = _js_math.nan


def _js_double_out(value):
    """A float result back in the int-when-exact spelling: an integral finite value within 2^53
    becomes an `int`, except -0, which only a float can hold."""
    # J89-2: the common case first, the same test in a cheaper order (a non-integral float, NaN
    # and the infinities are not `is_integer()`).
    if type(value) is float:
        if not value.is_integer() or not -9007199254740992.0 <= value <= 9007199254740992.0:
            return value
        if value == 0 and _js_math.copysign(1.0, value) < 0:
            return value
        return int(value)
    if (
        isinstance(value, float)
        and value == value
        and value not in (_js_math.inf, -_js_math.inf)
        and value.is_integer()
        and abs(value) <= 2**53
        and not (value == 0 and _js_math.copysign(1.0, value) < 0)
    ):
        return int(value)
    return value


def _js_to_numeric(value):
    """ToNumeric: a BigInt stays one, anything else is ToNumber of its primitive."""
    value = _js_to_primitive(value)
    if isinstance(value, _JsBigInt):
        return value
    return _js_to_number(value)


def _js_mix_error():
    return _JsTypeError("Cannot mix BigInt and other types, use explicit conversions")


def _js_bigint_operands(left, right):
    left, right = _js_to_numeric(left), _js_to_numeric(right)
    if not (isinstance(left, _JsBigInt) and isinstance(right, _JsBigInt)):
        raise _js_mix_error()
    return left.value, right.value


def _js_float_pair(left, right):
    return float(_js_num(left)), float(_js_num(right))


def _js_mul(left, right):
    """`left * right`: numbers as doubles (the sign of a zero kept), two BigInts exactly."""
    # J89-2: the general path's answer for two floats, or two non-zero ints in the exact range.
    kind = type(left)
    if kind is float and type(right) is float:
        product = left * right
        # J89-3: a product that is not integral (NaN and the infinities included) is what
        # `_js_double_out` returns unchanged.
        if not product.is_integer():
            return product
        return _js_double_out(product)
    if (
        kind is int
        and type(right) is int
        and _JS_SAFE_MIN <= left <= _JS_SAFE_MAX
        and _JS_SAFE_MIN <= right <= _JS_SAFE_MAX
    ):
        if left and right:
            return _js_num(left * right)
        # J94-8P: a zero factor is the general path's `_js_double_out(float(left) * float(right))`:
        # -0.0 when the other factor is negative, else 0.
        return -0.0 if left < 0 or right < 0 else 0
    # J103-D7: a float and a safe int, either order, are their own ToNumeric and `_js_num`; their
    # product is the last lines' `_js_double_out(float(left) * float(right))` (the first branch's
    # shortcut for a product that is not integral).
    kind_r = type(right)
    if (kind is float and (kind_r is int and _JS_SAFE_MIN <= right <= _JS_SAFE_MAX)) or (
        kind_r is float and (kind is int and _JS_SAFE_MIN <= left <= _JS_SAFE_MAX)
    ):
        product = float(left) * float(right)
        if not product.is_integer():
            return product
        return _js_double_out(product)
    left, right = _js_to_numeric(left), _js_to_numeric(right)
    if isinstance(left, _JsBigInt) or isinstance(right, _JsBigInt):
        a, b = _js_bigint_operands(left, right)
        return _JsBigInt(a * b)
    left, right = _js_num(left), _js_num(right)
    if type(left) is int and type(right) is int and left != 0 and right != 0:
        return _js_num(left * right)
    a, b = _js_float_pair(left, right)
    return _js_double_out(a * b)


def _js_sub(left, right):
    """`left - right` where an operand may be any value (J105-OPX, `o.k -= v`): ToNumeric of each
    side, left first; two BigInts exactly, a BigInt and a number JS's TypeError; else the
    subtraction of the two doubles (a zero's sign kept, -0 - 0 is -0)."""
    # J105-FX3 row 4: the general binary `-` comes here too. Two numbers that are floats or ints in
    # the exact range are their own ToNumeric and `_js_num`: the general path's answer, without it
    # (two ints subtract exactly; a float difference is `_js_double_out`'s, inline).
    kind, other = type(left), type(right)
    if kind is int and _JS_SAFE_MIN <= left <= _JS_SAFE_MAX:
        if other is int and _JS_SAFE_MIN <= right <= _JS_SAFE_MAX:
            return _js_num(left - right)
        fast = other is float
    else:
        fast = kind is float and (
            other is float or other is int and _JS_SAFE_MIN <= right <= _JS_SAFE_MAX
        )
    if fast:
        difference = left - right
        if not difference.is_integer() or not (
            -9007199254740992.0 <= difference <= 9007199254740992.0
        ):
            return difference
        if difference == 0 and _js_math.copysign(1.0, difference) < 0:
            return difference
        return int(difference)
    left, right = _js_to_numeric(left), _js_to_numeric(right)
    if isinstance(left, _JsBigInt) or isinstance(right, _JsBigInt):
        a, b = _js_bigint_operands(left, right)
        return _JsBigInt(a - b)
    return _js_num(_js_num(left) - _js_num(right))


def _js_div(left, right):
    """`left / right`: IEEE division of the two doubles, so `1 / 0` is Infinity and `0 / 0` NaN;
    two BigInts divide truncating toward zero and a BigInt zero divisor is a RangeError."""
    kind, other = type(left), type(right)
    # J94-8P: two ints in the exact range, the divisor positive and dividing the dividend: the
    # quotient, which IEEE division of the two (each exact as a double) answers exactly and
    # `_js_double_out` makes that int (+0 for a zero dividend: the divisor is positive).
    if (
        kind is int
        and other is int
        and 0 < right <= _JS_SAFE_MAX
        and _JS_SAFE_MIN <= left <= _JS_SAFE_MAX
        and left % right == 0
    ):
        return left // right
    # J89-2: the general path's answer for two numbers that are floats or ints in the exact range,
    # the divisor not zero.
    if (
        (kind is float or (kind is int and _JS_SAFE_MIN <= left <= _JS_SAFE_MAX))
        and (other is float or (other is int and _JS_SAFE_MIN <= right <= _JS_SAFE_MAX))
        and right != 0
    ):
        return _js_double_out(float(left) / float(right))
    left, right = _js_to_numeric(left), _js_to_numeric(right)
    if isinstance(left, _JsBigInt) or isinstance(right, _JsBigInt):
        a, b = _js_bigint_operands(left, right)
        if b == 0:
            raise _JsRangeError("Division by zero")
        quotient = abs(a) // abs(b)
        return _JsBigInt(quotient if (a < 0) == (b < 0) else -quotient)
    a, b = _js_float_pair(left, right)
    if b == 0:
        if a == 0 or a != a:
            return _js_math.nan
        negative = (_js_math.copysign(1.0, a) < 0) != (_js_math.copysign(1.0, b) < 0)
        return -_js_math.inf if negative else _js_math.inf
    return _js_double_out(a / b)


def _js_mod(left, right):
    """`left % right`: the remainder takes the sign of the dividend (a zero result keeps it, so
    `-4 % 2` is -0); a zero divisor or an infinite dividend is NaN. BigInts exactly."""
    # J89-2: a non-negative int over a positive one, both in the exact range: Python's `%` is the
    # remainder the general path's `fmod` computes exactly.
    if (
        type(left) is int
        and type(right) is int
        and 0 <= left <= _JS_SAFE_MAX
        and 0 < right <= _JS_SAFE_MAX
    ):
        return left % right
    left, right = _js_to_numeric(left), _js_to_numeric(right)
    if isinstance(left, _JsBigInt) or isinstance(right, _JsBigInt):
        a, b = _js_bigint_operands(left, right)
        if b == 0:
            raise _JsRangeError("Division by zero")
        rest = abs(a) % abs(b)
        return _JsBigInt(-rest if a < 0 else rest)
    a, b = _js_float_pair(left, right)
    if b == 0 or a != a or b != b or a in (_js_math.inf, -_js_math.inf):
        return _js_math.nan
    if b in (_js_math.inf, -_js_math.inf):
        return _js_double_out(a)
    return _js_double_out(_js_math.fmod(a, b))


def _js_neg(value):
    """Unary `-`: `-0` is a float (an int has no negative zero); a BigInt negates exactly."""
    if type(value) is int and value and _JS_SAFE_MIN <= value <= _JS_SAFE_MAX:
        # J94-9P: a nonzero int in the exact range is its own ToNumeric and `_js_num`; its
        # negation is exact (`-MAX_SAFE_INTEGER`, a negative literal past 15 digits).
        return -value
    value = _js_to_numeric(value)
    if isinstance(value, _JsBigInt):
        return _JsBigInt(-value.value)
    value = _js_num(value)
    if value == 0:
        # J105-TF2: -0 negates to the int 0 (a float +0 would leave as `0.0`), +0 to -0.
        return -0.0 if type(value) is int or _js_math.copysign(1.0, value) > 0 else 0
    return -value


def _js_math_arg(value):
    return _js_num(_js_to_number(_js_to_primitive(value)))


def _js_floor(value):
    """`Math.floor`: NaN, the infinities and -0 come back unchanged; +0 is the int 0."""
    # J89-2: an int in the exact range is its own floor (`_js_math_arg` returns it unchanged), and
    # a float is its own ToNumber, so the general path's answer is read straight off it.
    # J105-TF2: a float +0 (a native sum, `0.5 - 0.5`) answers the int 0, as every other integral
    # answer within 2^53 is an int: Node's `Math.floor(0)` is 0, which a Python caller reads as `0`.
    kind = type(value)
    if kind is int and _JS_SAFE_MIN <= value <= _JS_SAFE_MAX:
        return value
    if kind is float:
        if value != value or value in (_js_math.inf, -_js_math.inf):
            return value
        if value == 0:
            return value if _js_math.copysign(1.0, value) < 0 else 0
        return _js_num(_js_math.floor(value))
    value = _js_math_arg(value)
    if type(value) is int or value != value or value in (_js_math.inf, -_js_math.inf):
        return value
    if value == 0:
        return value if _js_math.copysign(1.0, value) < 0 else 0
    return _js_num(_js_math.floor(value))


def _js_ceil(value):
    """`Math.ceil` (J105-VR1): toward +Infinity; NaN, the infinities and -0 come back unchanged and
    a result in (-1, 0) is -0 (`Math.ceil(-0.5)` is -0). An integral answer within +-2^53 is an int."""
    kind = type(value)
    if kind is int and _JS_SAFE_MIN <= value <= _JS_SAFE_MAX:
        return value
    if kind is not float:
        value = _js_math_arg(value)
        if type(value) is int:
            return value
    if value != value or value in (_js_math.inf, -_js_math.inf) or value == 0:
        return _js_double_out(value)
    whole = _js_math.ceil(value)
    if whole == 0 and value < 0:
        return -0.0
    return _js_num(whole)


def _js_sign(value):
    """`Math.sign` (J105-VR1): 1, -1, or the argument itself for 0, -0 and NaN."""
    value = _js_math_arg(value)
    if value != value or value == 0:
        return _js_double_out(value)
    return 1 if value > 0 else -1


def _js_math_pow(base, exponent):
    """`Math.pow` (J105-VR1; not `_js_pow`, which is the `**` operator's, J105-OP2): both arguments ToNumber. Where JS and C's `pow` differ the answer is
    JS's: an exponent of 0 (even a NaN base) is 1, a NaN exponent or base is NaN, `(+-1) ** +-Infinity`
    is NaN (C says 1), a zero base to a negative power is +-Infinity (Python raises), a negative
    base to a fractional power is NaN, an overflow is +-Infinity. The platform's `pow` does the rest,
    as V8 does, except `x ** 2` (`x * x`) and `x ** 0.5` (`sqrt(x)` for x >= +0), which V8 answers
    exactly where the platform's `pow` is off by an ulp in rare cases."""
    base = float(_js_math_arg(base))
    exponent = float(_js_math_arg(exponent))
    if exponent != exponent:
        return _js_math.nan
    if exponent == 0:
        return 1
    if base != base:
        return _js_math.nan
    if exponent == 2:
        return _js_double_out(base * base)
    if exponent == 0.5 and base >= 0 and _js_math.copysign(1.0, base) > 0:
        return _js_double_out(_js_math.sqrt(base))
    if abs(base) == 1 and exponent in (_js_math.inf, -_js_math.inf):
        return _js_math.nan
    odd = exponent.is_integer() and abs(exponent) < 2**53 and int(exponent) % 2 == 1
    if base == 0 and exponent < 0:
        return -_js_math.inf if odd and _js_math.copysign(1.0, base) < 0 else _js_math.inf
    try:
        return _js_double_out(_js_math.pow(base, exponent))
    except _js_b_OverflowError:
        return -_js_math.inf if base < 0 and odd else _js_math.inf
    except ValueError:
        return _js_math.nan


def _js_abs(value):
    """`Math.abs`."""
    # J94-8P: a float, or an int in the exact range, is its own `_js_math_arg`.
    kind = type(value)
    if kind is float or (kind is int and _JS_SAFE_MIN <= value <= _JS_SAFE_MAX):
        return _js_double_out(abs(value))
    return _js_double_out(abs(_js_math_arg(value)))


def _js_extreme(values, pick_max):
    numbers = [_js_math_arg(value) for value in values]
    best = -_js_math.inf if pick_max else _js_math.inf
    for number in numbers:
        if number != number:
            return _js_math.nan
        if number == best == 0:
            # +0 is larger than -0 for Math.max, smaller for Math.min.
            negative = _js_math.copysign(1.0, number) < 0
            if negative != pick_max:
                best = number
        elif (number > best) if pick_max else (number < best):
            best = number
    return _js_double_out(best)


def _js_number_pair(values):
    """J89-2: True for exactly two operands that are floats or ints in the exact range (each its
    own ToNumber), neither NaN and not both zero (where the sign of a zero decides)."""
    if len(values) != 2:
        return False
    a, b = values
    for v in (a, b):
        kind = type(v)
        if kind is float:
            if v != v:
                return False
        elif not (kind is int and _JS_SAFE_MIN <= v <= _JS_SAFE_MAX):
            return False
    return not (a == 0 and b == 0)


def _js_max(*values):
    """`Math.max`: any NaN is NaN, +0 beats -0, no argument is -Infinity."""
    # J89-2: `_js_extreme` keeps the first of two equal values, as Python's `max` does.
    if _js_number_pair(values):
        return max(values)
    return _js_extreme(values, True)


def _js_min(*values):
    """`Math.min`: any NaN is NaN, -0 beats +0, no argument is Infinity."""
    if _js_number_pair(values):
        return min(values)
    return _js_extreme(values, False)


def _js_number(value=0):
    """`Number(value)`: ToNumeric, and a BigInt converts to the nearest double."""
    # J89-2: a string of at most 15 ASCII digits is the int it spells (StringToNumber reads it as
    # that double exactly, and `_js_double_out` answers the int).
    if type(value) is str and 0 < len(value) <= 15 and value.isascii() and value.isdigit():
        return int(value)
    # J103-D7: a non-empty string of `[0-9.eE+-]` only (no whitespace, no `Infinity`, no radix
    # prefix, no `_`) that `float()` reads: Python's float grammar over those characters is
    # `_JS_DECIMAL`'s finite branch, so `_js_to_number` would answer this `float(text)`.
    if type(value) is str and value and value.isascii() and not value.strip("0123456789.eE+-"):
        try:
            return _js_double_out(float(value))
        except ValueError:
            pass
    value = _js_to_numeric(value)
    if isinstance(value, _JsBigInt):
        return _js_num(value.value)
    return _js_double_out(value) if isinstance(value, float) else value


def _js_number_is_nan(value):
    """`Number.isNaN`: a number that is NaN; nothing else, no coercion."""
    return isinstance(value, float) and value != value


def _js_global_is_nan(value):
    """`isNaN(value)` (J105-VR1): ToNumber of the argument first, unlike `Number.isNaN`, so `''`,
    `' '` and `[]` are 0 (false), `'0x1g'`, `undefined` and `{}` are NaN (true) and a BigInt is a
    TypeError."""
    number = _js_math_arg(value)
    return number != number


def _js_global_is_finite(value):
    """`isFinite(value)` (J105-VR1): ToNumber of the argument first, unlike `Number.isFinite`, so
    `'12'` and `null` are finite, `'abc'`, `undefined` and the infinities are not."""
    return _js_math.isfinite(_js_math_arg(value))


_JS_DIGITS: _Final = "0123456789abcdefghijklmnopqrstuvwxyz"


def _js_parse_int(text, radix=_JS_UNDEFINED):
    """`parseInt(text, radix)`: leading JS whitespace and a sign, then the longest run of digits in
    the radix (16 also accepts a `0x` prefix; radix 0 or missing reads `0x` as 16, else 10). No
    digit is NaN. A run whose value is past 2^53 in a radix other than 10 or a power of two is
    outside the subset (V8 rounds those approximately)."""
    # J90-P: a string of ASCII hex digits only, radix 16 (`sha256(...).slice(0, 8)`): no blank,
    # sign or `0x` to read past, every character a digit, so the run is the whole string.
    if (
        type(text) is str
        and type(radix) is int
        and radix == 16
        and text
        and text.isascii()
        and not text.strip(_JS_HEX_DIGITS)
    ):
        return _js_num(int(text, 16))
    text = _js_str(text).lstrip(_JS_WHITESPACE)
    sign = 1
    if text[:1] in ("+", "-"):
        sign = -1 if text[0] == "-" else 1
        text = text[1:]
    # J103-U6 (B2c): the radix is ToInt32 (NaN and the infinities 0, a fraction truncated, the
    # rest modulo 2**32), as `Number.parseInt` and `parseInt` both take it.
    base = 0 if radix is _JS_UNDEFINED else _js_to_int32(radix)
    strip_prefix = base in (0, 16)
    if base == 0:
        base = 10
    elif not 2 <= base <= 36:
        return _js_math.nan
    if strip_prefix and text[:2] in ("0x", "0X"):
        text = text[2:]
        base = 16
    digits = _JS_DIGITS[:base]
    end = 0
    while end < len(text) and text[end].lower() in digits and text[end].isascii():
        end += 1
    if end == 0:
        return _js_math.nan
    value = int(text[:end], base)
    if value > 2**53 and base not in (2, 4, 8, 10, 16, 32):
        raise TypeError("crabpot: parseInt past 2^53 in this radix is outside the subset")
    if value == 0 and sign < 0:
        return -0.0
    return _js_num(sign * value)


# J105-FM4 (driver note 3): encodeURI / encodeURIComponent / decodeURI / decodeURIComponent
# (ECMA-262 19.2.6): the ASCII units each keeps as itself, and the ones decodeURI keeps escaped.
_JS_URI_ALNUM: _Final = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789"
_JS_URI_COMPONENT_KEEP: _Final = frozenset(_JS_URI_ALNUM + "-_.!~*'()")
_JS_URI_KEEP: _Final = frozenset(_JS_URI_ALNUM + "-_.!~*'()" + ";/?:@&=+$,#")
_JS_URI_RESERVED: _Final = frozenset(";/?:@&=+$,#")
_JS_URI_HEX: _Final = frozenset("0123456789ABCDEFabcdef")


def _js_uri_encode(value, keep):
    """Encode (ECMA-262 19.2.6.5): each unit not in `keep` as the `%XX` of its code point's UTF-8
    bytes (upper-case hex); a lone surrogate is V8's `URIError: URI malformed`."""
    text = _js_str(value)
    if text.isascii() and all(c in keep for c in text):
        return text
    out = []
    i = 0
    n = len(text)
    while i < n:
        c = text[i]
        code = ord(c)
        i += 1
        if code < 128 and c in keep:
            out.append(c)
            continue
        if 0xDC00 <= code <= 0xDFFF:
            raise _JsUriError("URI malformed")
        if 0xD800 <= code <= 0xDBFF:
            # A pair held as two code points (a canonical string holds it as one).
            if i < n and 0xDC00 <= ord(text[i]) <= 0xDFFF:
                code = 0x10000 + ((code - 0xD800) << 10) + (ord(text[i]) - 0xDC00)
                i += 1
            else:
                raise _JsUriError("URI malformed")
        for byte in chr(code).encode("utf-8"):
            out.append("%" + _js_b_format(byte, "02X"))
    return "".join(out)


def _js_uri_byte(text, i):
    """The byte `%XX` at `i` of `text` spells; anything else is `URIError: URI malformed`."""
    if i + 2 >= len(text) or text[i] != "%" or text[i + 1] not in _JS_URI_HEX or text[i + 2] not in _JS_URI_HEX:
        raise _JsUriError("URI malformed")
    return int(text[i + 1 : i + 3], 16)


def _js_uri_decode(value, reserved):
    """Decode (ECMA-262 19.2.6.6): each `%XX` run that spells one UTF-8 code point is that
    character (an ASCII one in `reserved` keeps its escape); a bad escape, a bad or overlong
    sequence, an encoded surrogate or a code point past U+10FFFF is `URIError: URI malformed`."""
    text = _js_str(value)
    if "%" not in text:
        return text
    out = []
    i = 0
    n = len(text)
    while i < n:
        c = text[i]
        if c != "%":
            out.append(c)
            i += 1
            continue
        start = i
        lead = _js_uri_byte(text, i)
        i += 3
        if lead < 0x80:
            ch = chr(lead)
            out.append(text[start:i] if ch in reserved else ch)
            continue
        if lead & 0xE0 == 0xC0:
            size = 2
        elif lead & 0xF0 == 0xE0:
            size = 3
        elif lead & 0xF8 == 0xF0:
            size = 4
        else:
            raise _JsUriError("URI malformed")
        octets = [lead]
        for _ in range(size - 1):
            byte = _js_uri_byte(text, i)
            if byte & 0xC0 != 0x80:
                raise _JsUriError("URI malformed")
            octets.append(byte)
            i += 3
        try:
            # Strict UTF-8: no overlong form, no encoded surrogate, nothing past U+10FFFF.
            out.append(_js_b_bytes(octets).decode("utf-8"))
        except UnicodeDecodeError:
            raise _JsUriError("URI malformed") from None
    return "".join(out)


def _js_encode_uri(value=_JS_UNDEFINED, *_):
    return _js_uri_encode(value, _JS_URI_KEEP)


def _js_encode_uri_component(value=_JS_UNDEFINED, *_):
    return _js_uri_encode(value, _JS_URI_COMPONENT_KEEP)


def _js_decode_uri(value=_JS_UNDEFINED, *_):
    return _js_uri_decode(value, _JS_URI_RESERVED)


def _js_decode_uri_component(value=_JS_UNDEFINED, *_):
    return _js_uri_decode(value, frozenset())


# StrDecimalLiteral's longest prefix (J105-VR1): the grammar of `_JS_DECIMAL` without its end anchor.
_JS_DECIMAL_PREFIX: _Final = _js_re.compile(
    r"[+-]?(?:Infinity|(?:[0-9]+\.?[0-9]*|\.[0-9]+)(?:[eE][+-]?[0-9]+)?)", _js_re.ASCII
)


def _js_parse_float(text):
    """`parseFloat(text)` (J105-VR1): the argument goes through ToString, JS whitespace is skipped,
    then the longest prefix that reads as a decimal literal (a sign, `Infinity`, digits with an
    optional fraction and exponent) is the answer; no prefix is NaN. `0x10` is 0 (no radix), `-0`
    is -0, `1e1000` is Infinity, and an integral answer within 2^53 is an int."""
    match = _JS_DECIMAL_PREFIX.match(_js_str(text).lstrip(_JS_WHITESPACE))
    if match is None:
        return _js_math.nan
    prefix = match.group()
    if prefix.endswith("Infinity"):
        return -_js_math.inf if prefix[0] == "-" else _js_math.inf
    return _js_double_out(float(prefix))


_JS_HEX_DIGITS: _Final = "0123456789abcdefABCDEF"


_JS_STR_INT_CAP: _Final = 10**4000


def _js_int_to_radix(value, radix):
    if value == 0:
        return "0"
    # J90-P4: base 10 is `str` (the loop's digits for exactly these ints; below the digit cap
    # CPython puts on `str(int)`, which JS does not have).
    if radix == 10 and -_JS_STR_INT_CAP < value < _JS_STR_INT_CAP:
        return str(value)
    sign = "-" if value < 0 else ""
    value = abs(value)
    # J105-BIX (M3): no digit-by-digit loop over a huge value (quadratic). A power-of-two radix
    # regroups the bits `format` writes; any other is divide and conquer (`_js_big_digits`).
    if radix == 16:
        return sign + _js_b_format(value, "x")
    if radix == 2:
        return sign + _js_b_format(value, "b")
    if radix == 8:
        return sign + _js_b_format(value, "o")
    if radix == 4:
        return sign + _js_b_format(value, "x").translate(_JS_HEX_TO_QUAD).lstrip("0")
    if radix == 10:
        return sign + _js_big_decimal_text(value)
    if radix == 32:
        bits = _js_b_format(value, "b")
        bits = bits.rjust(-(-len(bits) // 5) * 5, "0")
        return sign + "".join(_JS_DIGITS[int(bits[i : i + 5], 2)] for i in range(0, len(bits), 5))
    return sign + _js_big_digits(value, radix)


# J105-BIX (M3): radix 4 from hex, two base-4 digits per hex digit.
_JS_HEX_TO_QUAD: _Final = str.maketrans(
    {c: "0123"[int(c, 16) >> 2] + "0123"[int(c, 16) & 3] for c in "0123456789abcdef"}
)


def _js_big_decimal_text(value):
    """J105-BIX (M3): the decimal digits of a positive int past `str`'s 4,300-digit limit, as
    CPython 3.12's `_pylong` writes them: the int split by bits into exact `decimal` sums (whose
    products libmpdec does in n log n), then one linear `str`. Near Node's time on 3.11 too."""
    context = _js_decimal.Context(
        prec=_js_decimal.MAX_PREC, Emax=_js_decimal.MAX_EMAX, Emin=_js_decimal.MIN_EMIN
    )
    context.traps[_js_decimal.Inexact] = 1
    powers = {}

    def exact(rest, width):
        # `rest` < 2**width, as an exact Decimal.
        if width <= 4096:
            return _js_decimal.Decimal(rest)
        low_width = width >> 1
        high = rest >> low_width
        power = powers.get(low_width)
        if power is None:
            power = powers[low_width] = context.power(_js_decimal.Decimal(2), low_width)
        return context.add(
            exact(rest - (high << low_width), low_width),
            context.multiply(exact(high, width - low_width), power),
        )

    return str(exact(value, value.bit_length()))


def _js_big_digits(value, radix):
    """J105-BIX (M3): the digits of a positive int in `radix`, divide and conquer: split by
    radix**(k * 2**i) (each half padded to its width), the leaves `str` (radix 10, below its
    4,300-digit limit) or a loop over a value of about 1,024 bits; near n log n with CPython's
    big-int division (3.12+), and never digit by digit over the whole value."""
    if radix == 10:
        width, leaf = 4000, str
    else:
        width = max(1, int(1024 / _js_math.log2(radix)))

        def leaf(rest):
            out = []
            while rest:
                rest, digit = divmod(rest, radix)
                out.append(_JS_DIGITS[digit])
            return "".join(reversed(out)) or "0"

    # powers[i] = radix ** (width * 2**i), until powers[-1] ** 2 is past `value`.
    powers = [radix**width]
    while 2 * powers[-1].bit_length() - 2 < value.bit_length():
        powers.append(powers[-1] * powers[-1])

    def digits(rest, level):
        # `rest` < powers[level + 1]: its digits with no leading zero.
        if level < 0 or rest < powers[0]:
            return leaf(rest)
        high, low = divmod(rest, powers[level])
        low_text = digits(low, level - 1)
        if not high:
            return low_text
        return digits(high, level - 1) + low_text.rjust(width << level, "0")

    return digits(value, len(powers) - 1)


def _js_double_to_radix(value, radix):
    """`x.toString(radix)` for a finite double in a radix other than 10: V8's
    `DoubleToRadixCString` (src/numbers/conversions.cc), step for step on doubles. Fraction digits
    are written while the rest is at least half the gap to the next double (`delta`, scaled with
    each digit), the last one rounded half to even with a carry back through the written digits
    (into the integer part when every digit carries); integer digits come from `fmod` and an exact
    division, after one `0` for each division by the radix that leaves the integer at or past
    2**53 (V8 writes no digit it cannot represent)."""
    negative = value < 0
    if negative:
        value = -value
    integer = float(_js_math.floor(value))
    fraction = value - integer
    delta = max(0.5 * (_js_math.nextafter(value, _js_math.inf) - value), 5e-324)
    digits = []
    if fraction >= delta:
        while True:
            fraction *= radix
            delta *= radix
            digit = int(fraction)
            digits.append(digit)
            fraction -= digit
            if (fraction > 0.5 or (fraction == 0.5 and digit & 1)) and fraction + delta > 1:
                while True:
                    if not digits:
                        integer += 1
                        break
                    last = digits.pop() + 1
                    if last < radix:
                        digits.append(last)
                        break
                break
            if not fraction >= delta:
                break
    head = []
    while integer / radix >= 9007199254740992.0:
        integer /= radix
        head.append("0")
    while True:
        remainder = _js_math.fmod(integer, radix)
        head.append(_JS_DIGITS[int(remainder)])
        integer = (integer - remainder) / radix
        if not integer > 0:
            break
    text = ("-" if negative else "") + "".join(reversed(head))
    if digits:
        text += "." + "".join(_JS_DIGITS[d] for d in digits)
    return text


def _js_m_toString(receiver, *args, _js_text=None):
    """`x.toString(radix?)`: a class instance's own `toString`, `Error.prototype.toString`, a number
    or BigInt in a radix 2..36, a string as itself. J105-FX1 (GEX i2): an instance's own
    `toString` is called with the call's arguments (JS's arity rule, `_js_call_loose`), and an
    argument past `radix` is ignored, as JS ignores it. J105-RFX (RFR B6): `_js_text`: [[Get]]."""
    kind = type(receiver)
    if kind is _JsObj or kind is _JsNullProto or kind is dict and "toString" in receiver:
        return _js_helper("_js_ob_to_string_call")(receiver, args, _js_text)
    radix = args[0] if args else _JS_UNDEFINED
    if isinstance(receiver, _JS_OBJECT_CLASS):
        method = _js_own_callable(receiver, "toString")
        if method is None:
            return _js_to_string(receiver)
        return _js_call_this(method, receiver, args)
    if isinstance(receiver, _JsRegExp):
        return _js_regexp_to_string(receiver)
    if isinstance(receiver, _JS_BYTES):
        if args[1:]:
            # J105-BYX (BYR B4): a host's Buffer with `start` / `end`: lib/buffer.js's range rules,
            # the helper a `_binary` Buffer uses.
            return _js_module_getattr("_js_bin_range_to_string")(receiver, radix, args[1:])
        return _js_buffer_to_string(receiver, radix)
    if isinstance(receiver, _JsViewBase):
        # J105-VR3: a typed array's `toString` is Array's join and takes no radix (`_binary`).
        # J105-BY1: a Buffer's takes an encoding and a range.
        return receiver._js_to_string(radix, args[1:])
    if callable(receiver):
        return _js_function_source(receiver)
    if type(receiver) is _JsSymbol:
        # J105-RF1 (4.1): `Symbol.prototype.toString`, `Symbol(desc)`.
        return _js_symbol_text(receiver)
    if kind is _JsBigInt or _js_is_number(receiver):
        base = 10 if radix is _JS_UNDEFINED else _js_to_integer(radix)
        if not 2 <= base <= 36:
            raise _JsRangeError("toString() radix argument must be between 2 and 36")
        if kind is _JsBigInt:
            return _js_int_to_radix(receiver.value, int(base))
        if base == 10:
            return _js_num_str(receiver)
        value = _js_num(receiver)
        if value != value or value in (_js_math.inf, -_js_math.inf):
            return _js_num_str(value)
        # J103-UX2 (e1): an integer up to 2**53 has exact digits in every radix; anything else
        # (a fraction, or past 2**53) is V8's own digit algorithm (`_js_double_to_radix`).
        if type(value) is int and -(2**53) <= value <= 2**53:
            return _js_int_to_radix(value, int(base))
        return _js_double_to_radix(float(value), int(base))
    # J105-BY1: only a number or a BigInt reads its radix; any other receiver ignores the arguments, as JS does.
    if isinstance(receiver, (str, bool, list, dict)):
        return _js_str(receiver)
    raise _js_outside("toString", receiver)


# ---------------------------------------------------------------- J86: BigInt


class _JsBigInt:
    """A JS BigInt: exact, and never equal to a number (`1n !== 1`, distinct Map keys)."""

    __slots__ = ("value",)

    def __init__(self, value):
        self.value = value

    def __eq__(self, other):
        return isinstance(other, _JsBigInt) and other.value == self.value

    def __hash__(self):
        return hash((_JsBigInt, self.value))

    def __repr__(self):
        return _js_int_to_radix(self.value, 10) + "n"

    @staticmethod
    def _js_of(value):
        """J105-BI1: ToBigInt (`_js_to_bigint`), for a submodule that imports only this class."""
        return _js_to_bigint(value)

    # The J85 lowering of `a - b` and `-a` applies Python's operators to the operands; these keep
    # that lowering exact for BigInts and make a mixed operation the TypeError JS raises.
    def __sub__(self, other):
        a, b = _js_bigint_operands(self, other)
        return _JsBigInt(a - b)

    def __rsub__(self, other):
        a, b = _js_bigint_operands(other, self)
        return _JsBigInt(a - b)

    def __neg__(self):
        return _JsBigInt(-self.value)

    def __add__(self, other):
        a, b = _js_bigint_operands(self, other)
        return _JsBigInt(a + b)

    def __radd__(self, other):
        a, b = _js_bigint_operands(other, self)
        return _JsBigInt(a + b)

    # A BigInt compares with a number by exact value, as JS does (NaN is never less or greater).
    def __lt__(self, other):
        return _js_bigint_less(self, other) is True

    def __gt__(self, other):
        return _js_bigint_less(other, self) is True

    def __le__(self, other):
        return _js_bigint_less(other, self) is False

    def __ge__(self, other):
        return _js_bigint_less(self, other) is False


_JS_BIGINT_TEXT: _Final = _js_re.compile(
    r"[+-]?[0-9]+\Z|0[xX][0-9a-fA-F]+\Z|0[oO][0-7]+\Z|0[bB][01]+\Z", _js_re.ASCII
)


def _js_bigint(value):
    """`BigInt(value)`: an integral number, a boolean, or a string in StringToBigInt's grammar (JS
    whitespace trimmed, empty is 0n, a sign only on decimal digits, `0x` / `0o` / `0b`)."""
    # J103-D7: a safe int is its own ToPrimitive and an integral number (the branch below).
    if type(value) is int and _JS_SAFE_MIN <= value <= _JS_SAFE_MAX:
        return _JsBigInt(value)
    if type(value) is not str:
        value = _js_to_primitive(value)
        if _js_is_number(value):
            value = _js_num(value)
            if value != value or value in (_js_math.inf, -_js_math.inf) or value != int(value):
                raise _JsRangeError(
                    f"The number {_js_num_str(value)} cannot be converted to a BigInt"
                    " because it is not an integer"
                )
            return _JsBigInt(int(value))
    return _js_to_bigint(value)


def _js_string_to_bigint(value):
    """J105-BI1: StringToBigInt as an int, or None where the text is none (JS whitespace trimmed,
    empty is 0, a sign only on decimal digits, `0x` / `0o` / `0b`). Any length: past 4,000
    decimal digits it is read in chunks, since Python's `int()` refuses more than 4,300."""
    text = value.strip(_JS_WHITESPACE)
    if text == "":
        return 0
    if not _JS_BIGINT_TEXT.match(text):
        return None
    if text[:2].lower() in ("0x", "0o", "0b"):
        return int(text[2:], {"x": 16, "o": 8, "b": 2}[text[1].lower()])
    if len(text) <= 4000:
        return int(text)
    # J105-BIX (M3): past `int()`'s 4,300-digit limit, divide and conquer (halves joined by one
    # multiplication each), not a chunk loop (quadratic).
    powers = {}

    def read(digits):
        if len(digits) <= 4000:
            return int(digits)
        half = len(digits) >> 1
        power = powers.get(half)
        if power is None:
            power = powers[half] = 10**half
        return read(digits[:-half]) * power + read(digits[-half:])

    total = read(text.lstrip("+-"))
    return -total if text[0] == "-" else total


def _js_bigint_less(left, right):
    """IsLessThan with a BigInt on either side, compared exactly against a number; J105-BI1: a
    string is read as StringToBigInt, and `undefined` (None: every comparison false) where it is
    none, as JS does (`1n < '2'` is true, `2n > 'x'` false)."""

    def exact(value):
        if isinstance(value, _JsBigInt):
            return value.value
        if isinstance(value, str):
            return _js_string_to_bigint(value)
        return _js_to_number(value)

    left, right = exact(left), exact(right)
    if left is None or right is None or left != left or right != right:
        return None
    return left < right


def _js_to_bigint(value):
    """J105-BI1: ToBigInt (ECMA-262 7.1.13) after ToPrimitive (hint number): a BigInt is itself, a
    boolean 0n or 1n, a string StringToBigInt (V8's SyntaxError where it is none); `undefined`,
    `null` and a number are V8's TypeError `Cannot convert <x> to a BigInt`."""
    value = _js_to_primitive(value)
    if isinstance(value, _JsBigInt):
        return value
    if isinstance(value, bool):
        return _JsBigInt(int(value))
    if isinstance(value, str):
        number = _js_string_to_bigint(value)
        if number is None:
            raise _JsSyntaxError(f"Cannot convert {value} to a BigInt")
        return _JsBigInt(number)
    if value is None or value is _JS_UNDEFINED or _js_is_number(value):
        raise _JsTypeError(f"Cannot convert {_js_str(value)} to a BigInt")
    if type(value) is _JsSymbol:
        # J105-BIX (m2): V8's text for a Symbol, as `_js_bigint` words it.
        raise _JsTypeError(f"Cannot convert {_js_symbol_text(value)} to a BigInt")
    raise TypeError(f"crabpot: ToBigInt of a {type(value).__name__} is outside the subset")


def _js_bigint_bits(bits):
    """J105-BI1: ToIndex of `BigInt.asIntN` / `asUintN`'s width (`undefined` is 0; negative or past
    2**53 - 1 is V8's RangeError)."""
    if bits is _JS_UNDEFINED:
        return 0
    if type(bits) is not int:
        bits = _js_to_integer(bits)
    if bits < 0 or bits > _JS_SAFE_MAX - 1:
        raise _JsRangeError("Invalid value: not (convertible to) a safe integer")
    return int(bits)


def _js_bigint_as_int_n(bits=_JS_UNDEFINED, value=_JS_UNDEFINED, *_rest):
    """J105-BI1: `BigInt.asIntN(bits, value)`: ToIndex of `bits`, then ToBigInt of `value`, then the
    value modulo 2**bits read as a signed two's complement number (a value that fits is itself)."""
    n = _js_bigint_bits(bits)
    v = _js_to_bigint(value).value
    if n == 0:
        return _JsBigInt(0)
    if (v if v >= 0 else ~v).bit_length() < n:
        return _JsBigInt(v)
    v &= (1 << n) - 1
    return _JsBigInt(v - (1 << n) if v >> (n - 1) else v)


def _js_bigint_as_uint_n(bits=_JS_UNDEFINED, value=_JS_UNDEFINED, *_rest):
    """J105-BI1: `BigInt.asUintN(bits, value)`: ToIndex of `bits`, then ToBigInt of `value`, then the
    value modulo 2**bits; a negative value wider than V8's limit is its RangeError."""
    n = _js_bigint_bits(bits)
    v = _js_to_bigint(value).value
    if v >= 0 and v.bit_length() <= n:
        return _JsBigInt(v)
    if v < 0 and n > _JS_BIG_MAX_BITS:
        raise _JsRangeError("Maximum BigInt size exceeded")
    return _JsBigInt(v & ((1 << n) - 1))


# ---------------------------------------------------------------- J86: objects and classes

_JS_OBJECT_PROTO_NAMES: _Final = frozenset(
    {
        "__proto__",
        "__defineGetter__",
        "__defineSetter__",
        "__lookupGetter__",
        "__lookupSetter__",
        "constructor",
        "hasOwnProperty",
        "isPrototypeOf",
        "propertyIsEnumerable",
        "toLocaleString",
        "toString",
        "valueOf",
    }
)


# J86-R finding 3: the method names each builtin prototype carries, for a COMPUTED key the compiler
# could not see (`xs[k]` with `k === 'push'`). JS answers with the function; crabpot refuses at
# compile time every method read as a value it can name, and here every one it could not.
_JS_STRING_METHODS: _Final = _JS_OBJECT_PROTO_NAMES | frozenset(
    "anchor at big blink bold charAt charCodeAt codePointAt concat endsWith fixed fontcolor "
    "fontsize includes indexOf isWellFormed italics lastIndexOf link localeCompare match matchAll "
    "normalize padEnd padStart repeat replace replaceAll search slice small split startsWith "
    "strike sub substr substring sup toLocaleLowerCase toLocaleUpperCase toLowerCase toUpperCase "
    "toWellFormed trim trimEnd trimLeft trimRight trimStart".split()
)
_JS_ARRAY_METHODS: _Final = _JS_OBJECT_PROTO_NAMES | frozenset(
    "at concat copyWithin entries every fill filter find findIndex findLast findLastIndex flat "
    "flatMap forEach includes indexOf join keys lastIndexOf map pop push reduce reduceRight "
    "reverse shift slice some sort splice toReversed toSorted toSpliced unshift values with".split()
)
_JS_MAP_METHODS: _Final = _JS_OBJECT_PROTO_NAMES | frozenset(
    "clear delete entries forEach get has keys set values".split()
)
_JS_SET_METHODS: _Final = _JS_OBJECT_PROTO_NAMES | frozenset(
    "add clear delete difference entries forEach has intersection isDisjointFrom isSubsetOf "
    "isSupersetOf keys symmetricDifference union values".split()
)
_JS_NUMBER_METHODS: _Final = _JS_OBJECT_PROTO_NAMES | frozenset(
    "toExponential toFixed toPrecision".split()
)
# J105-RF2: a weak collection's methods read as values stay refused (FM's method values).
_JS_WEAK_METHODS: _Final = _JS_OBJECT_PROTO_NAMES | frozenset("add delete deref get has set".split())
_JS_REGEXP_METHODS: _Final = _JS_OBJECT_PROTO_NAMES | frozenset("compile exec test".split())


def _js_methods_of(obj):
    if isinstance(obj, _JsMap):
        return _JS_MAP_METHODS
    if isinstance(obj, _JsSet):
        return _JS_SET_METHODS
    if isinstance(obj, (int, float)) and not isinstance(obj, bool):
        return _JS_NUMBER_METHODS
    if isinstance(obj, _JsRegExp):
        return _JS_REGEXP_METHODS
    if isinstance(obj, (_JsWeakMap, _JsWeakSet)):
        return _JS_WEAK_METHODS
    return _JS_OBJECT_PROTO_NAMES


def _js_method_value(key):
    return TypeError(f"crabpot: reading the method {key!r} as a value is outside the subset")


# J105-FMX: the builtin methods `_JsProtoMethod` calls, (kind, name) -> the helper the method's
# call row names (`_js_m_*`, the receiver first); any other is a loud stop.
_JS_PROTO_METHOD_HELPERS: _Final = {("Array", "push"): "_js_m_push"}


@_mypyc_attr(native_class=False)
class _JsProtoMethod:
    """J105-FMX (gate: minimist `argv._.push.apply(argv._, xs)`): a builtin method read from a
    builtin's value for `.call` / `.apply` (`_js_member_fn`). Called with a `this` of the same
    builtin kind, it is that method of `this` (every value of a kind shares its prototype's);
    any other `this`, or a method `_JS_PROTO_METHOD_HELPERS` does not name, is a loud stop."""

    __slots__ = ("_js_kind", "_js_key")

    def __init__(self, kind, key):
        self._js_kind = kind
        self._js_key = key

    def __call__(self, *args):
        return self._js_apply(_JS_UNDEFINED, args)

    def _js_apply(self, this, args):
        helper = _JS_PROTO_METHOD_HELPERS.get((self._js_kind, self._js_key))
        if helper is None or this is None or this is _JS_UNDEFINED or _js_builtin_kind(this) != self._js_kind:
            raise TypeError(
                f"crabpot: calling {self._js_kind}.prototype.{self._js_key} through a value with this"
                " receiver is outside the subset"
            )
        return _js_helper(helper)(this, *args)


def _js_inherited(key):
    """A read that would reach `Object.prototype` in JS (`o.constructor`, `o["toString"]`): JS
    answers with an inherited function, which the subset does not model, so it raises instead."""
    return TypeError(f"crabpot: reading the inherited {key!r} is outside the subset")


def _js_class_names(cls, attribute):
    # J90-P: the union over the MRO, made once per class and attribute. Both members are class
    # attributes crabpot writes in the class body (`_js_own`, `_js_own_methods`), never assigned
    # later, so the union a class answers never changes.
    names = _JS_CLASS_NAMES.get((cls, attribute))
    if names is None:
        names = set()
        for klass in cls.__mro__:
            names |= klass.__dict__.get(attribute, frozenset())
        names = _JS_CLASS_NAMES[(cls, attribute)] = frozenset(names)
        if "<locals>" in cls.__qualname__:
            # J105-G1X (G1A report): a class made in a function, one per call or iteration: at
            # most 512 of their entries are kept (the table's reference would keep every such
            # class alive); one dropped is made again on its next read, the same union.
            _JS_CLASS_LOCAL_KEYS.append((cls, attribute))
            if len(_JS_CLASS_LOCAL_KEYS) > 512:
                for key in _JS_CLASS_LOCAL_KEYS:
                    _JS_CLASS_NAMES.pop(key, None)
                _JS_CLASS_LOCAL_KEYS.clear()
    return names


_JS_CLASS_NAMES: dict = {}
_JS_CLASS_LOCAL_KEYS: list = []


@_mypyc_attr(native_class=False)
class _JsObject:
    """Base of every class crabpot compiles. Fields are instance attributes spelled as in JS; the
    class lists its own members in `_js_own` and its methods in `_js_own_methods`, so a reflective
    read (`_js_get`) sees exactly what JS would and nothing Python adds. `Object.freeze` makes every
    later assignment the TypeError strict-mode JS raises."""

    _js_name: _ClassVar[str] = "Object"
    _js_own: _ClassVar[frozenset[str]] = frozenset()
    _js_own_methods: _ClassVar[frozenset[str]] = frozenset()
    # J103-UX (F1): the fields that hold a Promise-callable binding for the class's kept methods
    # (J103-UM4's held fields); crabpot writes the list only on a class that has one.
    _js_held: _ClassVar[frozenset[str]] = frozenset()
    # `True` once frozen; J105-RF1: the side record (`_object`), one test in `__setattr__`.
    _js_frozen = False
    _js_side = None

    def __getattr__(self, name):
        # J105-RF1 (2.5): an own accessor is no attribute: its getter runs here.
        side = self._js_side
        if side is not None:
            prop = side.props.get(name)
            if prop is not None and prop.accessor:
                return _js_ob_getattr(self, prop)
        # J105-CM1 (C05): a member the class lists in `_js_own` that no instance attribute or class
        # attribute answers is a member of the attribute bag not assigned yet: JS reads `undefined`.
        if name == "cause" or name in _js_class_names(type(self), "_js_own"):
            if _js_b_hasattr(type(self), name) and name != "mro":
                # J105-G6E: its getter raised AttributeError, which Python drops on the way here: run it
                # again for the error itself (`type` has an `mro` of its own).
                return object.__getattribute__(self, name)
            return _JS_UNDEFINED
        if name[:6] == "_js_p_":
            # J105-SY1 (row 3): `this.#x` of an instance its class's fields are not on yet (a
            # base constructor running a subclass's code): V8's brand TypeError.
            raise _js_private_brand(self, name, False)
        raise AttributeError(name)

    def __setattr__(self, name, value):
        # J105-SY1 (row 3): a private field is no property: `Object.freeze` does not reach it.
        if self._js_frozen and name[:6] != "_js_p_":
            if self._js_frozen is not True:
                # J105-RF1: a side record's non-extensible / frozen state.
                _js_ob_setattr(self, name, value)
                return
            if name in self.__dict__:
                text = (
                    _js_error_text_quiet(self)
                    if isinstance(self, _JS_ERROR_CLASS)
                    else f"#<{self._js_name}>"
                )
                raise _JsTypeError(
                    f"Cannot assign to read only property '{name}' of object '{text}'"
                )
            raise _JsTypeError(f"Cannot add property {name}, object is not extensible")
        object.__setattr__(self, name, value)


_JS_OBJECT_CLASS: type = _JsObject


# J105-SY1 (rows 3-4): private names. A class's `#x` is the attribute `_js_p_<8 hex>_x` (the hash
# keeps two classes' `#x` apart): `_`-prefixed and not in `_js_own`, so no reflective read sees it.
# A field's brand is its slot in the object's own `__dict__` (a static one's, in the class's own);
# a method's or accessor's is being an instance of the class.


def _js_private_brand(obj, attr, write):
    """V8's TypeError for `o.#x` (read or written) on an object without the brand."""
    name = "#" + attr[15:]
    if obj is None or obj is _JS_UNDEFINED:
        if write:
            return _JsTypeError(f"Cannot set properties of {_js_str(obj)} (setting '{name}')")
        return _JsTypeError(f"Cannot read properties of {_js_str(obj)} (reading '{name}')")
    if write:
        return _JsTypeError(
            f"Cannot write private member {name} to an object whose class did not declare it"
        )
    return _JsTypeError(
        f"Cannot read private member {name} from an object whose class did not declare it"
    )


def _js_error_data(obj, key):
    """J105-CMX (B5): `key` of an Error read as a data property, no code run: the own value, else
    the first the class chain holds (a static member is the constructor's, not the chain's). A
    value that is not a string (a getter, a method, `undefined`, a number) answers `""`."""
    if key in obj.__dict__:
        value = obj.__dict__[key]
    else:
        value = ""
        for klass in type(obj).__mro__:
            if key in klass.__dict__ and not isinstance(klass.__dict__[key], _js_b_staticmethod):
                value = klass.__dict__[key]
                break
    return value if type(value) is str else ""


def _js_error_text_quiet(obj):
    """J105-CMX (B5): how V8 names an Error receiver in a TypeError text (its no-side-effect
    ErrorToString): `name: message`, `name` when the message is empty, the message when the name
    is; neither a getter nor a user `toString` runs."""
    name = _js_error_data(obj, "name")
    message = _js_error_data(obj, "message")
    if name == "":
        return message
    if message == "":
        return name
    return f"{name}: {message}"


class _JsSymbol:
    """J105-CM1 (row B): a symbol made by `Symbol(description)` or `Symbol.for(key)`: a unique
    value compared by identity, whose `description` is readable. Converting one to a string
    (`String`, a template literal, `+`) and using one as a property key are outside the subset."""

    __slots__ = ("description",)

    def __init__(self, description):
        self.description = description

    def __repr__(self):
        return _js_symbol_text(self)


def _js_symbol_text(symbol):
    """`Symbol(<description>)`, as `String(symbol)` would print it."""
    description = symbol.description
    return f"Symbol({'' if description is _JS_UNDEFINED else description})"


def _js_symbol(description=_JS_UNDEFINED):
    """J105-CM1 (row B): `Symbol(description)`: a new symbol; a description other than `undefined`
    goes through ToString."""
    return _JsSymbol(description if description is _JS_UNDEFINED else _js_str(description))


_JS_SYMBOL_REGISTRY: dict = {}

# J105-RF1 (4.1): Node v26.13.0's 15 well-known symbols (o29), not registered.
_JS_SYM_ASYNC_DISPOSE: _Final = _JsSymbol("Symbol.asyncDispose")
_JS_SYM_ASYNC_ITERATOR: _Final = _JsSymbol("Symbol.asyncIterator")
_JS_SYM_DISPOSE: _Final = _JsSymbol("Symbol.dispose")
_JS_SYM_HAS_INSTANCE: _Final = _JsSymbol("Symbol.hasInstance")
_JS_SYM_IS_CONCAT_SPREADABLE: _Final = _JsSymbol("Symbol.isConcatSpreadable")
_JS_SYM_ITERATOR: _Final = _JsSymbol("Symbol.iterator")
_JS_SYM_MATCH: _Final = _JsSymbol("Symbol.match")
_JS_SYM_MATCH_ALL: _Final = _JsSymbol("Symbol.matchAll")
_JS_SYM_REPLACE: _Final = _JsSymbol("Symbol.replace")
_JS_SYM_SEARCH: _Final = _JsSymbol("Symbol.search")
_JS_SYM_SPECIES: _Final = _JsSymbol("Symbol.species")
_JS_SYM_SPLIT: _Final = _JsSymbol("Symbol.split")
_JS_SYM_TO_PRIMITIVE: _Final = _JsSymbol("Symbol.toPrimitive")
_JS_SYM_TO_STRING_TAG: _Final = _JsSymbol("Symbol.toStringTag")
_JS_SYM_UNSCOPABLES: _Final = _JsSymbol("Symbol.unscopables")


def _js_symbol_for(key=_JS_UNDEFINED):
    """J105-CM1 (row B): `Symbol.for(key)`: the registry's symbol for ToString(key), made once."""
    key = _js_str(key)
    symbol = _JS_SYMBOL_REGISTRY.get(key)
    if symbol is None:
        symbol = _JS_SYMBOL_REGISTRY[key] = _JsSymbol(key)
    return symbol


def _js_define_field(obj, key, value):
    """J105-SYX (B3): a class field `key = value` where some class has an accessor of that name:
    JS's [[DefineOwnProperty]], an own data property (no setter of the chain runs), which then
    shadows the accessor (`_js_shadowable`)."""
    if obj._js_frozen:
        raise _JsTypeError(f"Cannot define property {key}, object is not extensible")
    obj.__dict__[key] = value


class _js_shadowable(_js_b_property):
    """J105-SYX (B3): an accessor some class's field may shadow: an instance's own property of
    its name (`_js_define_field`) answers reads and takes writes, as JS's lookup finds the own
    property first; otherwise the getter / setter (V8's TypeError for a getter alone)."""

    def __init__(self, accessor, key):
        _js_b_property.__init__(self, accessor.fget, accessor.fset)
        self._js_key = key

    def __get__(self, obj, owner=None):
        if obj is None:
            return self
        own = obj.__dict__
        key = self._js_key
        if key in own:
            return own[key]
        if self.fget is None:
            return _JS_UNDEFINED
        return self.fget(obj)

    def __set__(self, obj, value):
        own = obj.__dict__
        key = self._js_key
        if key in own:
            own[key] = value
        elif self.fset is None:
            raise _js_getter_only(obj, key)
        else:
            self.fset(obj, value)


class _js_static_accessor:
    """J105-CM1 (row A), J105-SYX (M1): `static get X() { ... }` / `static set X(v) { ... }` of a
    compiled class, stored under `_js_s_X` (apart from the instance members): `C.X` runs the
    getter at each read (`undefined` with none), `C.X = v` the setter (V8's TypeError with
    none). It has no `__get__`: only `_js_get` / `_js_put` reach it."""

    __slots__ = ("fget", "fset")

    def __init__(self, fget, fset):
        self.fget = fget
        self.fset = fset


# J105-SYX (B4): a static property of a compiled class lives under `_js_s_<key>` in the class
# dicts: a field's value (an own one of the class it was defined or written on) or a
# `_js_static_accessor`. A static METHOD stays under its own name (a `staticmethod`). `name` and
# `length` are each class's own: a static field of that name answers only on its class.
_JS_CLASS_OWN_PROPS: _Final = frozenset({"name", "length"})


def _js_class_get(cls, key):
    # `C.key` of a compiled class: `_JS_ABSENT` when the class chain declares nothing of the name
    # (the caller answers what a function answers).
    slot = "_js_s_" + key
    if key in _JS_CLASS_OWN_PROPS:
        chain = (cls,)
    else:
        chain = cls.__mro__
    for klass in chain:
        own = klass.__dict__
        if slot in own:
            member = own[slot]
            if type(member) is _js_static_accessor:
                return _JS_UNDEFINED if member.fget is None else member.fget()
            return member
        member = own.get(key)
        if isinstance(member, _js_b_staticmethod):
            # J105-FM3 (FM1 spec 3.6): a static method read as a value is its function as a method
            # value that ignores `this` (a static method's body reads none: the compiler refuses
            # one that does), the same object at every read; its `length` stays loud.
            value = _JS_METHOD_VALUES.get((klass, key, "static"))
            if value is None:
                value = _JsMethodValue(klass, key, member.__func__, "", None)
                value._js_static = True
                _JS_METHOD_VALUES[(klass, key, "static")] = value
            return value
    if key == "name":
        return cls._js_name
    if key == "length":
        # The constructor's parameters before the first default or rest (the lowered `__init__`
        # keeps that shape); a default constructor's is 0, whatever the base's.
        if "_js_length" in cls.__dict__:
            return cls.__dict__["_js_length"]
        init = cls.__dict__.get("__init__")
        if init is None:
            return 0
        if type(init) is not _JS_FN:
            return _js_helper("_js_md_required")(init) - 1
        return init.__code__.co_argcount - 1 - len(init.__defaults__ or ())
    return _JS_ABSENT


def _js_class_put(cls, key, value):
    """`C.key = value` of a compiled class: a static setter runs (V8's TypeError for a getter
    alone); anything else defines or sets the class's own `_js_s_<key>` (an expando too, as JS
    allows on a constructor). A static method, and `name` / `length` / `prototype` the class did
    not declare as a static field, are outside the subset."""
    key = key if isinstance(key, str) else _js_str(key)
    slot = "_js_s_" + key
    if key in _JS_CLASS_OWN_PROPS or key == "prototype":
        member = cls.__dict__.get(slot, _JS_ABSENT)
        if member is _JS_ABSENT or type(member) is _js_static_accessor:
            raise TypeError(f"crabpot: assigning {key!r} of a class is outside the subset")
        setattr(cls, slot, value)
        return
    for klass in cls.__mro__:
        own = klass.__dict__
        if slot in own:
            member = own[slot]
            if type(member) is _js_static_accessor and (klass is not _JsError or cls is klass):
                if member.fset is None:
                    raise _JsTypeError(
                        f"Cannot set property {key} of {_js_function_source(cls)}"
                        " which has only a getter"
                    )
                member.fset(value)
                return
            break
        if type(own.get(key)) is _js_b_staticmethod:
            raise TypeError(f"crabpot: assigning the static method {key!r} is outside the subset")
    setattr(cls, slot, value)


def _js_class_in(cls, key):
    """J105-SYX (B6): `key in C` of a compiled class: its static fields, accessors and methods
    along the chain, a function's own `name` / `length` / `prototype`, and what
    `Function.prototype` and `Object.prototype` hold."""
    slot = "_js_s_" + key
    for klass in cls.__mro__:
        own = klass.__dict__
        if slot in own or type(own.get(key)) is _js_b_staticmethod:
            return True
    if _js_b_hasattr(cls, "_js_fn_base"):
        return cls._js_has(key)
    return key in _JS_FUNCTION_IN_NAMES or key in _JS_OBJECT_PROTO_NAMES


_JS_FUNCTION_IN_NAMES: _Final = frozenset(
    {"name", "length", "prototype", "call", "apply", "bind", "caller", "arguments"}
)


def _js_object_get(obj, key):
    own = obj.__dict__
    if key in own and (key[:1] != "_" or key in _js_class_names(type(obj), "_js_own")):
        if key in type(obj)._js_held:
            raise _js_held_read(obj, key)
        return own[key]
    if key in _js_class_names(type(obj), "_js_own_methods") and not isinstance(getattr(type(obj), key), _js_b_property):
        return _js_helper("_js_cls_method")(obj, key)
    if key in _js_class_names(type(obj), "_js_own"):
        return getattr(obj, key)
    if key in _JS_OBJECT_PROTO_NAMES:
        return _js_inherited_read(key)
    if isinstance(obj, _JS_ERROR_CLASS) and (key == "stack" or key == "cause" and len(obj.args) > 1):
        # J105-OC5: more than one argument is a `[[python_args]]` error's, which took no options.
        raise TypeError(f"crabpot: reading an Error's {key!r} is outside the subset")
    return _JS_UNDEFINED


def _js_held_read(obj, key):
    """J103-UX (F1): a held field read by a key the compiler could not see (a computed key, a
    helper's `o[key]`, `Object.values` / `Object.entries` / spread over the instance). Its value is
    a Promise-callable binding the class's kept methods await; read anywhere else it could be
    called without awaiting the coroutine it answers, so the read is refused."""
    return TypeError(
        f"crabpot: reading {key!r} of {type(obj)._js_name}, a member holding a Promise-callable"
        " binding for its kept methods, anywhere but in those kept methods is outside the subset"
    )


def _js_shadowing(receiver, name):
    """J105-CM1 (row 3): the own value of `receiver`'s member `name`, which shadows its class's
    method `name` (JS calls the own property). One that holds no function is refused: Node's
    message names the call's source text, which the call site does not pass."""
    value = receiver.__dict__[name]
    if isinstance(value, type) or _js_typeof(value) != "function":
        raise TypeError(
            f"crabpot: calling {name!r} of {type(receiver)._js_name}, an own member holding no"
            " function that shadows its method, is outside the subset"
        )
    return value


def _js_invoke(receiver, name, *args):
    # `receiver.name(...args)` for a method a compiled class declares. J105-DTX (DTR m1): a Date
    # runs its own method of that name (`d.getTime()` where a class also declares `getTime`).
    if isinstance(receiver, _JS_OBJECT_CLASS) and name in _js_class_names(
        type(receiver), "_js_own_methods"
    ):
        method = (
            _js_shadowing(receiver, name) if name in receiver.__dict__ else getattr(receiver, name)
        )
        # JS's arity
        if type(method) is _JS_BOUND_METHOD:
            fn = method.__func__
            code = fn.__code__ if type(fn) is _JS_FN else _js_code(fn)
            if code.co_argcount == len(args) + 1 or code.co_flags & 4:
                return method(*args)
            return _js_call_loose(fn, (receiver, *args))
        return _js_call_loose(method, args)
    if isinstance(receiver, _JsTimeBase):
        return receiver._js_method(name)(*args)
    # J105-OC7: any other receiver may hold a function of the program under that name.
    return _js_helper("_js_cls_invoke")(receiver, name, args)


_JS_DISPATCH_ARITY: dict = {}
# J105-G6E: receivers with no member of the program's own.
_JS_DISPATCH_KINDS: _Final = frozenset((list, str, int, float, bool, _JsMap, _JsSet, _JsRegExp, _JsBigInt))

def _js_dispatch(receiver, name, builtin, *args):
    """`receiver.name(...args)` where a compiled class and a builtin both declare `name`: an
    instance of such a class runs its own method, anything else the builtin, as JS's lookup
    would. J105-FX1 (GEX i5): the builtin gets only the arguments its method declares; JS ignores
    the rest (`["x", "y"].join(1, 2)` is `x1y`), where the helper would raise."""
    # J86-5: a list, a Map, ... is never a `_JsObject`, so it always takes the builtin.
    if type(receiver) not in _JS_DISPATCH_KINDS:
        if isinstance(receiver, _JS_OBJECT_CLASS) and name in _js_class_names(type(receiver), "_js_own_methods"):
            # J105-FX1: the method sees `undefined` for a parameter the call did not pass and loses an
            # argument it did not declare, as JS calls it (`x.toString(8)` of a `toString()`).
            if name in receiver.__dict__:
                return _js_call_loose(_js_shadowing(receiver, name), args)
            return _js_call_loose(getattr(receiver, name), args)
        if not isinstance(receiver, _JsViewBase):
            # J105-G6E: a method of the program's own object takes every argument passed.
            own = _js_helper("_js_member_user")(receiver, name)
            if own is not None:
                return _js_call_this(own, receiver, args)
    if args:
        size = _JS_DISPATCH_ARITY.get(builtin)
        if size is None:
            size = _JS_DISPATCH_ARITY[builtin] = _js_helper("_js_member_arity")(builtin)
        if len(args) > size:
            args = args[:size]
    try:
        return builtin(receiver, *args)
    except TypeError:
        # A helper called with too few arguments never ran: JS passes `undefined`.
        missing = _js_helper("_js_member_missing")(receiver, builtin, len(args))
        if not missing:
            raise
    return builtin(receiver, *args, *missing)


def _js_call_member(receiver, key, text, count=-1, read=_js_get):
    # ADLC B3 (#27): the function of `receiver.key(...)`, `key` neither a builtin method nor a
    # compiled class's method: the property's value, then called with the arguments. The receiver
    # is read first (a nullish one raises before any argument runs); a non-function answers a
    # callable raising `<text> is not a function`. J105-FM3: the receiver is `this` for a function
    # that reads it. J105-FMX (B1): `count` is the arguments passed (`-1`: a spread); a function
    # declaring another number gets `undefined` padding and extras dropped, as in JS; `read` is
    # `getattr` for `this.f` of a bag or shadowing member (its attribute: the method until shadowed).
    if receiver is None or receiver is _JS_UNDEFINED:
        return _js_get(receiver, key)
    if isinstance(receiver, _JsViewBase):
        # J105-VR3: a DataView's `getInt8` and the like, called where they are read (`_binary`).
        return receiver._js_method(key)
    if type(receiver) is _JsWeakRef and key == "deref":
        # J105-RF2 (7.3): `ref.deref()`.
        return receiver.deref
    try:
        fn = read(receiver, key)
    except TypeError:
        if type(receiver) is _JsBigInt and key in _JS_BIGINT_METHODS:
            # J105-BI1: a BigInt's own methods, called where they are read (`_js_get` refuses to
            # read one as a value; the handler costs nothing on the path that does not raise).
            return _js_bigint_method(receiver, key)
        raise
    # J105-FM3 (FM1 spec 3.2): JS passes the receiver as `this`; a function that reads it gets it
    # (a Python function first: the common case, one type test; FMX B1: kept as is when its
    # parameter count is `count` or it takes a rest).
    if type(fn) is _JS_FN:
        code = fn.__code__
        if code in _JS_THIS_FNS:
            if code.co_argcount == count:
                return _js_functools.partial(fn, _js_this=receiver)
            return _js_functools.partial(_js_this_call_star, fn, receiver)
        if code.co_argcount == count or code.co_flags & 4:
            return fn
        return _js_functools.partial(_js_loose_call_star, fn)
    if isinstance(fn, type):
        # J105-BYX (BYR B2): `U.from(...)` with `U` a typed-array class value: its static, called
        # with this = U (read as a value it is a class whose call throws, as Node's unbound one).
        bound = getattr(fn, "_js_static_bound", None)
        if bound is not None and getattr(fn, "_js_static_owner", None) is receiver:
            return bound
        _js_submodule("_class")
        return _js_functools.partial(_js_cls_no_new, fn)
    if _js_typeof(fn) != "function":

        def not_callable(*_args):
            raise _JsTypeError(f"{text} is not a function")

        return not_callable
    if type(fn) is not _JsBound and type(fn) is not _JsMethodValue and _js_code(fn) is not None:
        if _js_takes_this(fn):
            return _js_functools.partial(_js_this_call_star, fn, receiver)
        return _js_functools.partial(_js_loose_call_star, fn)
    return _js_with_this(fn, receiver)


# J105-FMX (B1): module-level, so `_js_call_member` makes no closure cell per call.
def _js_loose_call_star(fn, *args):
    return _js_call_loose(fn, args)


def _js_this_call_star(fn, this, *args):
    return _js_call_this(fn, this, args)


def _js_call_value(fn, text, *args):
    # ADLC B3 (#27): `fn(...args)` for a value read at run time (an optional call's callee): Node's
    # `<text> is not a function` unless it is one; a compiled class called without `new` is outside
    # the subset. J105-BYX: a typed array's `from` / `of` read as a value is such a class (`_js_bin_unbound`); its call
    # throws V8's TypeError.
    if type(fn) is _JS_FN:
        # J105-FMX (B1): JS's arity, one length test when it matches.
        code = fn.__code__
        if code.co_argcount == len(args) or code.co_flags & 4:
            return fn(*args)
        return _js_call_loose(fn, args)
    if type(fn) is _JsMethodValue or type(fn) is _JsBound:
        return fn(*args)
    if isinstance(fn, type):
        if getattr(fn, "_js_static_bound", None) is not None:
            return fn(*args)
        _js_submodule("_class")
        return _js_cls_no_new(fn, *args)
    if _js_typeof(fn) != "function":
        raise _JsTypeError(f"{text} is not a function")
    return _js_call_loose(fn, args) if _js_is_fn(fn) else fn(*args)


# J105-FM3 (FM1 spec 2.1): the code objects of compiled functions that read their own `this`
# (keyword-only `_js_this`); the function itself in a mypyc build.
_JS_THIS_FNS: set = set()


def _js_this_fn(function):
    # J105-FM3: records that the compiled `function` reads its own `this`.
    _JS_THIS_FNS.add(_js_fn_key(function))


# J105-PM (object model 2.5, 6.7, 6.8): each function's own properties; the arguments objects.
# J105-MYC1: mypyc's nested function takes no weak reference, and its `__dict__` passes to the next one
# made in its memory: one with properties is kept for good.
_JS_FN_KEPT: dict = {}


class _JsFnProps(_js_weakref.WeakKeyDictionary):
    def get(self, key, default=None):
        try:
            return self.data.get(_js_weakref.ref(key), default)
        except TypeError:
            return _JS_FN_KEPT.get(key, default)

    def __contains__(self, key):
        try:
            return _js_weakref.ref(key) in self.data
        except TypeError:
            return key in _JS_FN_KEPT

    def __setitem__(self, key, value):
        try:
            super().__setitem__(key, value)
        except TypeError:
            _JS_FN_KEPT[key] = value


_JS_FN_PROPS: _Final = _JsFnProps()
_JS_ARGUMENTS_OBJECTS: _js_weakref.WeakValueDictionary = _js_weakref.WeakValueDictionary()


def _js_takes_this(function):
    if type(function) is _JS_FN:
        return function.__code__ in _JS_THIS_FNS
    try:
        return _js_fn_key(function) in _JS_THIS_FNS
    except TypeError:
        return False


def _js_fn_key(function):
    # J105-MYC1: what one definition's functions share: the code object, or the class mypyc writes for a
    # method or nested function (`<name>_obj`); else itself.
    if type(function) is _JS_BOUND_METHOD:
        function = function.__func__
    if type(function) is _JS_FN:
        return function.__code__
    return type(function) if "_obj" in type(function).__name__ else function


_JS_CODES: dict = {}


def _js_code(function):
    # J105-MYC1: the code object of a function or bound method, `None` for any other callable.
    # mypyc's have none, or one that says it takes nothing: `_js_md_code` finds it, once.
    if type(function) is _JS_BOUND_METHOD:
        function = function.__func__
    key = _js_fn_key(function)
    if type(key) is _js_types.CodeType:
        return key
    if key is function and type(key).__name__ not in _JS_COMPILED_KINDS:
        return None
    return _JS_CODES[key] if key in _JS_CODES else _js_helper("_js_md_code")(function, key)


_JS_COMPILED_KINDS: _Final = ("builtin_function_or_method", "Function compiled with mypyc")


def _js_is_fn(value):
    # Whether `value` is a function, interpreted or compiled with mypyc.
    kind = type(value)
    return kind is _JS_FN or callable(value) and kind is not _JS_BOUND_METHOD and _js_code(value) is not None


def _js_call_this(fn, this, args):
    # J105-FM3 (FM1 spec 3.2): `fn` called with `this` (for one that reads its own) and `args`.
    if type(fn) is _JS_FN:
        # J105-FM4: a Python function first (one type test), called with JS's arity.
        code = fn.__code__
        if code in _JS_THIS_FNS:
            size = code.co_argcount
            if size != len(args) and not code.co_flags & 4:
                args = args[:size] if len(args) > size else (*args, *([_JS_UNDEFINED] * (size - len(args))))
            return fn(*args, _js_this=this)
        if code.co_flags & 4 or code.co_argcount == len(args):
            return fn(*args)
        return _js_call_loose(fn, args)
    if type(fn) is _JsMethodValue or type(fn) is _JsProtoMethod:
        return fn._js_apply(this, args)
    if _js_takes_this(fn):
        return _js_call_loose(_js_functools.partial(fn, _js_this=this), args)
    if isinstance(fn, type):
        _js_submodule("_class")
        return _js_cls_no_new(fn, *args)
    # J105-FM4: any other callable as JS calls it too.
    return _js_call_loose(fn, args)


def _js_with_this(fn, this):
    # J105-FM3: `fn` as a callable that calls it with `this` (`_js_call_this`).
    if type(fn) is _JsMethodValue:
        return lambda *args: fn._js_apply(this, args)
    if type(fn) is not _JsBound and _js_takes_this(fn):
        return _js_functools.partial(fn, _js_this=this)
    return fn


def _js_object_tag(value):
    """J105-FM3 (FM1 spec 7.3): `Object.prototype.toString.call(value)`: `[object <tag>]`
    for each value class the subset has; any other value's is `_rare`'s, or stops loudly."""
    tag = None
    if value is _JS_UNDEFINED:
        tag = "Undefined"
    elif value is None:
        tag = "Null"
    elif isinstance(value, bool):
        tag = "Boolean"
    elif isinstance(value, (int, float)):
        tag = "Number"
    elif isinstance(value, str):
        tag = "String"
    elif isinstance(value, list):
        tag = "Array"
    elif type(value) is _JsObj and _JS_ARGUMENTS_OBJECTS.get(id(value)) is value:
        tag = "Arguments"
    elif type(value) is dict or type(value) is _JsNullProto:
        tag = "Object"
    elif type(value) is _JsModuleNs:
        tag = "Module"
    elif (
        type(value) is _JsObj
        or isinstance(value, (_JsWeakMap, _JsWeakSet, _JsWeakRef, _JsProxyBase))
        or getattr(type(value), "_js_wrapper_tag", None) is not None
    ):
        # J105-RF1 / RF2 (4.3, 5.6, 7.1, 7.3; `_object.py`).
        if "_object" not in _JS_LOADED:
            _js_submodule("_object")
        tag = _js_ob_object_tag(value)
    elif isinstance(value, _JsBigInt):
        tag = "BigInt"
    elif type(value) is _JsSymbol:
        tag = "Symbol"
    elif isinstance(value, _JsRegExp):
        tag = "RegExp"
    elif isinstance(value, _JsMap):
        tag = "Map"
    elif isinstance(value, _JsSet):
        tag = "Set"
    elif isinstance(value, _JsTimeBase) and type(value).__name__ == "_JsDate":
        tag = "Date"
    elif isinstance(value, _JS_OBJECT_CLASS):
        # An Error (any subclass) is `Error`; any other compiled class instance `Object`.
        tag = "Error" if isinstance(value, BaseException) else "Object"
    elif _js_typeof(value) == "function":
        # J105-AS2: an async function of package mode is `[object AsyncFunction]`.
        # J105-ASX: an async generator function `[object AsyncGeneratorFunction]`.
        tag = _js_is_async_fn(value) or "Function"
        if value in _JS_FN_PROPS:
            own = _js_get(value, _JS_SYM_TO_STRING_TAG)
            tag = own if type(own) is str else tag
    elif type(value).__name__ == "_JsPromise":
        # J105-AS1: a promise of package mode (`_async`), `[object Promise]`.
        tag = "Promise"
    elif type(value).__name__ == "_JsAsyncGenerator":
        # J105-AS2: an async generator object of package mode, `[object AsyncGenerator]`.
        tag = "AsyncGenerator"
    if tag is None:
        tag = _js_helper("_js_member_object_tag")(value)
    return f"[object {tag}]"


def _js_object_proto_tostring(*_args, _js_this=_JS_UNDEFINED):
    """J105-FM3: `Object.prototype.toString` read as a value: called, it tags its `this`."""
    return _js_object_tag(_js_this)


_js_this_fn(_js_object_proto_tostring)


def _js_object_proto_has_own_property(key=_JS_UNDEFINED, *_args, _js_this=_JS_UNDEFINED):
    """J105-FMX (gate: dequal, qs): `Object.prototype.hasOwnProperty` read as a value
    (`var has = Object.prototype.hasOwnProperty; has.call(o, k)`): the key converted first, then
    its `this` (nullish is V8's TypeError), then the own-property test (`_js_has_own`)."""
    return _js_has_own(_js_this, key)


def _js_object_proto_property_is_enumerable(key=_JS_UNDEFINED, *_args, _js_this=_JS_UNDEFINED):
    """J105-FMX: `Object.prototype.propertyIsEnumerable` read as a value: an own property of its
    `this` that is enumerable (an array's or string's `length`, an Error's `stack` / `message` /
    `errors`, a RegExp's `lastIndex` and `Object.prototype`'s own members are not).
    J105-RFX: a side record's or a proxy's own property (`_object.py`)."""
    if type(key) is not str and type(key) is not _JsSymbol and not _js_is_primitive(key):
        key = _js_to_primitive(key, "string")
    this = _js_this
    if type(this) is not dict and (
        isinstance(this, _JsProxyBase)
        or ((type(this) is _JsObj or isinstance(this, _JS_OBJECT_CLASS)) and this._js_side is not None)
    ):
        return _js_module_getattr("_js_ob_proto_property_is_enumerable")(key, _js_this=this)
    if not _js_has_own(_js_this, key):
        return False
    if type(key) is not str:
        key = _js_str(key)
    if type(this) is dict:
        return True
    if isinstance(this, (list, str)):
        return key != "length"
    if isinstance(this, _JS_ERROR_CLASS) and key in ("stack", "message", "errors"):
        return False
    if isinstance(this, _JsRegExp) or this is _JS_OBJECT_PROTOTYPE:
        return False
    return True


_js_this_fn(_js_object_proto_has_own_property)
_js_this_fn(_js_object_proto_property_is_enumerable)

# J105-FMX: the `Object.prototype` methods the compiler lets be read as values, with V8's `name`
# and `length` (`String(f)` is V8's native-code text).
_JS_OBJECT_PROTO_FACES: _Final = {
    _js_object_proto_tostring: ("toString", 0),
    _js_object_proto_has_own_property: ("hasOwnProperty", 1),
    _js_object_proto_property_is_enumerable: ("propertyIsEnumerable", 1),
}


def _js_opt_ref(receiver, key, read=_js_get):
    """J105-FM3 (FM1 spec 3.2): the callee of `receiver.key?.(...)`: `undefined` when the property
    is null or undefined, a function that gets `receiver` as `this` when it is one, else the value
    (the call then raises `<text> is not a function`); `read` as `_js_call_member`'s."""
    fn = read(receiver, key)
    if fn is None:
        return _JS_UNDEFINED
    if fn is _JS_UNDEFINED or not callable(fn):
        return fn
    if _js_takes_this(fn):
        # J105-FMX (B1/B2): with its `this`, called with JS's arity.
        return _js_functools.partial(_js_this_call_star, fn, receiver)
    return _js_with_this(fn, receiver)


def _js_fn_call(fn, text, this=_JS_ABSENT, *args):
    """J105-FM3 (FM1 spec 3.2): `fn.call(this, ...args)`. A value that is no function reads its own
    `call` (`_js_call_member`: V8's read error for a nullish one, `<text> is not a function`)."""
    if _js_typeof(fn) == "function":
        return _js_call_this(fn, _JS_UNDEFINED if this is _JS_ABSENT else this, args)
    return _js_call_member(fn, "call", text)(*(() if this is _JS_ABSENT else (this, *args)))


def _js_to_length(value):
    """ToLength (an array-like's `length`): ToIntegerOrInfinity clamped to [0, 2**53 - 1]."""
    number = _js_to_number(value)
    if number != number or number <= 0:
        return 0
    if number == _js_math.inf:
        return 2**53 - 1
    return min(int(number), 2**53 - 1)


# J105-FM3 (FM1 spec 2.3): one method value per (class that defines it, name).
_JS_METHOD_VALUES: dict = {}


def _js_method_of(receiver, name, first, length):
    # J105-FM3 (FM1 spec 3.6, 6.3): `receiver.name` as a value, `receiver` a compiled instance
    # whose `name` is a sync method: the same `_JsMethodValue` at every read. `first` is the `this`
    # property the method reads first (`""`: none; `None`: unknown), `length` its JS length. An own
    # property, or a receiver that is no compiled instance, reads as `_js_get` does.
    if receiver is None or receiver is _JS_UNDEFINED:
        raise _JsTypeError(f"Cannot read properties of {_js_str(receiver)} (reading '{name}')")
    if not isinstance(receiver, _JS_OBJECT_CLASS) or name in receiver.__dict__:
        return _js_get(receiver, name)
    for owner in type(receiver).__mro__:
        fn = owner.__dict__.get(name)
        if fn is not None:
            break
    else:
        return _js_get(receiver, name)
    if type(fn) is not _JS_FN and not _js_is_fn(fn):
        return _js_get(receiver, name)
    value = _JS_METHOD_VALUES.get((owner, name))
    if value is None:
        value = _JS_METHOD_VALUES[(owner, name)] = _JsMethodValue(owner, name, fn, first, length)
    else:
        if value._js_first is None:
            value._js_first = first
        if value._js_length is None:
            value._js_length = length
    return value


@_mypyc_attr(native_class=False)
class _JsMethodValue:
    """J105-FM3 (FM1 spec 3.6): a compiled class's method as a value. With an instance as `this`
    it runs; with nullish `this` and a first step reading `this`, V8's read error; with any other
    `this`, `_js_cls_apply`."""

    __slots__ = ("_js_owner", "_js_name", "_js_fn", "_js_first", "_js_length", "_js_static")

    def __init__(self, owner, name, fn, first, length):
        self._js_owner = owner
        self._js_name = name
        self._js_fn = fn
        self._js_first = first
        self._js_length = length
        self._js_static = False

    def __call__(self, *args):
        return self._js_apply(_JS_UNDEFINED, args)

    def _js_apply(self, this, args):
        if self._js_static:
            # J105-PM2: a static method that reads `this` is handed the receiver.
            return _js_call_this(self._js_fn, this, args)
        if isinstance(this, self._js_owner) or self._js_first == "":
            return _js_call_loose(self._js_fn, [this, *args])
        if (this is None or this is _JS_UNDEFINED) and self._js_first is not None:
            raise _JsTypeError(
                f"Cannot read properties of {_js_str(this)} (reading '{self._js_first}')"
            )
        return _js_helper("_js_cls_apply")(self, this, args)

    def _js_face(self, key):
        if key == "name":
            return self._js_name
        if self._js_length is None:
            raise TypeError("crabpot: reading 'length' of a function is outside the subset")
        return self._js_length


@_mypyc_attr(native_class=False)
class _JsBound:
    """J105-FM3 (FM1 spec 2.2): a bound function: however called, it calls its target with its
    own `this` and partials first. `new` of one is refused (the prototype model)."""

    # J105-G1C row 4: weak-referable, so it can hold own properties (`_JS_FN_PROPS`, object model 6.7).
    __slots__ = ("_js_target", "_js_this", "_js_partials", "__weakref__")

    def __init__(self, target, this, partials):
        self._js_target = target
        self._js_this = this
        self._js_partials = _js_b_tuple(partials)

    def __call__(self, *args):
        return _js_call_this(self._js_target, self._js_this, (*self._js_partials, *args))

    def _js_face(self, key):
        """`name` (`bound <target's name>`) or `length` (the target's, less the partials, not
        below 0), from the target's own face."""
        inner = _js_get(self._js_target, key)
        if key == "name":
            return "bound " + (inner if type(inner) is str else "")
        if type(inner) is not int:
            return 0
        return max(0, inner - len(self._js_partials))


@_mypyc_attr(native_class=False)
class _JsBuiltin:
    """J105-FM4 (FM1 spec 7.1): a builtin function or constructor as a value (`String`, `Map`,
    `parseInt`, ...), one object per builtin (`===` is identity). Called, it runs its call row's
    helper with JS's arguments; `new` (`_js_new`) runs its `new` row's. Helpers resolve at first
    use. `name`/`length` are Node's; a static with a value row reads as it, else a loud stop."""

    __slots__ = ("_js_label", "_js_length", "_js_call", "_js_lo", "_js_hi", "_js_make", "_js_statics")

    def __init__(self, name, length, call, lo, hi, make=None, statics=None):
        self._js_label = name
        self._js_length = length
        self._js_call = call
        self._js_lo = lo
        self._js_hi = hi
        self._js_make = make
        self._js_statics = statics

    def __call__(self, *args):
        call = self._js_call
        if call is None:
            raise _JsTypeError(f"Constructor {self._js_label} requires 'new'")
        if call == "":
            raise TypeError(f"crabpot: calling {self._js_label} without new is outside the subset")
        if len(args) > self._js_hi:
            args = args[: self._js_hi]
        elif len(args) < self._js_lo:
            args = (*args, *([_JS_UNDEFINED] * (self._js_lo - len(args))))
        return _js_helper(call)(*args)

    def _js_construct(self, args):
        make = self._js_make
        if make is None:
            raise TypeError(f"crabpot: new {self._js_label} is outside the subset")
        return _js_helper(make)(*args)

    def _js_face(self, key):
        return self._js_label if key == "name" else self._js_length

    def _js_read(self, key):
        if key == "name" or key == "length":
            return self._js_face(key)
        statics = self._js_statics
        if statics is not None and key in statics:
            return _JS_BUILTIN_VALUES[statics[key]]
        if key == "prototype" and self._js_label in _JS_BUILTIN_PROTO_LABELS:
            # J105-G1C: `Ctor.prototype` read through a value (lodash's `isPrototype`).
            return _JS_OBJECT_PROTOTYPE if self._js_label == "Object" else _js_builtin_prototype(self._js_label)
        if self._js_label == "Object":
            # J105-G1CY (G1CR m1): `_rare`'s
            return _js_helper("_js_member_object_static")(key)
        raise TypeError(
            f"crabpot: reading {_js_str(key)!r} of the builtin {self._js_label} is outside the subset"
        )


_JS_BUILTIN_PROTO_LABELS: _Final = frozenset("Object Number String Boolean Array Date RegExp Map Set File".split())


def _js_helper(name):
    """J105-FM4: the runtime helper `name` (a core global, else a submodule's, loaded now)."""
    helper = _js_b_globals().get(name)
    return _js_module_getattr(name) if helper is None else helper


def _js_fx_string(*args):
    """`String(...)` called through its value: no argument is `''`, else ToString of the first;
    J105-FMX (m3): a Symbol is its descriptive string, as `String` alone answers it."""
    if args and type(args[0]) is _JsSymbol:
        return _js_symbol_text(args[0])
    return "" if not args else _js_str(args[0])


def _js_fx_array(*args):
    """`Array(...)` / `new Array(...)` through its value: the arguments as the array's items; one
    argument is `_js_array_holey`'s (a number is a length)."""
    if len(args) == 1:
        return _js_array_holey(args[0])
    return list(args)


def _js_fx_object(value=_JS_UNDEFINED, *_rest):
    """`Object(v)` / `new Object(v)` through its value: `{}` for null or undefined, an object
    itself; a primitive its wrapper (J105-RF2, `_object.py`)."""
    if value is None or value is _JS_UNDEFINED:
        return {}
    if _js_is_primitive(value) or type(value) is _JsSymbol:
        return _js_module_getattr("_js_ob_object")(value)
    return value


def _js_fx_regexp(pattern=_JS_UNDEFINED, flags=_JS_UNDEFINED, *_rest):
    """`RegExp(p)` called without `new`: `p` itself when it is a RegExp and no flags are given."""
    if isinstance(pattern, _JsRegExp) and flags is _JS_UNDEFINED:
        return pattern
    return _js_helper("_js_regexp_new")(pattern, flags)


def _js_fx_map(entries=_JS_UNDEFINED, *_rest):
    return _JsMap(None if entries is _JS_UNDEFINED else entries)


def _js_fx_set(items=_JS_UNDEFINED, *_rest):
    return _JsSet(None if items is _JS_UNDEFINED else items)


_JS_INF: _Final = 1 << 30
# J105-FM4: (name, length, call helper or None / "" , lo, hi, new helper, statics) of each builtin value;
# a static is (owner, name) -> the key of its own entry. The helpers are the rows' (dictionary/ecma).
_JS_BUILTIN_TABLE: _Final = {
    "String": ("String", 1, "_js_fx_string", 0, 1, None, {"fromCharCode": "String.fromCharCode", "fromCodePoint": "String.fromCodePoint"}),
    "Number": ("Number", 1, "_js_number", 0, 1, None, {"isInteger": "Number.isInteger", "isNaN": "Number.isNaN", "isFinite": "Number.isFinite", "isSafeInteger": "Number.isSafeInteger", "parseInt": "parseInt", "parseFloat": "parseFloat"}),
    "Boolean": ("Boolean", 1, "_js_boolean", 0, 1, None, None),
    "Array": ("Array", 1, "_js_fx_array", 0, _JS_INF, "_js_fx_array", {"isArray": "Array.isArray"}),
    "Object": ("Object", 1, "_js_fx_object", 0, 1, "_js_fx_object", {"keys": "Object.keys", "values": "Object.values", "entries": "Object.entries", "freeze": "Object.freeze", "isFrozen": "Object.isFrozen", "getPrototypeOf": "Object.getPrototypeOf", "hasOwn": "Object.hasOwn", "fromEntries": "Object.fromEntries", "assign": "Object.assign", "is": "Object.is", "create": "_JS_OB_V_CREATE", "defineProperty": "Object.defineProperty", "getOwnPropertySymbols": "_JS_OB_V_GETOWNPROPERTYSYMBOLS"}),
    "Date": ("Date", 7, "_js_dt_call", 0, 7, "_js_dt_new", {"now": "Date.now", "parse": "Date.parse", "UTC": "Date.UTC"}),
    "RegExp": ("RegExp", 2, "_js_fx_regexp", 0, 2, "_js_regexp_new", None),
    "Map": ("Map", 0, None, 0, 0, "_js_fx_map", None),
    "Set": ("Set", 0, None, 0, 0, "_js_fx_set", None),
    # J105-G1X (from J105-G1C): `root.Promise` / `root.WeakMap` read off the global object (lodash-es `getNative`).
    "WeakMap": ("WeakMap", 0, None, 0, 0, "_JsWeakMap", None),
    "Promise": ("Promise", 1, "", 0, 0, "_js_p_new", {"resolve": "Promise.resolve", "reject": "Promise.reject", "all": "Promise.all", "allSettled": "Promise.allSettled", "race": "Promise.race"}),
    "Promise.resolve": ("resolve", 1, "_js_p_resolve", 1, 1, None, None),
    "Promise.reject": ("reject", 1, "_js_p_reject", 1, 1, None, None),
    "Promise.all": ("all", 1, "_js_p_all", 1, 1, None, None),
    "Promise.allSettled": ("allSettled", 1, "_js_p_all_settled", 1, 1, None, None),
    "Promise.race": ("race", 1, "_js_p_race", 1, 1, None, None),
    "ArrayBuffer": ("ArrayBuffer", 1, None, 0, 0, "_js_bin_arraybuffer_new", {"isView": "ArrayBuffer.isView"}),
    "DataView": ("DataView", 1, None, 0, 0, "_js_bin_dataview_new", None),
    "Uint8Array": ("Uint8Array", 3, None, 0, 0, "_js_bin_uint8array_new", None),
    "parseInt": ("parseInt", 2, "_js_parse_int", 2, 2, None, None),
    "parseFloat": ("parseFloat", 1, "_js_parse_float", 1, 1, None, None),
    "encodeURI": ("encodeURI", 1, "_js_encode_uri", 1, 1, None, None),
    "encodeURIComponent": ("encodeURIComponent", 1, "_js_encode_uri_component", 1, 1, None, None),
    "decodeURI": ("decodeURI", 1, "_js_decode_uri", 1, 1, None, None),
    "decodeURIComponent": ("decodeURIComponent", 1, "_js_decode_uri_component", 1, 1, None, None),
    "isNaN": ("isNaN", 1, "_js_global_is_nan", 1, 1, None, None),
    "isFinite": ("isFinite", 1, "_js_global_is_finite", 1, 1, None, None),
    "Array.isArray": ("isArray", 1, "_js_is_array", 1, 1, None, None),
    "Object.keys": ("keys", 1, "_js_object_keys", 1, 1, None, None),
    "Object.values": ("values", 1, "_js_object_values", 1, 1, None, None),
    "Object.entries": ("entries", 1, "_js_object_entries", 1, 1, None, None),
    "Object.freeze": ("freeze", 1, "_js_freeze", 1, 1, None, None),
    "Object.isFrozen": ("isFrozen", 1, "_js_is_frozen", 1, 1, None, None),
    "Object.getPrototypeOf": ("getPrototypeOf", 1, "_js_get_prototype_of", 1, 1, None, None),
    "Object.hasOwn": ("hasOwn", 2, "_js_object_has_own", 2, 2, None, None),
    "Object.fromEntries": ("fromEntries", 1, "_js_object_from_entries", 1, 1, None, None),
    "Object.assign": ("assign", 2, "_js_object_assign", 1, _JS_INF, None, None),
    "Object.is": ("is", 2, "_js_object_is", 2, 2, None, None),
    # J105-G1X (from J105-G1B): `getNative(Object, 'defineProperty')` (lodash-es) reads it off `Object`.
    "Object.defineProperty": ("defineProperty", 3, "_js_ob_define_property", 3, 3, None, None),
    "Number.isInteger": ("isInteger", 1, "_js_number_is_integer", 1, 1, None, None),
    "Number.isNaN": ("isNaN", 1, "_js_number_is_nan", 1, 1, None, None),
    "Number.isFinite": ("isFinite", 1, "_js_number_is_finite", 1, 1, None, None),
    "Number.isSafeInteger": ("isSafeInteger", 1, "_js_number_is_safe_integer", 1, 1, None, None),
    "String.fromCharCode": ("fromCharCode", 1, "_js_from_char_code", 0, _JS_INF, None, None),
    "String.fromCodePoint": ("fromCodePoint", 1, "_js_from_code_point", 0, _JS_INF, None, None),
    "Date.now": ("now", 0, "_js_now", 0, 0, None, None),
    "Date.parse": ("parse", 1, "_js_date_parse", 1, 1, None, None),
    "Date.UTC": ("UTC", 7, "_js_dt_utc", 0, 7, None, None),
    "ArrayBuffer.isView": ("isView", 1, "_js_bin_is_view", 1, 1, None, None),
    "Math.max": ("max", 2, "_js_max", 0, _JS_INF, None, None),
    "Math.min": ("min", 2, "_js_min", 0, _JS_INF, None, None),
    "Math.floor": ("floor", 1, "_js_floor", 1, 1, None, None),
    "Math.ceil": ("ceil", 1, "_js_ceil", 1, 1, None, None),
    "Math.trunc": ("trunc", 1, "_js_trunc", 1, 1, None, None),
    "Math.round": ("round", 1, "_js_round", 1, 1, None, None),
    "Math.sign": ("sign", 1, "_js_sign", 1, 1, None, None),
    "Math.pow": ("pow", 2, "_js_math_pow", 2, 2, None, None),
    # J105-FMX, J105-EV: what a function's `constructor` answers
    "Function": ("Function", 1, "_js_code_fn", 0, _JS_INF, "_js_code_fn", None),
}


class _JsBuiltinValues(dict):
    """J105-FM4: `_JS_BUILTIN_VALUES[key]`, each builtin value made at its first read."""

    def __missing__(self, key):
        if key[:4] == "_JS_":
            # J105-G1X: a static whose value row's object is a submodule's (`Object.create`, the
            # very `_JS_OB_V_CREATE` `Object.create` reads as).
            value = self[key] = _js_helper(key)
            return value
        name, length, call, lo, hi, make, statics = _JS_BUILTIN_TABLE[key]
        value = self[key] = _JsBuiltin(name, length, call, lo, hi, make, statics)
        return value


_JS_BUILTIN_VALUES: _Final = _JsBuiltinValues()

# J105-FM4: the value rows' names (dictionary/ecma, `emit = "value"`): each builtin's one object;
# a builtin Error constructor is its class (`instanceof` and `x.constructor` answer the class).
_JS_V_STRING: _Final = _JS_BUILTIN_VALUES["String"]
_JS_V_NUMBER: _Final = _JS_BUILTIN_VALUES["Number"]
_JS_V_BOOLEAN: _Final = _JS_BUILTIN_VALUES["Boolean"]
_JS_V_ARRAY: _Final = _JS_BUILTIN_VALUES["Array"]
_JS_V_OBJECT: _Final = _JS_BUILTIN_VALUES["Object"]
_JS_V_DATE: _Final = _JS_BUILTIN_VALUES["Date"]
_JS_V_REGEXP: _Final = _JS_BUILTIN_VALUES["RegExp"]
_JS_V_MAP: _Final = _JS_BUILTIN_VALUES["Map"]
_JS_V_SET: _Final = _JS_BUILTIN_VALUES["Set"]
_JS_V_WEAKMAP: _Final = _JS_BUILTIN_VALUES["WeakMap"]
_JS_V_PROMISE: _Final = _JS_BUILTIN_VALUES["Promise"]
_JS_V_ARRAYBUFFER: _Final = _JS_BUILTIN_VALUES["ArrayBuffer"]
_JS_V_DATAVIEW: _Final = _JS_BUILTIN_VALUES["DataView"]
_JS_V_PARSEINT: _Final = _JS_BUILTIN_VALUES["parseInt"]
_JS_V_PARSEFLOAT: _Final = _JS_BUILTIN_VALUES["parseFloat"]
_JS_V_ENCODEURI: _Final = _JS_BUILTIN_VALUES["encodeURI"]
_JS_V_ENCODEURICOMPONENT: _Final = _JS_BUILTIN_VALUES["encodeURIComponent"]
_JS_V_DECODEURI: _Final = _JS_BUILTIN_VALUES["decodeURI"]
_JS_V_DECODEURICOMPONENT: _Final = _JS_BUILTIN_VALUES["decodeURIComponent"]
_JS_V_ISNAN: _Final = _JS_BUILTIN_VALUES["isNaN"]
_JS_V_ISFINITE: _Final = _JS_BUILTIN_VALUES["isFinite"]
_JS_V_ARRAY_ISARRAY: _Final = _JS_BUILTIN_VALUES["Array.isArray"]
_JS_V_OBJECT_KEYS: _Final = _JS_BUILTIN_VALUES["Object.keys"]
_JS_V_OBJECT_VALUES: _Final = _JS_BUILTIN_VALUES["Object.values"]
_JS_V_OBJECT_ENTRIES: _Final = _JS_BUILTIN_VALUES["Object.entries"]
_JS_V_OBJECT_FREEZE: _Final = _JS_BUILTIN_VALUES["Object.freeze"]
_JS_V_OBJECT_ISFROZEN: _Final = _JS_BUILTIN_VALUES["Object.isFrozen"]
_JS_V_OBJECT_GETPROTOTYPEOF: _Final = _JS_BUILTIN_VALUES["Object.getPrototypeOf"]
_JS_V_OBJECT_HASOWN: _Final = _JS_BUILTIN_VALUES["Object.hasOwn"]
_JS_V_OBJECT_FROMENTRIES: _Final = _JS_BUILTIN_VALUES["Object.fromEntries"]
_JS_V_OBJECT_ASSIGN: _Final = _JS_BUILTIN_VALUES["Object.assign"]
_JS_V_OBJECT_IS: _Final = _JS_BUILTIN_VALUES["Object.is"]
_JS_V_NUMBER_ISINTEGER: _Final = _JS_BUILTIN_VALUES["Number.isInteger"]
_JS_V_NUMBER_ISNAN: _Final = _JS_BUILTIN_VALUES["Number.isNaN"]
_JS_V_NUMBER_ISFINITE: _Final = _JS_BUILTIN_VALUES["Number.isFinite"]
_JS_V_NUMBER_ISSAFEINTEGER: _Final = _JS_BUILTIN_VALUES["Number.isSafeInteger"]
_JS_V_STRING_FROMCHARCODE: _Final = _JS_BUILTIN_VALUES["String.fromCharCode"]
_JS_V_STRING_FROMCODEPOINT: _Final = _JS_BUILTIN_VALUES["String.fromCodePoint"]
_JS_V_DATE_NOW: _Final = _JS_BUILTIN_VALUES["Date.now"]
_JS_V_DATE_PARSE: _Final = _JS_BUILTIN_VALUES["Date.parse"]
_JS_V_DATE_UTC: _Final = _JS_BUILTIN_VALUES["Date.UTC"]
_JS_V_ARRAYBUFFER_ISVIEW: _Final = _JS_BUILTIN_VALUES["ArrayBuffer.isView"]
_JS_V_MATH_MAX: _Final = _JS_BUILTIN_VALUES["Math.max"]
_JS_V_MATH_MIN: _Final = _JS_BUILTIN_VALUES["Math.min"]
_JS_V_MATH_FLOOR: _Final = _JS_BUILTIN_VALUES["Math.floor"]
_JS_V_MATH_CEIL: _Final = _JS_BUILTIN_VALUES["Math.ceil"]
_JS_V_MATH_TRUNC: _Final = _JS_BUILTIN_VALUES["Math.trunc"]
_JS_V_MATH_ROUND: _Final = _JS_BUILTIN_VALUES["Math.round"]
_JS_V_MATH_SIGN: _Final = _JS_BUILTIN_VALUES["Math.sign"]
_JS_V_MATH_POW: _Final = _JS_BUILTIN_VALUES["Math.pow"]


def _js_builtin_prototype(name):
    """J105-FM4: `<name>.prototype` compared by identity (`o === Array.prototype`): the stand-in
    `Object.getPrototypeOf` answers for that builtin's values, which no other value is."""
    proto = _JS_PROTOTYPES.get(name)
    if proto is None:
        proto = _JS_PROTOTYPES[name] = _JsPrototype(name + ".prototype")
    return proto

def _js_builtin_kind(value):
    """J105-FM4 (FM1 spec 7.2, 7.3): the `_JS_BUILTIN_TABLE` key of the builtin whose
    instance (or primitive) `value` is; `None` for anything else."""
    kind = type(value)
    if kind is str:
        return "String"
    if kind is bool:
        return "Boolean"
    if kind is int or kind is float:
        return "Number"
    if isinstance(value, list):
        return "Array"
    if kind is dict:
        return "Object"
    if isinstance(value, _JsMap):
        return "Map"
    if isinstance(value, _JsSet):
        return "Set"
    if isinstance(value, _JsRegExp):
        return "RegExp"
    if isinstance(value, _JsViewBase):
        return _JS_VIEW_KINDS.get(kind.__name__)
    return None


_JS_VIEW_KINDS: _Final = {
    "_JsDate": "Date",
    "_JsBinArrayBuffer": "ArrayBuffer",
    "_JsBinDataView": "DataView",
    "_JsBinUint8Array": "Uint8Array",
    "_JsBinUint32Array": "Uint32Array",
}


def _js_new(ctor, text, *args):
    # J105-FM4 (FM1 spec 7.2): `new (ctor)(...args)` of a value: a builtin's `new` row, a
    # compiled class or builtin Error class. Else V8's `<text> is not a constructor`, or outside the
    # subset (a plain function's `new` is the prototype model).
    if type(ctor) is _JsBuiltin:
        return ctor._js_construct(args)
    if isinstance(ctor, type) and _js_b_issubclass(ctor, _JS_OBJECT_CLASS):
        init = ctor.__init__
        code = init.__code__ if type(init) is _JS_FN else _js_code(init)
        if code is not None and not code.co_flags & 4:
            size = max(code.co_argcount - 1, 0)
            if len(args) > size:
                args = args[:size]
            elif len(args) < size:
                args = (*args, *([_JS_UNDEFINED] * (size - len(args))))
        return ctor(*args)
    if _js_typeof(ctor) != "function":
        raise _JsTypeError(f"{text} is not a constructor")
    # J105-PM: a function constructor (6.1)
    _js_submodule("_object")
    return _js_ob_construct(ctor, text, *args)


# ADLC B3 (#27), R2.2: Python cannot retag an existing `dict` / `list` in place, so a frozen plain
# object or array is recorded by identity (the value is kept, so its id stays unique).
_JS_FROZEN: dict = {}
# J105-G1CXb: id of an array with properties of its own -> (the array, {key: value}) (`_js_xp_put`).
_JS_ARRAY_PROPS: dict = {}


def _js_freeze(value):
    """`Object.freeze(value)`: a class instance is flagged; a plain object or an array is recorded
    by identity; a primitive is answered unchanged, as JS does. Anything else is outside the
    subset."""
    if type(value) is _JsObj or (isinstance(value, _JS_OBJECT_CLASS) and value._js_side is not None):
        # J105-RF1 (3.5): a side record freezes in the record.
        _js_submodule("_object")
        return _js_ob_freeze(value)
    if isinstance(value, _JS_OBJECT_CLASS):
        object.__setattr__(value, "_js_frozen", True)
        return value
    if isinstance(value, (dict, list)):
        _JS_FROZEN[id(value)] = value
        return value
    if _js_is_primitive(value):
        return value
    raise TypeError(
        "crabpot: Object.freeze of anything but an object, an array or a primitive is outside"
        " the subset"
    )


def _js_is_frozen(value):
    """`Object.isFrozen(value)`: a primitive is frozen; an object or an array is when
    `Object.freeze` recorded it."""
    if (type(value) is _JsObj or isinstance(value, _JS_OBJECT_CLASS)) and value._js_side is not None:
        return _js_ob_is_frozen(value)
    if isinstance(value, _JS_OBJECT_CLASS):
        return value._js_frozen
    if type(value) is _JsObj:
        return False
    if isinstance(value, (dict, list)):
        return id(value) in _JS_FROZEN
    if _js_is_primitive(value):
        return True
    raise TypeError(
        "crabpot: Object.isFrozen of anything but an object, an array or a primitive is outside"
        " the subset"
    )


def _js_frozen_error(obj, key, exists):
    """The TypeError strict-mode JS raises for a write to a frozen `obj` at `key`: `exists`, the
    property is read only; else the object is not extensible."""
    shape = "[object Array]" if isinstance(obj, list) else "#<Object>"
    if exists:
        return _JsTypeError(f"Cannot assign to read only property '{key}' of object '{shape}'")
    return _JsTypeError(f"Cannot add property {key}, object is not extensible")


def _js_frozen_write(obj, key):
    """A write of `key` on `obj`: `False` when `obj` is not frozen, else the TypeError JS raises.
    Compiled fast paths call it as `_JS_FROZEN and _js_frozen_write(obj, key)`."""
    if id(obj) not in _JS_FROZEN:
        return False
    if type(key) is _JsSymbol:
        # J105-RF1: no frozen value holds a symbol key: an addition, refused.
        raise _JsTypeError(f"Cannot add property {_js_symbol_text(key)}, object is not extensible")
    key = key if isinstance(key, str) else _js_str(key)
    if isinstance(obj, list):
        exists = key == "length" or (
            key.isascii()
            and key.isdigit()
            and str(int(key)) == key
            and int(key) < len(obj)
            and not _js_is_hole(obj, int(key))
        ) or _JS_ARRAY_PROPS and key in _js_xp_props(obj)
    else:
        exists = key in obj
    raise _js_frozen_error(obj, key, exists)


def _js_frozen_array(method, receiver, args):
    """A mutator `receiver.method(...args)` on a frozen array: the TypeError JS raises at the
    first write the method makes, or nothing when it writes nothing. ECMA-262's steps, per
    method; a call whose first write this does not follow raises outside the subset."""
    n = len(receiver)
    read_only = lambda index: _js_frozen_error(receiver, index, True)  # noqa: E731
    length_error = lambda: read_only("length")  # noqa: E731
    if method == "push":
        if not args:
            raise length_error()
        raise _js_frozen_error(receiver, n, False)
    if method == "unshift":
        if not args:
            raise length_error()
        # Existing elements move up first, from the end; an empty array goes straight to index 0.
        raise _js_frozen_error(receiver, n + len(args) - 1 if n else 0, False)
    if method == "pop":
        if n == 0:
            raise length_error()
        raise _JsTypeError(f"Cannot delete property '{n - 1}' of [object Array]")
    if method == "shift":
        # J105-TF1X (B2): ECMA-262 Array.prototype.shift step by step, the first failing step
        # deciding the error: each index k from 1 moves to k - 1 (a present k sets k - 1, read
        # only when k - 1 is there, else an add to a non-extensible object; an absent k deletes
        # k - 1, which fails only when k - 1 is there), then the last index is deleted, then the
        # length is set.
        if n == 0:
            raise length_error()
        for k in range(1, n):
            if not _js_is_hole(receiver, k):
                if _js_is_hole(receiver, k - 1):
                    raise _js_frozen_error(receiver, k - 1, False)
                raise read_only(k - 1)
            if not _js_is_hole(receiver, k - 1):
                raise _JsTypeError(f"Cannot delete property '{k - 1}' of [object Array]")
        if not _js_is_hole(receiver, n - 1):
            raise _JsTypeError(f"Cannot delete property '{n - 1}' of [object Array]")
        raise length_error()
    if method == "reverse":
        if n < 2:
            return
        raise read_only(0)
    if method == "sort":
        if n < 2:
            return
        # The comparator runs on a copy first, as V8 sorts a copy and writes it back.
        _js_m_sort(list(receiver), *args)
        raise read_only(0)
    if method == "copyWithin":
        target, start = args[0], args[1]
        end = args[2] if len(args) > 2 else _JS_UNDEFINED
        to = _js_slice_bound(target, n, 0)
        frm = _js_slice_bound(start, n, 0)
        final = _js_slice_bound(end, n, n)
        count = min(final - frm, n - to)
        if count <= 0:
            return
        if frm < to < frm + count:
            raise read_only(int(to + count - 1))
        raise read_only(int(to))
    if method == "splice":
        begin = _js_slice_bound(args[0], n, 0)
        items = args[2:]
        if len(args) == 1:
            count = n - begin
        else:
            count = min(max(_js_to_integer(args[1]), 0), n - begin)
        count = int(count)
        begin = int(begin)
        added = len(items)
        if added < count:
            if begin < n - count:
                raise read_only(begin + added)
            raise _JsTypeError(f"Cannot delete property '{n - 1}' of [object Array]")
        if added > count:
            if n - count > begin:
                raise _js_frozen_error(receiver, n - count + added - 1, False)
        if added:
            raise _js_frozen_error(receiver, begin, begin < n and not _js_is_hole(receiver, begin))
        raise length_error()
    raise TypeError(f"crabpot: .{method}() on a frozen array is outside the subset")


@_mypyc_attr(native_class=False)
class _JsError(_JsObject, Exception):
    """`Error`: `message` is own only when one was passed; `name` is inherited (`"Error"` for every
    subclass that does not set its own), and `String(e)` is `name: message`."""

    _js_name = "Error"
    _js_own = frozenset({"message", "name", "toString"})
    _js_own_methods = frozenset({"toString"})
    name = "Error"
    message = ""

    def __init__(self, message=_JS_UNDEFINED, *rest):
        if message is _JS_UNDEFINED:
            Exception.__init__(self, "")
        else:
            message = _js_str(message)
            Exception.__init__(self, message)
            if _js_user_defines(self, "message"):
                self.message = message
            else:
                # J105-G6E: an own data property, which runs no setter of the class.
                self.__dict__["message"] = message
        if rest and rest[0] is not _JS_UNDEFINED:
            _js_helper("_js_cls_error_cause")(self, rest[0])

    @classmethod
    def __init_subclass__(cls, **kwargs):
        super().__init_subclass__(**kwargs)
        if "_js_own" in cls.__dict__:
            for key in ("message", "stack", "cause"):
                if isinstance(cls.__dict__.get(key), _js_b_property):
                    # J105-G6E: the constructor's own property of the name is found before it.
                    _js_helper("_js_cls_error_accessor")(cls, key)

    def toString(self):
        name = _js_get(self, "name")
        message = _js_get(self, "message")
        name = "Error" if name is _JS_UNDEFINED else _js_str(name)
        message = "" if message is _JS_UNDEFINED else _js_str(message)
        if name == "":
            return message
        if message == "":
            return name
        return name + ": " + message

    def __str__(self):
        return _js_str(_js_get(self, "message"))


_JS_ERROR_CLASS: type = _JsError


# J103-UX2 (row d): the compiled classes of every `[[python_args]]` family, each with its JS name
# (`new.target.name`). A generated `__init__` reads it to know that `type(self)` is a compiled
# class, for which no Python subclass can define `name` or `message` (`_js_user_defines`), without
# a helper call. Filled by `_JsPyArgsError.__init_subclass__`; a compiled class is never unlisted.
_JS_PY_ARGS_NAMES: dict = {}


@_mypyc_attr(native_class=False)
class _JsPyArgsMessage:
    """J103-UX3 (B2): `message` of a `[[python_args]]` error whose instance holds none: the first
    argument was neither a string nor a number, `None` or `undefined`, so construction left it
    alone (`_js_py_args_message`), as CPython's does. It is made here, at the first read, and
    kept on the instance. A class attribute that is no data descriptor: an instance's own
    `message` (every ordinary error has one) is read without coming here."""

    def __get__(self, obj, cls=None):
        if obj is None:
            return ""
        args = obj.args
        if not args:
            return ""
        message = _js_py_args_late(args[0])
        obj.__dict__["message"] = message
        return message


@_mypyc_attr(native_class=False)
class _JsPyArgsError(_JsError):
    """J103-U4: an `Error` a host's `[[python_args]]` row names, constructed as CPython constructs
    an exception: `__init__` takes any arguments and keeps them as `args`, so `str()`, `repr()` and
    pickling are `Exception`'s. Compiled code reads JS's face: `message` is the first argument as
    `String()` (own only when one was passed; a value JS cannot hold, which only a Python caller
    passes, as `str()`), `name` as for every Error. Compiled subclasses inherit it. J103-UX3
    (B2): construction never walks the first argument and never calls into it; `message` of one
    that is not a string, a number, `None` or `undefined` is made at its first read
    (`_JsPyArgsMessage`)."""

    message = _JsPyArgsMessage()  # type: ignore[assignment]

    def __init__(self, *args):
        Exception.__init__(self, *args)
        if args and not _js_user_defines(self, "message"):
            first = args[0]
            message = first if type(first) is str else _js_py_args_message(first)
            if message is not None:
                # J105-G6E: own, as `_JsError.__init__`'s
                self.__dict__["message"] = message

    __str__ = Exception.__str__

    @classmethod
    def __init_subclass__(cls, **kwargs):
        super().__init_subclass__(**kwargs)
        # J103-UX2 (row d): a compiled subclass (its own `_js_name`) is listed once, when the
        # class is made; a hand-written Python subclass never is.
        name = cls.__dict__.get("_js_name")
        if isinstance(name, str):
            _JS_PY_ARGS_NAMES[cls] = name


def _js_py_args_plain(cls, keys):
    """J103-UX2 (row d): for a hand-written Python subclass `cls` of a `[[python_args]]` class
    (one `_JS_PY_ARGS_NAMES` does not list): its `new.target.name` (`_js_new_target_name`) when no
    class its MRO reaches before the first compiled one defines any of `keys` (so
    `_js_user_defines` is false for each on a new instance), else `None`. Read from the classes'
    live `__dict__` each time: an attribute given to the class later counts."""
    for klass in cls.__mro__:
        own = klass.__dict__
        if "_js_name" in own:
            return cls.__name__
        for key in keys:
            if key in own:
                return None
    return None


def _js_py_args_message(first):
    """A `[[python_args]]` error's `message` at construction, for a first argument that is not
    exactly a `str`: JS's `String()` of a string, a number, a bool, `None` or `undefined`, which
    reads nothing but the value itself. J103-UX3 (B2): for anything else `None`: construction
    does not walk a container (one that holds itself, or 100,000 lists deep, constructs as it does
    under CPython) and does not call a `__str__`; the message is made when it is first read
    (`_js_py_args_late`)."""
    if first is None or first is _JS_UNDEFINED or isinstance(first, (str, int, float)):
        return _js_str(first)
    return None


_JS_PY_ARGS_DEPTH: _Final = 200


def _js_py_args_late(first):
    """J103-UX3 (B2): the `message` of a first argument `_js_py_args_message` left alone, at its
    first read: JS's `String()`, or `str()` for a value JS cannot hold (only a Python caller
    passes one). A list is joined as JS joins it: one that is already being joined (it holds
    itself) is the empty string; one nested deeper than `_JS_PY_ARGS_DEPTH` lists raises
    `RecursionError` (JS throws a RangeError there), interpreted and compiled alike."""
    try:
        if isinstance(first, list):
            return _js_py_args_join(first, [])
        return _js_str(first)
    except TypeError:
        return str(first)


def _js_py_args_join(items, path):
    if len(path) >= _JS_PY_ARGS_DEPTH:
        raise _js_b_RecursionError(
            f"crabpot: String() of a list nested deeper than {_JS_PY_ARGS_DEPTH} lists"
        )
    for held in path:
        if held is items:
            return ""
    path.append(items)
    try:
        parts = []
        for item in items:
            if _js_is_nullish(item):
                parts.append("")
            elif isinstance(item, list):
                parts.append(_js_py_args_join(item, path))
            else:
                parts.append(_js_str(item))
        return _js_from_units(",".join(parts))
    finally:
        path.pop()


def _js_user_defines(obj, key):
    """J103-UX (review F2): whether a Python subclass of a compiled class defines `key` itself: on
    the instance already (set before `super().__init__`), or as a class attribute or property of a
    class `type(obj)`'s MRO reaches before the first compiled one (a class with its own `_js_name`).
    The v0.40 base was `Exception`, so such a subclass's `name` and `message` were its own."""
    if key in obj.__dict__:
        return True
    cls = type(obj)
    if "_js_name" in cls.__dict__:
        # A compiled class (the common case): nothing above it is a Python subclass's.
        return False
    for klass in cls.__mro__:
        own = klass.__dict__
        if "_js_name" in own:
            return False
        if key in own:
            return True
    return False


def _js_init_own(obj, key, value):
    """J103-UX (review F2): `this.k = v` in a `[[python_args]]` class's constructor: set unless a
    Python subclass defines `k` itself (`_js_user_defines`). A new instance is never frozen and the
    key is no property of its class (that would be the subclass's own), so the write skips
    `_JsObject.__setattr__`'s check, as `message`'s does."""
    if not _js_user_defines(obj, key):
        object.__setattr__(obj, key, value)


def _js_class_doc(cls, doc):
    """J103-U4: a `[[python_args]]` row's docstring, set on the class after its statement (mypyc
    gives a non-native class a filler `__doc__` after its body runs)."""
    cls.__doc__ = doc


def _js_new_target_name(obj):
    """`new.target.name` in a constructor: the name of the class `new` was called on (a compiled
    class's JS name, a Python subclass's own name)."""
    cls = type(obj)
    name = cls.__dict__.get("_js_name")
    return name if isinstance(name, str) else cls.__name__


@_mypyc_attr(native_class=False)
class _JsTypeError(_JsError, TypeError):
    _js_name = "TypeError"
    name = "TypeError"


@_mypyc_attr(native_class=False)
class _JsRangeError(_JsError, ValueError):
    _js_name = "RangeError"
    name = "RangeError"


@_mypyc_attr(native_class=False)
class _JsSyntaxError(_JsError, ValueError):
    _js_name = "SyntaxError"
    name = "SyntaxError"


@_mypyc_attr(native_class=False)
class _JsEvalError(_JsError):
    """J105-VR2: `EvalError`, which the eval-class rows throw (`_js_code_generation_disallowed`)."""

    _js_name = "EvalError"
    name = "EvalError"


@_mypyc_attr(native_class=False)
class _JsReferenceError(_JsError, NameError):
    _js_name = "ReferenceError"
    name = "ReferenceError"


@_mypyc_attr(native_class=False)
class _JsUriError(_JsError):
    """J105-VR2: `URIError` as `new URIError(m)` makes it."""

    _js_name = "URIError"
    name = "URIError"


@_mypyc_attr(native_class=False)
class _JsAggregateError(_JsError):
    """J105-FM4 (driver note 3): `AggregateError(errors, message)`: `message` as Error's, then
    `errors`, an array of what `errors` iterates; what does not iterate is V8's TypeError."""

    _js_name = "AggregateError"
    name = "AggregateError"

    def __init__(self, errors=_JS_UNDEFINED, message=_JS_UNDEFINED, *rest):
        _JsError.__init__(self, message, *rest)
        if isinstance(errors, (list, str, _JsMap, _JsSet, _JS_ITER_TYPES)):
            self.errors = list(errors)
            return
        if errors is _JS_UNDEFINED:
            shown = "undefined"
        elif errors is None:
            shown = "object null"
        elif type(errors) is bool or type(errors) is int or type(errors) is float:
            shown = _js_typeof(errors) + " " + _js_str(errors)
        elif type(errors) is dict:
            shown = "object"
        else:
            raise TypeError("crabpot: AggregateError of this value is outside the subset")
        raise _JsTypeError(f"{shown} is not iterable (cannot read property Symbol(Symbol.iterator))")


# J105-FM4, J105-EV2: a builtin Error constructor as a value is its class, with V8's `length` and statics.
for _js_c, _js_n in ((_JsError, 1), (_JsTypeError, 1), (_JsRangeError, 1), (_JsSyntaxError, 1),
                     (_JsEvalError, 1), (_JsReferenceError, 1), (_JsUriError, 1), (_JsAggregateError, 2)):
    _js_c._js_length = _js_n
_JsError._js_s_stackTraceLimit = 10
for _js_c in ("captureStackTrace", "isError", "prepareStackTrace"):
    _js_n = lambda *v, k=_js_c: _js_helper("_js_error_static")(k, *v)
    setattr(_JsError, "_js_s_" + _js_c, _js_static_accessor(_js_n, _js_n))
del _js_c, _js_n
_JS_V_ERROR: _Final = _JsError
_JS_V_TYPEERROR: _Final = _JsTypeError
_JS_V_RANGEERROR: _Final = _JsRangeError
_JS_V_SYNTAXERROR: _Final = _JsSyntaxError
_JS_V_EVALERROR: _Final = _JsEvalError
_JS_V_REFERENCEERROR: _Final = _JsReferenceError
_JS_V_URIERROR: _Final = _JsUriError
_JS_V_AGGREGATEERROR: _Final = _JsAggregateError


def _js_code_generation_disallowed(*_args):
    """`new Function(...)`, `Function(...)` and `eval(...)` as Node runs them with
    `--disallow-code-generation-from-strings` (the owner's eval-class ruling): nothing is
    evaluated; the arguments were, so their effects happened, and then an `EvalError` is thrown,
    whatever the arguments are (`eval(42)` and `Function()` throw too)."""
    raise _JsEvalError("Code generation from strings disallowed for this context")


@_mypyc_attr(native_class=False)
class _JsGlobalThis:
    """J105-VR2: `globalThis` (and what `Function('return this')()` answers): one object, compared by
    identity; it answers `_JS_GLOBAL_THIS_KEYS` and a program's own `__name`s. Any other use is a loud
    refusal (`_js_get`, `_js_str`): the subset does not model what the host defines."""

    __slots__ = ()


_JS_GLOBAL_THIS: _Final = _JsGlobalThis()
# The properties of the global object the subset answers (`_js_get`): the runtime name of each value, None for
# `undefined` (Node has no `self`), a tuple of the value of one the program wrote.
_JS_GLOBAL_THIS_KEYS: _Final = {
    "crypto": "_JS_BIN_CRYPTO",
    "process": "_JS_NODE_PROCESS",
    "console": "_JS_NODE_CONSOLE",
    "navigator": "_JS_NODE_NAVIGATOR",
    "global": "_JS_GLOBAL_THIS",
    "globalThis": "_JS_GLOBAL_THIS",
    "self": None,
    # J105-G1X (from J105-G1B): the builtins a package reads off the global object (lodash-es
    # `root.Symbol`, `global.Object === Object`): the very values the global names read as.
    "Function": "_JS_CODE_FUNCTION",
    "eval": "_JS_CODE_EVAL",
    "Object": "_JS_V_OBJECT",
    "Symbol": "_JS_OB_SYMBOL",
    "Map": "_JS_V_MAP",
    "Set": "_JS_V_SET",
    "WeakMap": "_JS_V_WEAKMAP",
    "Promise": "_JS_V_PROMISE",
    "Date": "_JS_V_DATE",
    "DataView": "_JS_V_DATAVIEW",
    "Uint8Array": "_JS_BIN_UINT8ARRAY",
    "Buffer": "_JS_BIN_BUFFER",
}


def _js_global_own(obj, key):
    """J105-EV2: no `__name` is a property of Node's global object: a program's own."""
    return obj is _JS_GLOBAL_THIS and str(key)[:2] == "__" and key not in _JS_OBJECT_PROTO_NAMES


def _js_tdz(name):
    """J105-SC1: a read of a block-scoped binding before its declaration has run (its temporal
    dead zone), which the compiler proves statically: Node's ReferenceError."""
    raise _JsReferenceError(f"Cannot access '{name}' before initialization")


def _js_not_defined(name):
    """J105-MO1: a read of `name`, a global an ES module does not have (`module`, `exports`,
    `require`): Node's ReferenceError."""
    raise _JsReferenceError(f"{name} is not defined")


def _js_loaded_module(package, ref):
    """J105-MO1: the loaded module the relative reference `ref` (`.x`, `..a.x`) names from
    `package`, or `None` when it is not loaded (yet)."""
    dots = len(ref) - len(ref.lstrip("."))
    parts = package.split(".")
    base = ".".join(parts[: len(parts) - dots + 1])
    return _js_sys.modules.get(f"{base}.{ref[dots:]}" if ref[dots:] else base)


def _js_cycle_getattr(module_globals, names, live):
    """J105-MO1: the `__getattr__` of a module of an ordered import cycle, for a name it does not
    hold yet. A re-export (`live`: Python name -> (relative module reference, attribute)) reads
    the module it names among the loaded modules, whoever loaded it (one not loaded yet has not
    initialized it); an export not initialized yet (`names`: Python name -> JS name) is Node's
    ReferenceError."""

    def __getattr__(name):
        if name in live:
            ref, attr = live[name]
            module = _js_loaded_module(module_globals["__package__"], ref)
            if module is not None:
                try:
                    return getattr(module, attr)
                except (_JsReferenceError, AttributeError):
                    if name not in names:
                        raise
        if name in names:
            raise _JsReferenceError(f"Cannot access '{names[name]}' before initialization")
        raise AttributeError(f"module {module_globals['__name__']!r} has no attribute {name!r}")

    return __getattr__


class _JsPendingModule:
    """J105-MO1: a module of an ordered import cycle, read before this module's import of it has
    bound it (the cycle is still loading): each read looks it up among the loaded modules; one not
    loaded yet has initialized nothing (`names`: Python name -> JS name, Node's ReferenceError).
    The import then binds the module itself in its place."""

    __slots__ = ("_js_pkg", "_js_ref", "_js_names")

    def __init__(self, package, ref, names):
        self._js_pkg = package
        self._js_ref = ref
        self._js_names = names

    def __getattr__(self, attr):
        module = _js_loaded_module(self._js_pkg, self._js_ref)
        if module is not None:
            return getattr(module, attr)
        raise _JsReferenceError(
            f"Cannot access '{self._js_names.get(attr, attr)}' before initialization"
        )


def _js_tdz_put(module_globals, name, js_name, value):
    """J105-MOX (MOR M1): a write of a module-level `let` from a function a cycle partner may run
    before the declaration does: Node's ReferenceError (after the value is evaluated, as PutValue
    throws) while the binding is unbound, else `value`."""
    if name not in module_globals:
        raise _JsReferenceError(f"Cannot access '{js_name}' before initialization")
    return value


def _js_cycle_get(module, attr, name):
    """J105-MO1: `module.attr` for an importer whose local name is `name`: Node's ReferenceError
    names the importer's binding."""
    try:
        return getattr(module, attr)
    except _JsReferenceError:
        raise _JsReferenceError(f"Cannot access '{name}' before initialization") from None


@_mypyc_attr(native_class=False)
def _js_receiver_text(obj):
    """J105-SYX (B7): how V8 names an instance receiver in `Cannot set property ... which has only
    a getter`: an Error (of any subclass, whatever its `name` or message) by its builtin
    constructor's name, `Error`, `TypeError`, ...; any other object as `#<Class>`."""
    if isinstance(obj, _JsError):
        for klass in type(obj).__mro__:
            if klass in _JS_BUILTIN_ERRORS:
                return klass._js_name
    return f"#<{obj._js_name}>"


def _js_getter_only(obj, key):
    """V8's strict-mode TypeError for a write to a getter-only accessor of an instance."""
    return _JsTypeError(
        f"Cannot set property {key} of {_js_receiver_text(obj)} which has only a getter"
    )


_JS_BUILTIN_ERRORS: _Final = frozenset(
    {
        _JsError,
        _JsTypeError,
        _JsRangeError,
        _JsSyntaxError,
        _JsEvalError,
        _JsReferenceError,
        _JsUriError,
    }
)


class _JsThrownValue(Exception):
    """A JS throw of `value`, which is not an Error (J105-GF3). A Python caller catches this class
    and reads `.value`; its text is the line Node prints for the value uncaught."""

    def __init__(self, value):
        self.value = value

    def __str__(self):
        return _js_helper("_js_insp_thrown")(self.value)


def _js_throw(value):
    """What `throw value` raises: an Error (any Python exception) itself, else a `_JsThrownValue`."""
    if isinstance(value, BaseException):
        return value
    return _JsThrownValue(value)


_JS_PROTOTYPES: dict = {}


class _JsPrototype:
    """A stand-in for a built-in prototype object, compared by identity only."""

    __slots__ = ("name",)

    def __init__(self, name):
        self.name = name


_JS_OBJECT_PROTOTYPE: _Final = _JsPrototype("Object.prototype")
_JsObj._js_proto = _JS_OBJECT_PROTOTYPE


class _JsFunctionPrototype(_JsPrototype):
    """J105-RF2 (5.5): `Function.prototype`, a callable answering `undefined`."""

    __slots__ = ()

    def __call__(self, *_args):
        return _JS_UNDEFINED


_JS_FUNCTION_PROTOTYPE: _Final = _JsFunctionPrototype("Function.prototype")


def _js_inherited_read(key):
    """J105-RF2 (5.5): an inherited `Object.prototype` name (`_object.py`)."""
    _js_submodule("_object")
    return _js_ob_proto_member(key)

# J103-U1: what `_js_get`'s last branch may answer `undefined` for (measured: every type that reached
# it over the suites and pytest was one of these): a boolean or number, a BigInt, a regex (plain or
# `g`), a Map or Set, a prototype stand-in, or a callable (a function, a bound method, a class).
_JS_SUBSET_LEAVES: _Final = (
    bool, int, float, _JsBigInt, _JsMap, _JsSet, _JsPrototype,
    _JsRegExp, _JsSymbol, _JsWeakMap, _JsWeakSet, _JsWeakRef,
)


def _js_is_subset_leaf(obj) -> bool:
    return isinstance(obj, _JS_SUBSET_LEAVES) or callable(obj)


def _js_python_object(obj, what):
    """J103-U1: the refusal for a hand-written Python object that reached compiled code: the shim
    converts at the crossing (a dict, a list, a declared adapter class or an adapter link)."""
    return TypeError(
        f"crabpot: {what} a {type(obj).__name__} (a Python object that is not a value of the subset)"
        " is outside the subset"
    )


def _js_get_prototype_of(value):
    # J105-PMX: moved (the core limit)
    _js_submodule("_object")
    return _js_ob_get_prototype_of(value)


def _js_own_property_names(value):
    if type(value) is dict:
        return _js_own_keys(value)
    if type(value) is list and not _JS_ARRAY_PROPS:
        return [str(index) for index in range(len(value))]
    if (type(value) is _JsObj or isinstance(value, _JS_OBJECT_CLASS)) and value._js_side is not None:
        # J105-RF1 (3.3): the enumerable own string keys of a side record.
        return _js_ob_keys(value)
    if isinstance(value, dict):
        return _js_own_keys(value)
    if isinstance(value, (_JsProxyBase, _JsPrototype, _JsWeakMap, _JsWeakSet, _JsWeakRef)) or (
        getattr(type(value), "_js_unwrap", None) is not None
    ):
        # J105-RF2 (5.5-5.6, 7.1, 7.3; `_object.py`).
        if "_object" not in _JS_LOADED:
            _js_submodule("_object")
        return _js_ob_own_names(value)
    if isinstance(value, list):
        kind = type(value)
        if kind is list or kind is _JS_HOLEY_CLASS:
            # ADLC B3 (#27): a hole is no own property.
            keys = [str(index) for index in range(len(value)) if not _js_is_hole(value, index)]
            return [*keys, *_js_xp_props(value)] if _JS_ARRAY_PROPS else keys
        if kind is _JS_MATCH_ARRAY_CLASS:
            return _js_match_array_keys(value)
        # J105-CFX (CFR M1): any other list subclass may carry keys of its own.
        raise TypeError(f"crabpot: the keys of {kind.__name__} are outside the subset")
    if isinstance(value, str):
        return [str(index) for index in range(_js_len(value))]
    if isinstance(value, _JS_OBJECT_CLASS):
        if isinstance(value, _JsError):
            # ADLC B3 (#27): an Error's own `message` (and `stack`) is not enumerable, unless
            # a subclass declares a field of that name (a class field defines an enumerable own).
            hidden = {"message", "stack"}
            if isinstance(value, _JsAggregateError):
                # J105-FMX (m1): so is an AggregateError's `errors`.
                hidden.add("errors")
            for cls in type(value).__mro__:
                hidden -= _js_helper("_js_cls_fields")(cls)
            own = _js_class_names(type(value), "_js_own")
            return [key for key in value.__dict__ if (key[:1] != "_" or key in own) and key not in hidden]
        own = _js_class_names(type(value), "_js_own")
        return [key for key in value.__dict__ if key[:1] != "_" or key in own]
    if value is None or value is _JS_UNDEFINED:
        raise _JsTypeError("Cannot convert undefined or null to object")
    # DR-T12F1: a RegExp's own `lastIndex` is not enumerable, so it has no own keys.
    if isinstance(value, (bool, int, float, _JsBigInt, _JsMap, _JsSet, _JsRegExp)):
        return _js_regexp_bare(value, "the keys") if type(value) is _JsRegExp else []
    if isinstance(value, _JsViewBase):
        return value._js_keys()
    if type(value) is _JsBuiltin:
        # J105-FM4: every own property of a builtin function (`name`, `length`, `prototype`, its
        # statics) is non-enumerable.
        return []
    if isinstance(value, type) and _js_b_issubclass(value, _JS_OBJECT_CLASS):
        return _js_helper("_js_cls_keys")(value)
    if _js_is_fn(value):
        # J105-PM (6.7): its expandos
        holder = _JS_FN_PROPS.get(value)
        return [] if holder is None else _js_own_property_names(holder)
    if type(value) is _JsBound or type(value) is _JsMethodValue:
        # J105-G1C row 4
        holder = _JS_FN_PROPS.get(value) if type(value) is _JsBound else None
        return [] if holder is None else _js_own_property_names(holder)
    raise TypeError(f"crabpot: the keys of {type(value).__name__} are outside the subset")


def _js_match_array_keys(value):
    """J105-CFX (CFR B2): a RegExp match array's own enumerable keys, in V8's order: its indices,
    then `index`, `input` and `groups`, then `indices` under the `d` flag. The `indices` array
    itself (its `index` is `undefined` here) has its indices and `groups` only."""
    keys = [str(index) for index in range(len(value))]
    if value.index is _JS_UNDEFINED:
        keys.append("groups")
        return keys
    keys += ("index", "input", "groups")
    if getattr(value, "indices", _JS_UNDEFINED) is not _JS_UNDEFINED:
        keys.append("indices")
    return keys


def _js_object_keys(value):
    """`Object.keys(value)`: own enumerable string keys, array indices ascending first."""
    return _js_own_property_names(value)


def _js_for_in(value):
    # J105-CF1 (C10): the keys `for (k in value)` visits, each a string: the own enumerable string
    # keys in `Object.keys` order (no compiled value has an inherited enumerable key: a class's
    # methods are not enumerable), each visited only if it is still there when its turn comes (V8
    # skips a key deleted before then and visits no key added during the loop). `null` and
    # `undefined` visit nothing, nor does a primitive other than a string, a Map, a Set or a RegExp;
    # a string visits its UTF-16 indices. A function visits nothing, unless it carries keys of its
    # own, and a typed array or anything whose keys the subset does not model is refused at run
    # time.
    if value is None or value is _JS_UNDEFINED:
        return ()
    if isinstance(value, _JsViewBase):
        raise TypeError("crabpot: for-in over a typed array or a DataView is outside the subset")
    if type(value) is _JsObj and value._js_proto is not _JS_OBJECT_PROTOTYPE:
        # J105-PM (5.7)
        return _js_ob_for_in(value)
    if type(value) is not dict and type(value) is not list and (
        _js_b_hasattr(value, "_js_fn_base") or isinstance(value, type) and _js_b_issubclass(value, _JS_OBJECT_CLASS)
    ):
        _js_submodule("_class")
        return _js_cls_for_in(value)
    if (_js_is_fn(value) or type(value) is _JsBound) and value in _JS_FN_PROPS:
        return _js_for_in(_JS_FN_PROPS.get(value))
    if callable(value) and not isinstance(value, _JS_OBJECT_CLASS):
        if any(key[:1] != "_" for key in getattr(value, "__dict__", {})):
            raise TypeError("crabpot: for-in over a function or class with keys of its own is outside the subset")
        return ()
    keys = _js_own_property_names(value)
    if not keys or isinstance(value, str):
        return keys
    return _js_for_in_walk(value, keys)


def _js_for_in_walk(value, keys):
    """`_js_for_in`'s walk: each key of `keys` (taken before the loop) that `value` still has."""
    if type(value) is _JsObj and value._js_side is not None:
        # J105-RF1: a key of the side record is still there while the record holds it.
        props = value._js_side.props
        for key in keys:
            if key in value or key in props:
                yield key
    elif isinstance(value, dict):
        lookup = {key if type(key) is str else _js_str(key): key for key in value}
        for key in keys:
            if lookup.get(key, key) in value:
                yield key
    elif isinstance(value, list):
        holey = type(value) is _JS_HOLEY_CLASS
        for key in keys:
            if not key[:1].isdigit():
                # J105-CFX (CFR B2): a match array's `index`, `input`, `groups` or `indices`
                # (no array key can be deleted in the subset).
                yield key
                continue
            index = int(key)
            if index < len(value) and not (holey and _js_is_hole(value, index)):
                yield key
    elif isinstance(value, _JsProxyBase):
        # J105-RF2: a proxy's keys, as [[OwnPropertyKeys]] and [[GetOwnProperty]] gave them.
        yield from keys
    else:
        own = value.__dict__
        side = value._js_side if isinstance(value, _JS_OBJECT_CLASS) else None
        for key in keys:
            if key in own or (side is not None and key in side.props):
                yield key


def _js_object_entries(value):
    """`Object.entries(value)`: `[key, value]` pairs in `Object.keys` order."""
    if type(value) is dict and set(_js_b_map(type, value)) <= _JS_STR_ONLY:
        # J90-P: no key made of digits only, so none is an array index and `_js_own_keys`'
        # order is the dict's own: its items, each as a `[key, value]` list.
        if not any(_js_b_map(str.isdigit, value)):
            return list(_js_b_map(list, value.items()))
        # J90-2: a plain object's own string keys read straight from the dict (each is there:
        # `_js_get` would answer the same value), in `_js_own_keys`' order.
        keys = _js_own_keys(value)
        return list(_js_b_map(list, _js_b_zip(keys, _js_b_map(value.__getitem__, keys), strict=False)))
    if isinstance(value, _JsProxyBase):
        # J105-RF2 (7.1): each key's [[GetOwnProperty]] and [[Get]] in turn.
        return [[key, item] for key, item in value._px_enumerable_entries() if type(key) is str]
    return [[key, _js_get(value, key)] for key in _js_own_property_names(value)]


def _js_object_values(value):
    """ADLC B3 (#27): `Object.values(value)`: the own enumerable string-keyed values, in
    `Object.keys` order (array indices ascending first); `null` / `undefined` raise Node's
    TypeError, a primitive other than a string has none."""
    if type(value) is dict and set(_js_b_map(type, value)) <= _JS_STR_ONLY and not any(_js_b_map(str.isdigit, value)):
        # J90-P: no key is an array index, so the dict's own order is `Object.keys`' order.
        return list(value.values())
    if isinstance(value, _JsProxyBase):
        return [item for key, item in value._px_enumerable_entries() if type(key) is str]
    return [_js_get(value, key) for key in _js_own_property_names(value)]


def _js_destructure_guard(value, text, key):
    """ADLC B3 (#27), R2.12: `const { key, ...rest } = value` on `null` / `undefined`: V8's
    TypeError, worded with the source text (`text`, None when the subset does not model how V8
    prints it, which raises) and the first property `key` (None when there is none)."""
    if value is None or value is _JS_UNDEFINED:
        if text is None:
            raise TypeError(
                "crabpot: destructuring a null or undefined value of this expression is outside the subset"
            )
        what = _js_str(value)
        if key is None:
            raise _JsTypeError(f"Cannot destructure '{text}' as it is {what}.")
        raise _JsTypeError(f"Cannot destructure property '{key}' of '{text}' as it is {what}.")


    # Any other kind: the walk that follows refuses it, as `_js_destructure` does.


def _js_destructure_param_guard(value, key):
    """ADLC B3 (#27), R2.13: a parameter `{ key, ... }` given `null` / `undefined`: V8's TypeError,
    worded with the value (`undefined`, `object null`) and the first property `key` (None: none)."""
    if value is None or value is _JS_UNDEFINED:
        what = "undefined" if value is _JS_UNDEFINED else "object null"
        was = _js_str(value)
        if key is None:
            raise _JsTypeError(f"Cannot destructure '{what}' as it is {was}.")
        raise _JsTypeError(f"Cannot destructure property '{key}' of '{what}' as it is {was}.")


def _js_destructure_param(value, count, after_object, rest=False):
    """ADLC B3 (#27), R2.13: the first `count` items a parameter `[a, b]` reads: `_js_destructure`
    for what iterates (an array, a string, a Map, a Set); V8's wording for a primitive or a plain
    object; a run-time refusal for any other value and for `null` / `undefined` after an object
    pattern parameter, where V8 words it as a property read."""
    if isinstance(value, (list, str, _JsMap, _JsSet, _JS_ITER_TYPES)) or (
        type(value) is _JsObj and value._js_side is not None
    ):
        if rest:
            return _js_destructure_rest(value, count)
        return _js_destructure(value, count)
    tail = " is not iterable (cannot read property Symbol(Symbol.iterator))"
    if value is None or value is _JS_UNDEFINED:
        if not after_object:
            raise _JsTypeError(("undefined" if value is _JS_UNDEFINED else "object null") + tail)
    elif isinstance(value, bool):
        raise _JsTypeError(f"boolean {_js_str(value)}{tail}")
    elif isinstance(value, (int, float)):
        raise _JsTypeError(f"number {_js_str(value)}{tail}")
    elif isinstance(value, dict):
        raise _JsTypeError("object" + tail)
    raise TypeError("crabpot: destructuring this array parameter value is outside the subset")


_JS_GENERATOR_TYPE: type = _js_types.GeneratorType
# and mypyc's
_JS_GENERATOR_TYPES: _Final = (_JS_GENERATOR_TYPE, _js_importlib.import_module("collections.abc").Generator)


_JS_ITER_INDEX_REFUSAL: _Final = "crabpot: [i] of an iterator is outside the subset"


class _JsLiveIter:
    """ADLC B3 (#27), X6F1: what `m.keys()`, `.values()` and `.entries()` of a Map or Set answer: the
    live walk, iterated once by a loop, a spread or `Array.from`. The compiler may type the call a
    list, so `.length` and `[i]` reach `len()` and `[]` here: they raise the subset's refusal, as
    every other use of an iterator object does (JS answers `undefined` for both)."""

    __slots__ = ("_walk",)

    def __init__(self, walk):
        self._walk = walk

    def __iter__(self):
        return self

    def __next__(self):
        return _js_b_next(self._walk)

    def __len__(self):
        raise TypeError("crabpot: .length of an iterator is outside the subset")

    def __getitem__(self, index):
        raise TypeError(_JS_ITER_INDEX_REFUSAL)

    def _js_next(self, *_ignored):
        """DR-TX1F1: `it.next()`, an iterator result `{value, done}`."""
        try:
            return {"value": _js_b_next(self._walk), "done": False}
        except _js_b_StopIteration:
            return {"value": _JS_UNDEFINED, "done": True}


@_mypyc_attr(native_class=False)
class _JsViewBase:
    """J105-VR3: the base of the binary-data values of the `_binary` submodule (an ArrayBuffer, a
    typed array, a DataView) and of its `crypto` object. The core holds no binary code: its helpers
    ask the value (`_js_read`, `_js_write`, `_js_text`, `_js_keys`, `_js_json_text`, `_js_method`
    and the methods below), and the submodule's classes answer (docs/compiler/architecture.md,
    "`_binary`"). A method a value lacks is refused here."""

    __slots__ = ()
    # J105-NG2: a URLSearchParams (`_url`) says so; the core's `_js_m_has`, `_js_m_sort` and the other
    # collection helpers hand it its own method, and every other view keeps its refusal.
    _js_params = False

    def _js_slice(self, start, end):
        raise _js_outside("slice", self)

    def _js_subarray(self, start, end):
        raise _js_outside("subarray", self)

    def _js_set_from(self, source, offset):
        raise _js_outside("set", self)

    def _js_fill(self, value, start, end):
        raise _js_outside("fill", self)

    def _js_to_string(self, radix, rest):
        # J105-BY1: `x.toString(...)`: a typed array's is Array's join; a Buffer's takes an encoding.
        return self._js_text()

    def _js_equals(self, other):
        raise _js_outside("equals", self)

    def _js_bytes(self):
        # J105-BY1: the bytes of a Uint8Array or a Buffer (`buf.equals(other)`); None for any other value.
        return None

    @classmethod
    def _js_static_read(cls, key):
        # J105-BYX (BYR B2): `C.key` with `C` a `_binary` class read as a value (`const B = Buffer`):
        # the class answers the statics it models; any other key stops here, never `undefined`.
        raise TypeError(
            f"crabpot: reading {_js_str(key)!r} of {getattr(cls, '_js_kind', cls.__name__)} is outside the subset"
        )

    def __iter__(self):
        raise TypeError(f"crabpot: iterating a {self._js_kind} is outside the subset")  # type: ignore[attr-defined]


def _js_bigint_proto_value_of(*_args, _js_this=_JS_UNDEFINED):
    """J105-BI1: `BigInt.prototype.valueOf` as a value: its `this` if that is a BigInt, else V8's
    TypeError. (`this` reaches it as the keyword `_js_this`, the function model's.)"""
    if isinstance(_js_this, _JsBigInt):
        return _js_this
    raise _JsTypeError("BigInt.prototype.valueOf requires that 'this' be a BigInt")


def _js_bigint_proto_to_string(radix=_JS_UNDEFINED, *_args, _js_this=_JS_UNDEFINED):
    """J105-BI1: `BigInt.prototype.toString` as a value: its BigInt `this` in `radix`, else V8's
    TypeError."""
    if isinstance(_js_this, _JsBigInt):
        return _js_m_toString(_js_this, radix)
    raise _JsTypeError("BigInt.prototype.toString requires that 'this' be a BigInt")


@_mypyc_attr(native_class=False)
class _JsBigIntPrototype(_JsViewBase):
    """J105-BI1: `BigInt.prototype` (one object): its `valueOf`, `toString` and `constructor` read as
    values; a call of one of its methods on itself is V8's TypeError (it is no BigInt). Anything
    else is outside the subset."""

    __slots__ = ()
    _js_kind = "BigInt.prototype"

    def _js_read(self, key):
        if key == "valueOf":
            return _js_bigint_proto_value_of
        if key == "toString":
            return _js_bigint_proto_to_string
        if key == "toLocaleString":
            return _js_bigint_proto_to_locale_string
        if key == "constructor":
            return _JS_BIGINT_FN
        raise TypeError(f"crabpot: reading {_js_str(key)!r} of BigInt.prototype is outside the subset")

    def _js_write(self, key, value):
        raise TypeError(f"crabpot: assigning {_js_str(key)!r} of BigInt.prototype is outside the subset")

    def _js_method(self, key):
        method = self._js_read(key)
        if method is _JS_BIGINT_FN:
            return method
        return lambda *args: method(*args, _js_this=self)

    def _js_text(self):
        raise _JsTypeError("BigInt.prototype.toString requires that 'this' be a BigInt")

    def _js_keys(self):
        return []

    def _js_json_text(self):
        return "{}"


@_mypyc_attr(native_class=False)
class _JsBigIntFunction(_JsViewBase):
    """J105-BI1: the `BigInt` global read as a value (one object): `typeof` 'function', a call is
    `BigInt(x)`, its `name` and `length`, `prototype`, and `asIntN` / `asUintN` as values or called.
    Any other property is outside the subset."""

    __slots__ = ()
    _js_kind = "BigInt"

    def __call__(self, value=_JS_UNDEFINED, *_rest):
        return _js_bigint(value)

    def _js_read(self, key):
        if key == "prototype":
            return _JS_BIGINT_PROTOTYPE
        if key == "name":
            return "BigInt"
        if key == "length":
            return 1
        if key == "asIntN":
            return _js_bigint_as_int_n
        if key == "asUintN":
            return _js_bigint_as_uint_n
        raise TypeError(f"crabpot: reading {_js_str(key)!r} of BigInt is outside the subset")

    def _js_write(self, key, value):
        raise TypeError(f"crabpot: assigning {_js_str(key)!r} of BigInt is outside the subset")

    def _js_method(self, key):
        method = self._js_read(key)
        if not callable(method):
            raise _JsTypeError(f"BigInt.{_js_str(key)} is not a function")
        return method

    def _js_text(self):
        return "function BigInt() { [native code] }"

    def _js_keys(self):
        return []

    def _js_json_text(self):
        return None


def _js_bigint_proto_to_locale_string(*args, _js_this=_JS_UNDEFINED):
    """J105-BI1: `BigInt.prototype.toLocaleString` with no locale, `undefined` or `'en-US'`: the
    en-US grouping of the decimal digits by threes, as the Date rows read Node's default locale
    (`1,234,567`, `-1,000`). Another locale or an options argument is ICU's (outside the
    subset)."""
    if not isinstance(_js_this, _JsBigInt):
        raise _JsTypeError("BigInt.prototype.toLocaleString requires that 'this' be a BigInt")
    locale = args[0] if args else _JS_UNDEFINED
    if locale not in (_JS_UNDEFINED, "en-US") or any(arg is not _JS_UNDEFINED for arg in args[1:]):
        raise TypeError(
            "crabpot: BigInt.prototype.toLocaleString with a locale or options (ICU formatting)"
            " is outside the subset"
        )
    text = _js_int_to_radix(abs(_js_this.value), 10)
    head = len(text) % 3 or 3
    groups = [text[:head]] + [text[i : i + 3] for i in range(head, len(text), 3)]
    return ("-" if _js_this.value < 0 else "") + ",".join(groups)


def _js_bigint_method(receiver, key):
    """J105-BI1: the BigInt method `key` with `receiver` as its `this`, for `_js_call_member`."""
    method = _JS_BIGINT_METHODS[key]
    return lambda *args: method(*args, _js_this=receiver)


# J105-BI1: a BigInt's methods by name (`_js_call_member`), each taking its receiver as `_js_this`.
_JS_BIGINT_METHODS: _Final = {
    "toString": _js_bigint_proto_to_string,
    "valueOf": _js_bigint_proto_value_of,
    "toLocaleString": _js_bigint_proto_to_locale_string,
}

_JS_BIGINT_PROTOTYPE: _Final = _JsBigIntPrototype()
_JS_BIGINT_FN: _Final = _JsBigIntFunction()


@_mypyc_attr(native_class=False)
class _JsTypedBase(_JsViewBase):
    """J105-VR3: a typed array of `_binary`: it iterates as `for ... of` does (its `__iter__`), so
    it is one of `_JS_ITER_TYPES`. `len()` and `[i]` are list paths the subset never takes for it;
    if one is reached, it stops loudly, as an iterator object does."""

    __slots__ = ()

    def __len__(self):
        raise TypeError("crabpot: len() of a typed array is outside the subset")

    def __getitem__(self, index):
        raise TypeError("crabpot: [i] of a typed array outside _js_get is outside the subset")


@_mypyc_attr(native_class=False)
class _JsTimeBase(_JsViewBase):
    """J105-DT1: the base of `_date`'s Date value. Every core helper that asks a `_JsViewBase` asks a Date too
    (`_js_method`, `_js_text`, `_js_json_text`, `_js_keys`, `_js_read`); `_js_time` is its time value, which
    ToPrimitive with the number hint answers (docs/compiler/architecture.md, "`_date`")."""

    __slots__ = ()

    def _js_time(self):
        raise TypeError("crabpot: a Date without a time value is outside the subset")


class _JsIterable:
    """J105-SY1 (row 5): the mixin of a compiled class with `*[Symbol.iterator]()` (its
    `__iter__`): for-of, spread, `Array.from` and destructuring of an instance iterate what a
    fresh call of it yields, as JS calls `[Symbol.iterator]()` each time."""

    __slots__ = ()


_JS_ITER_TYPES: _Final = (_JS_GENERATOR_TYPE, _JsLiveIter, _JsTypedBase, _JsIterable, _JS_GENERATOR_TYPES)


# J105-NG1 (C12c): the base of the Node host objects (the console's calls are `_console.py`'s, J105-RTS). The host objects themselves
# (`process`, `process.env`, `navigator`, `console` as a value), Node's `getColorDepth`, `escape` / `unescape` and
# `crypto.randomUUID` are the lazy submodule `_node.py`'s, and `util.inspect` is `_inspect.py`'s, so a program that
# reads none of them imports neither.


@_mypyc_attr(native_class=False)
class _JsHostObject(_JsViewBase):
    """J105-NG1: the base of the Node host objects. Reading a property the subset does not model, writing one, its
    keys, JSON and `in` are loud refusals unless the object answers them."""

    __slots__ = ()
    _js_kind = "host object"
    _js_tag = "Object"

    def _js_outside(self, what):
        return TypeError(f"crabpot: {what} of {self._js_kind} is outside the subset")

    def _js_read(self, key):
        raise self._js_outside(f"reading {_js_str(key)!r}")

    def _js_write(self, key, value):
        raise self._js_outside(f"assigning {_js_str(key)!r}")

    def _js_method(self, key):
        value = self._js_read(key)
        if callable(value):
            return value
        raise self._js_outside(f"calling {_js_str(key)!r}")

    def _js_text(self):
        return f"[object {self._js_tag}]"

    def _js_keys(self):
        raise self._js_outside("the keys")

    def _js_json_text(self):
        raise self._js_outside("JSON.stringify")

    def _js_has(self, key):
        # J105-NGX (NGR rule): every Node host object is an ordinary object whose chain reaches Object.prototype.
        if key in _JS_OBJECT_PROTO_NAMES:
            return True
        raise self._js_outside(f"{key!r} in")

    def _js_remove(self, key):
        raise self._js_outside(f"delete {key!r}")

    def _js_has_own(self, key):
        raise self._js_outside(f"Object.hasOwn {key!r}")


# J105-CFX2: the exact types a declaration-head for-of iterates as they are, tested inline before
# `_js_for_of` (`for x in (xs if type(xs) in _JS_FOR_OF_TYPES else _js_for_of(xs, "xs", False)):`).
_JS_FOR_OF_TYPES: _Final = (list, str, _JsMap, _JsSet, _JS_GENERATOR_TYPE, _JsLiveIter)
# ADLC B3 (#27), R2.14: V8 refuses a call with more spread arguments than its stack holds (a
# RangeError past about 124000 at the default stack size, fewer with a deep stack); past this many
# the answer depends on the stack, so a run-time refusal.
_JS_SPREAD_ARGS_MAX: _Final = 100000


def _js_spread_args(value, text, last):
    """ADLC B3 (#27), R2.14: the arguments `f(...value)` passes, through the iterator: an array's
    elements (a hole as `undefined`), a string's code points, a Map's `[key, value]` entries, a Set's
    items, a generator's yields. Anything else is V8's TypeError, worded with the source text `text`
    of the spread when it is the `last` argument (None when the subset does not model how V8
    prints it: a run-time refusal), and by the value's kind otherwise."""
    if type(value) is _JsObj and value._js_side is not None and _JS_SYM_ITERATOR in value._js_side.props:
        # J105-RF1 (4.3): an own @@iterator method drives the iteration.
        stepped = _js_ob_iterate(value)
        if stepped is not None:
            value = list(stepped)
    elif isinstance(value, _JsProxyBase):
        # J105-RFX (RFR B3): Node's trap sequence.
        value = list(_js_px_iterate(value))
    if isinstance(value, (list, str, _JsMap, _JsSet, _JS_ITER_TYPES)):
        items = list(value)
        if len(items) > _JS_SPREAD_ARGS_MAX:
            raise TypeError("crabpot: spreading this many arguments is outside the subset")
        return items
    nullish = value is None or value is _JS_UNDEFINED
    if last:
        if nullish:
            if text is None:
                raise TypeError(
                    "crabpot: spreading a null or undefined value of this expression is outside the subset"
                )
            raise _JsTypeError(f"{text} is not iterable (cannot read property {_js_str(value)})")
        if isinstance(value, (bool, int, float, _JsBigInt, dict)) or callable(value):
            raise _JsTypeError(
                "Spread syntax requires ...iterable[Symbol.iterator] to be a function"
            )
        raise TypeError("crabpot: spreading this value is outside the subset")
    if text is not None and text.endswith("(...)"):
        # V8 words a call operand by its callee, whatever the value is.
        callee = text[:-5]
        if "(...)" in callee:
            raise TypeError("crabpot: spreading a value of this call is outside the subset")
        raise _JsTypeError(callee + _JS_NOT_ITERABLE)
    _js_not_iterable(value)
    raise TypeError("crabpot: spreading this value is outside the subset")


_JS_NOT_ITERABLE: _Final = " is not iterable (cannot read property Symbol(Symbol.iterator))"


def _js_rf_iterable(value):
    """J105-RFX: a side record or a proxy, which `_js_iterable` steps as Node does."""
    return isinstance(value, _JsProxyBase) or (type(value) is _JsObj and value._js_side is not None)


def _js_not_iterable(value):
    """ADLC B3 (#27), X3: V8's TypeError for a value that does not iterate, worded by its kind
    (`undefined`, `object null`, `boolean true`, `number 5`, `bigint`, `object`, `function`); a
    value of any other kind returns, for the caller to refuse."""
    tail = _JS_NOT_ITERABLE
    if value is None or value is _JS_UNDEFINED:
        raise _JsTypeError(("undefined" if value is _JS_UNDEFINED else "object null") + tail)
    if isinstance(value, bool):
        raise _JsTypeError(f"boolean {_js_str(value)}{tail}")
    if isinstance(value, (int, float)):
        raise _JsTypeError(f"number {_js_str(value)}{tail}")
    if isinstance(value, _JsBigInt):
        raise _JsTypeError("bigint" + tail)
    if isinstance(value, dict):
        raise _JsTypeError("object" + tail)
    if callable(value):
        raise _JsTypeError("function" + tail)


def _js_iterable(value):
    """ADLC B3 (#27), X3: `value` to iterate the JS way (`new Set(value)`, `new Map(value)`,
    `Object.fromEntries(value)`, `Promise.all(value)`): an array, a string, a Map, a Set, a
    generator or any other Python iterable is its own iteration; a plain object (its keys are not
    items), a number, a boolean, a BigInt, a function, `null` and `undefined` are V8's TypeError."""
    if isinstance(value, (list, str, _JsMap, _JsSet, _JS_ITER_TYPES)):
        return value
    if type(value) is _JsObj and value._js_side is not None:
        # J105-RFX (RFR B1): an own @@iterator.
        return _js_ob_iterable(value)
    if isinstance(value, _JsProxyBase):
        # J105-RFX (RFR B3): Node's trap sequence.
        return _js_px_iterate(value)
    _js_not_iterable(value)
    if _js_b_hasattr(value, "__iter__"):
        return value
    raise TypeError("crabpot: iterating this value is outside the subset")


def _js_map_entry(entry):
    """ADLC B3 (#27), X3: a `new Map(...)` / `Object.fromEntries(...)` entry must be an object
    (V8: "Iterator value x is not an entry object"); returned as it is."""
    if (
        isinstance(entry, (str, bool, int, float, _JsBigInt))
        or entry is None
        or entry is _JS_UNDEFINED
    ):
        raise _JsTypeError(f"Iterator value {_js_str(entry)} is not an entry object")
    return entry


def _js_spread_list(value, text, call):
    """ADLC B3 (#27): the items `[...value]` holds: as `_js_spread_args` iterates, with no limit on
    their number. What does not iterate is V8's TypeError, `<text> is not iterable` (for a `call`
    operand, `<callee> is not a function or its return value is not iterable`); `text` None (an
    operand V8 prints in a form the subset does not model) is a run-time refusal."""
    if isinstance(value, (list, str, _JsMap, _JsSet, _JS_ITER_TYPES)):
        return list(value)
    return list(_js_for_of(value, text, call, "spreading"))


def _js_for_of(value, text, call, what="for-of over"):
    """J105-CF1 (C10): what `for (x of value)` iterates: `value` itself when it iterates (an array,
    a string, a Map, a Set, an iterator), so the loop walks it live as JS does. What does not
    iterate is V8's TypeError, worded as `_js_spread_list` words it; `text` None (an operand V8
    prints in a form the subset does not model) and any value the subset does not model are a
    run-time refusal."""
    if isinstance(value, (list, str, _JsMap, _JsSet, _JS_ITER_TYPES)):
        return value
    if type(value) is _JsObj and value._js_side is not None and _JS_SYM_ITERATOR in value._js_side.props:
        # J105-RF1 (4.3): an own @@iterator method drives the loop, step by step.
        items = _js_ob_iterate(value)
        if items is not None:
            return items
    if isinstance(value, _JsProxyBase):
        # J105-RFX (RFR B3): Node's trap sequence.
        return _js_px_iterate(value)
    if text is None or (
        not isinstance(value, (bool, int, float, _JsBigInt, dict))
        and value is not None
        and value is not _JS_UNDEFINED
        and not callable(value)
    ):
        raise TypeError(f"crabpot: {what} this value is outside the subset")
    if call:
        raise _JsTypeError(f"{text} is not a function or its return value is not iterable")
    raise _JsTypeError(f"{text} is not iterable")


def _js_object_rest(value, taken):
    # ADLC B3 (#27), R2.12: the `...rest` of an object pattern: a new plain object holding the own
    # enumerable properties of `value` whose keys the pattern did not name (`taken`), in `Object.keys`
    # order.
    if type(value) is not dict and (
        ((type(value) is _JsObj or isinstance(value, _JS_OBJECT_CLASS)) and value._js_side is not None)
        or isinstance(value, (_JsProxyBase, _JsBound))
        or _js_is_fn(value)
    ):
        return _js_ob_spread(value, taken)
    return {key: _js_get(value, key) for key in _js_own_property_names(value) if key not in taken}


def _js_map_entries(value):
    """J90-P: `new Map(Object.entries(value))`. A plain object with string keys only is read
    straight into the Map's entries, in `_js_own_keys`' order (each key its own `_js_key`); any
    other value through `Object.entries` and the Map constructor, as written."""
    if type(value) is dict and set(_js_b_map(type, value)) <= _JS_STR_ONLY:
        # The dict's entries are the Map's; a key made of digits only may be an array index,
        # which JS orders first: then the order is settled when the Map is first walked.
        out = _JsMap()
        out._entries = value.copy()
        if any(_js_b_map(str.isdigit, value)):
            out._keys = _JS_REORDER
        return out
    return _JsMap(_js_object_entries(value))


def _js_is_primitive_key(key) -> bool:
    """A property key ToPropertyKey spells as `String(key)`: a primitive, never an object."""
    return isinstance(key, (bool, int, float, _JsBigInt)) or key is None or key is _JS_UNDEFINED


def _js_property_key(key):
    """ADLC B3 (#27): ToPropertyKey of a computed key: a string as it is; a number, boolean, null,
    undefined or BigInt as `String(key)` (so `-0` is "0" and 1.5 is "1.5"); an object or array,
    whose key is its `toString()`, is outside the subset."""
    if type(key) is str:
        return key
    if _js_is_primitive_key(key):
        return _js_str(key)
    raise TypeError("crabpot: a computed property key that is not a primitive is outside the subset")


def _js_object_has_own(obj, key):
    """`Object.hasOwn(obj, key)`: an OWN property only, never what `Object.prototype` gives; so a
    plain object answers for its own keys, `__proto__` included, an array or a string for an index
    in range and `length`, and a number, boolean or BigInt has none (J87-3F)."""
    if type(obj) is dict and type(key) is str:
        # J105-RFX (RFR M1): a plain object and a string key first.
        return key in obj
    if obj is None or obj is _JS_UNDEFINED:
        raise _JsTypeError("Cannot convert undefined or null to object")
    if (type(obj) is _JsObj or isinstance(obj, _JS_OBJECT_CLASS)) and obj._js_side is not None:
        # J105-RF1: an own property of a side record (non-enumerable and symbol keys too).
        return _js_ob_has_own(obj, key if type(key) is _JsSymbol else _js_ob_key(key))
    if isinstance(obj, _JsProxyBase):
        # J105-RF2 (7.1): HasOwnProperty is the proxy's [[GetOwnProperty]].
        return obj._px_own(key) is not None
    if type(key) is _JsSymbol:
        # J105-RF1: no other value but a function (J105-EV3) has an own symbol-keyed property.
        return callable(obj) and key in _js_helper("_js_member_symbol_own")(obj)
    if not isinstance(key, str):
        if not _js_is_primitive_key(key):
            raise TypeError("crabpot: Object.hasOwn of a non-primitive key is outside the subset")
        key = _js_str(key)
    if isinstance(obj, dict):
        return key in obj
    if isinstance(obj, (list, str)) and not isinstance(obj, _JS_MATCH_ARRAY_CLASS):
        # A match array also owns `index` and `input`; it is refused below rather than modelled.
        if key == "length":
            return True
        index = _js_index_key(key)
        if index is None:
            return bool(_JS_ARRAY_PROPS) and key in _js_xp_props(obj)
        return index < _js_len(obj) and not _js_is_hole(obj, index)
    if isinstance(obj, (bool, int, float, _JsBigInt)):
        return False
    if isinstance(obj, _JsHostObject):
        # J105-NGX (NGR m3): a Node host object answers its own keys (process.env: the environment's names).
        return obj._js_has_own(key)
    if isinstance(obj, _JS_OBJECT_CLASS):
        if isinstance(obj, _JS_ERROR_CLASS):
            # J105-TF1X (M3): V8 gives every Error an own `stack`; `message` is own once passed
            # (or assigned); neither is enumerable (nor a `cause` option's: `_js_cls_error_cause`).
            if key == "stack":
                return True
            if key == "message":
                return "message" in obj.__dict__
            if key == "errors" and isinstance(obj, _JsAggregateError):
                return True
        # J105-TF1: a compiled class instance owns its fields (what `Object.keys` lists: every own
        # property of one is enumerable); its methods and accessors are its prototype's.
        return key in _js_own_property_names(obj)
    if isinstance(obj, _JsRegExp):
        # J105-TF1X (M3): a RegExp's only own property is `lastIndex` (`source`, `flags`, ... are
        # its prototype's accessors); an expando (J105-PMX) stops loudly.
        return key == "lastIndex" or _js_regexp_bare(obj, "the own keys")
    if isinstance(obj, (_JsMap, _JsSet, _JsTimeBase)):
        # J105-TF1X (M3): a Map, Set or Date has no own property (`size` and the methods are its
        # prototype's), and the subset writes none on one.
        return False
    if obj is _JS_OBJECT_PROTOTYPE:
        # J105-FMX (gate: qs `has.call(Object.prototype, key)`): its own members.
        return key in _JS_OBJECT_PROTO_NAMES
    # A function's own `name` / `length` / `prototype` need the function model (job RF).
    raise TypeError(f"crabpot: Object.hasOwn on {type(obj).__name__} is outside the subset")


def _js_has_own(obj, key):
    """J105-TF1: `Object.prototype.hasOwnProperty.call(obj, key)` for a key not proven a string or
    a number. The key is converted first (ToPropertyKey: an object through ToPrimitive with the
    string hint, so its `toString` runs before a nullish receiver throws), then the receiver
    (ToObject: `null` / `undefined` is Node's TypeError), then the own-property test."""
    if type(key) is not str:
        if type(key) is not _JsSymbol and not _js_is_primitive(key):
            key = _js_to_primitive(key, "string")
        if type(key) is not _JsSymbol:
            key = _js_str(key)
    return _js_object_has_own(obj, key)


def _js_own_get(obj, key):
    """`Object.hasOwn(obj, key) ? obj[key] : undefined` (J94-5P, G6-12): the own property's value,
    else `undefined`. A plain object read by a `str` key is `dict.get` (the key is either its own,
    and `obj[key]` is that value, or not, and the answer is `undefined` without reading
    `Object.prototype`); anything else is the test and the read as the general lowering writes
    them, refusals and errors included."""
    if type(obj) is dict and type(key) is str:
        return obj.get(key, _JS_UNDEFINED)
    return _js_get(obj, key) if _js_object_has_own(obj, key) else _JS_UNDEFINED


def _js_object_from_entries(entries):
    """`Object.fromEntries(entries)` over an array of `[key, value]` arrays: each key an OWN data
    property (CreateDataProperty, so `__proto__` is a key, not the prototype), a repeated key
    keeping its first position and its last value, a missing value `undefined` (J87-3F). Any
    other iterable or entry, whose JS answer the subset does not model, raises."""
    if entries is None or entries is _JS_UNDEFINED:
        raise _JsTypeError("undefined is not iterable")
    out = {}
    for entry in _js_iterable(entries):
        _js_map_entry(entry)
        if not isinstance(entry, list):
            raise TypeError("crabpot: an Object.fromEntries entry not an array is outside the subset")
        key = _js_get(entry, 0)
        if not isinstance(key, str):
            if not _js_is_primitive_key(key):
                raise TypeError("crabpot: Object.fromEntries of an object key is outside the subset")
            key = _js_str(key)
        out[key] = _js_get(entry, 1)
    return out


def _js_spread(value):
    # `{...value}`: the own enumerable properties; `null`, `undefined` and primitives give none.
    if value is None or value is _JS_UNDEFINED or isinstance(value, (bool, int, float, _JsBigInt)):
        return {}
    if type(value) is not dict and (
        ((type(value) is _JsObj or isinstance(value, _JS_OBJECT_CLASS)) and value._js_side is not None)
        or isinstance(value, (_JsProxyBase, _JsBound))
        or _js_is_fn(value)
    ):
        # J105-RF1 / RF2 (3.3, 7.1): a side record's or a proxy's copy (`_object.py`).
        return _js_ob_spread(value)
    return {key: _js_get(value, key) for key in _js_own_property_names(value)}


def _js_in(key, obj):
    # `key in obj`: own keys, and on a plain object or instance also what `Object.prototype`
    # gives.
    if type(key) is _JsSymbol:
        return _js_in_symbol(key, obj)
    if not isinstance(key, str):
        if type(key) is not int and not _js_is_primitive(key):
            if _js_is_primitive(obj):
                raise TypeError("crabpot: an object as a key in a primitive is outside the subset")
            return _js_in(_js_helper("_js_ob_key")(key), obj)
        key = _js_str(key)
    if type(obj) is dict:
        return key in obj or key in _JS_OBJECT_PROTO_NAMES
    if isinstance(obj, dict):
        if type(obj) is _JsObj:
            if obj._js_side is not None or obj._js_proto is not _JS_OBJECT_PROTOTYPE and obj._js_proto is not None:
                return _js_ob_in(key, obj)
            if obj._js_proto is None:
                return key in obj
        elif isinstance(obj, _JsNullProto):
            # J105-RF2 (5.4, o76): no prototype, so no inherited name is `in` it.
            return key in obj
        return key in obj or key in _JS_OBJECT_PROTO_NAMES
    if isinstance(obj, _JS_OBJECT_CLASS):
        if obj._js_side is not None and key in obj._js_side.props:
            return True
        # J105-CM1 (C05): a member the class lists that is an instance attribute (a field, a
        # member of the attribute bag) is in only once assigned; a method or getter always is.
        # J105-CMX (B2): the class's own dicts, not attribute lookup, which also finds what the
        # metaclass gives (`type.mro`).
        own = _js_class_names(type(obj), "_js_own")
        if key in obj.__dict__:
            return key[:1] != "_" or key in own
        if key == "stack" and isinstance(obj, _JS_ERROR_CLASS):
            # J105-CMX (M1): V8 gives every Error an own `stack` from construction on.
            return True
        return (
            key in own and any(key in klass.__dict__ for klass in type(obj).__mro__)
        ) or key in _JS_OBJECT_PROTO_NAMES
    if isinstance(obj, list):
        index = _js_index_key(key)
        if index is not None:
            return 0 <= index < len(obj) and not _js_is_hole(obj, index)
        _js_submodule("_rare")
        return _js_xp_in(key, obj)
    if isinstance(obj, _JsProxyBase):
        # J105-RF2 (7.1): a proxy's [[HasProperty]].
        return obj._px_has(key)
    if obj is _JS_OBJECT_PROTOTYPE:
        return key in _JS_OBJECT_PROTO_NAMES
    has = getattr(type(obj), "_js_has", None)
    if has is not None:
        # J105-RF2 (5.6): `key in Object(primitive)` (lodash's `baseHasIn`).
        return has(obj, key)
    if type(obj) is _JsBuiltin:
        # J105-FM4: a builtin value has its face and the statics its value rows name; any other
        # key (inherited from Function.prototype or another own static) is not modelled.
        if key in ("name", "length", "prototype") or (obj._js_statics and key in obj._js_statics):
            return True
        raise TypeError(f"crabpot: {key!r} in the builtin {obj._js_label} is outside the subset")
    if isinstance(obj, type) and _js_b_issubclass(obj, _JS_OBJECT_CLASS):
        return _js_class_in(obj, key)
    if _js_is_fn(obj) or type(obj) is _JsBound:
        # J105-PM (6.7); J105-G1C row 4: a bound function too
        _js_submodule("_object")
        return _js_ob_fn_in(key, obj)
    if isinstance(obj, (_JsMap, _JsSet)):
        # J89-2: a Map or Set has no own string keys; `in` sees what its prototype chain holds.
        names = _JS_MAP_PROTO_NAMES if isinstance(obj, _JsMap) else _JS_SET_PROTO_NAMES
        return key in names or key in _JS_OBJECT_PROTO_NAMES
    if isinstance(obj, _JsHostObject):
        # J105-NG1: `name in process.env` (a host object answers what it models).
        return obj._js_has(key)
    if isinstance(obj, _JsRegExp):
        return _js_get(obj, key) is not _JS_UNDEFINED
    if not _js_is_primitive(obj) and type(obj) is not _JsSymbol:
        # J103-U1: JS answers `in` over any object; a Python object outside the subset is refused
        # rather than given JS's primitive-receiver TypeError, which a `catch` could take.
        raise _js_python_object(obj, f"{key!r} in")
    text = _js_symbol_text(obj) if type(obj) is _JsSymbol else _js_str(obj)
    raise _JsTypeError(f"Cannot use 'in' operator to search for '{key}' in {text}")


def _js_in_symbol(key, obj):
    """`symbol in obj` (J105-CM1, J105-RF1; `_object.py`); a plain object or an array answers here."""
    kind = type(obj)
    if kind is dict:
        return False
    if kind is list:
        return key is _JS_SYM_ITERATOR or key is _JS_SYM_UNSCOPABLES
    if "_object" not in _JS_LOADED:
        _js_submodule("_object")
    return _js_ob_in_symbol(key, obj)


def _js_get_symbol(obj, key):
    """`obj[key]`, `key` a symbol (J105-RF1; `_object.py`)."""
    if "_object" not in _JS_LOADED:
        _js_submodule("_object")
    return _js_ob_get_symbol(obj, key)


# J89-2: the string-keyed members of Map.prototype and Set.prototype (Node 26.13).
_JS_MAP_PROTO_NAMES: _Final = frozenset(
    ("clear", "constructor", "delete", "entries", "forEach", "get", "getOrInsert",
     "getOrInsertComputed", "has", "keys", "set", "size", "values")
)
_JS_SET_PROTO_NAMES: _Final = frozenset(
    ("add", "clear", "constructor", "delete", "difference", "entries", "forEach", "has",
     "intersection", "isDisjointFrom", "isSubsetOf", "isSupersetOf", "keys", "size",
     "symmetricDifference", "union", "values")
)


def _js_destructure(value, count, text=None, call=False):
    """The first `count` items an array pattern reads: through the iterator, so a string gives code
    points; short input reads `undefined`. What does not iterate is V8's TypeError (J105-CFX, CFR
    r32), worded by the value's kind (`object null is not iterable (cannot read property
    Symbol(Symbol.iterator))`, `_js_not_iterable`), as V8 words a parameter, a parenthesized or
    member initializer and an assignment pattern; a value of any other kind is a run-time refusal.
    V8 names a declaration's bare-name initializer instead (`n is not iterable`; a call of one,
    `<text> is not a function or its return value is not iterable`): `text` / `call`, which the
    lowering does not pass yet (it would change a member's G6 lines: J105-CFX report, row 6b)."""
    if isinstance(value, list):
        items = value[:count]
    elif isinstance(value, (str, _JsMap, _JsSet, _JS_ITER_TYPES)):
        # ADLC B3 (#27), X6F2: lazily, as V8 steps an iterator: `next` is called once per item the
        # pattern names (a hole too), never for one it does not, and once the iterator is done a
        # later name reads `undefined` without another call. A Map or Set iterator (`m.keys()`)
        # is not closed here, so the next destructuring of it resumes where this one stopped.
        walk = iter(value)
        items = list(_js_itertools.islice(walk, count))
        if len(items) == count and (close := getattr(walk, "close", None)):
            close()
    else:
        if type(value) is _JsObj and value._js_side is not None:
            # J105-RFX (RFR B1): an own @@iterator.
            items = _js_ob_destructure(value, count)
            if items is not None:
                return items
        if isinstance(value, _JsProxyBase):
            # J105-RFX (RFR B3): Node's trap sequence, one step per name.
            items = list(_js_itertools.islice(_js_px_iterate(value), count))
            return items + [_JS_UNDEFINED] * (count - len(items))
        if text is not None:
            if call:
                raise _JsTypeError(f"{text} is not a function or its return value is not iterable")
            raise _JsTypeError(f"{text} is not iterable")
        _js_not_iterable(value)
        raise TypeError("crabpot: destructuring this value is outside the subset")
    return list(items) + [_JS_UNDEFINED] * (count - len(items))


def _js_destructure_rest(value, count, text=None, call=False):
    """J105-SC1 (J105-SCX m5: out of `_js_destructure`'s plain path): `_js_destructure` for a
    pattern with a `...rest` element, whose last item is a new array of every item the iteration
    has left (a hole of the source reads `undefined`, as V8's iterator reads it)."""
    if isinstance(value, list):
        items = value[:count]
        return list(items) + [_JS_UNDEFINED] * (count - len(items)) + [value[count:]]
    if isinstance(value, (str, _JsMap, _JsSet, _JS_ITER_TYPES)) or _js_rf_iterable(value):
        walk = iter(value if not _js_rf_iterable(value) else _js_iterable(value))
        items = []
        for _ in range(count):
            try:
                items.append(_js_b_next(walk))
            except _js_b_StopIteration:
                return items + [_JS_UNDEFINED] * (count - len(items)) + [[]]
        return items + [list(walk)]
    return _js_destructure(value, count, text, call)


# ------------------------------------------------------------ J87-3 (#316 G1): pricing, jobbudget


def _js_round(value):
    """`Math.round`: ToNumber, then the nearest integer, a tie toward +Infinity; NaN, the
    infinities and the sign of a zero kept, so `Math.round(-0.4)` is -0 (ECMA-262 21.3.2.28)."""
    if type(value) is int and _JS_SAFE_MIN <= value <= _JS_SAFE_MAX:
        return value
    if type(value) is not float:
        value = _js_math_arg(value)
    if type(value) is int or value != value or value in (_js_math.inf, -_js_math.inf):
        return value
    if -0.5 <= value < 0 or (value == 0 and _js_math.copysign(1.0, value) < 0):
        return -0.0
    whole = _js_math.floor(value)
    if value - whole >= 0.5:
        whole += 1
    return _js_double_out(float(whole))


# ASCII only: `\d` must not match other Unicode digits, which `int()` would then read as values.
_JS_DATE_ISO: _Final = _js_re.compile(
    r"([+-]\d{6}|\d{4})(?:-(\d{2})(?:-(\d{2}))?)?"
    r"(?:T(\d{2}):(\d{2})(?::(\d{2})(?:\.(\d{1,9}))?)?(Z|[+-]\d{2}:\d{2})?)?\Z",
    _js_re.ASCII,
)


def _js_date_parse(text):
    """`Date.parse(text)` for ECMA-262's Date Time String Format (21.4.1.32): a date-only form is
    UTC; a date-time form with `Z` or an offset is that instant, and (J105-DT1) without one local
    time, through `_date` under `TZ` (a zone it does not prove is refused). A day up to 31 runs into the next month, as V8 lets it. A date-only
    string with a field out of its ISO range is refused: V8 falls back to a local-time parse there.
    A date-time form out of range, or past the ±8.64e15 time value, is NaN in every zone. Any other
    string with a digit (V8's implementation-defined fallback formats) is answered only for the
    shapes `_date` lists (J105-DT3) and refused at run time otherwise, never guessed."""
    if not isinstance(text, str):
        raise TypeError("crabpot: Date.parse of anything but a string is outside the subset")
    m = _JS_DATE_ISO.match(text)
    if m is None:
        # J105-DT3: no ASCII digit is NaN in V8's legacy parser (probed); a listed shape is answered in `_date`,
        # any other is refused there.
        if not any("0" <= c <= "9" for c in text):
            return _js_math.nan
        return _js_module_getattr("_js_dt_parse_legacy")(text)
    year_s, month, day, hour, minute, second, frac, zone = m.groups()
    local = hour is not None and zone is None
    if hour is None and (
        year_s == "-000000" or not 1 <= int(month or 1) <= 12 or not 1 <= int(day or 1) <= 31
    ):
        # A date-only string with a field outside its ISO range: V8 falls back to its legacy parser,
        # which reads it as local time, so the answer depends on the zone. Refused, never NaN.
        raise TypeError(
            f"crabpot: Date.parse of {text!r}, a date-only string outside its ISO range (V8 reads it"
            " as local time), is outside the subset"
        )
    if year_s == "-000000":
        # A date-time form with Z or an offset: NaN in every time zone (probed).
        return _js_math.nan
    year = int(year_s)
    month = int(month or 1)
    day = int(day or 1)
    hour = int(hour or 0)
    minute = int(minute or 0)
    second = int(second or 0)
    ms = int((frac or "0")[:3].ljust(3, "0"))
    if not (1 <= month <= 12 and minute <= 59 and second <= 59):
        return _js_math.nan
    if hour > 24 or (hour == 24 and (minute or second or ms)):
        return _js_math.nan
    if not 1 <= day <= 31:
        # V8 takes any day up to 31 and lets it run into the next month (`2023-02-29` is March 1).
        return _js_math.nan
    # Days from 1970-01-01 to `year-month-day` (proleptic Gregorian, any sign of year).
    y = year - (month <= 2)
    era = y // 400
    yoe = y - era * 400
    doy = (153 * (month + (-3 if month > 2 else 9)) + 2) // 5 + day - 1
    doe = yoe * 365 + yoe // 4 - yoe // 100 + doy
    days = era * 146097 + doe - 719468
    t = ((days * 24 + hour) * 60 + minute) * 60000 + second * 1000 + ms
    if local:
        # J105-DT1: a date-time with no `Z` or offset is local time (`_date`, under `TZ`).
        t = _js_module_getattr("_js_dt_local_utc")(t)
    elif zone not in (None, "Z"):
        sign = 1 if zone[0] == "+" else -1
        oh, om = int(zone[1:3]), int(zone[4:6])
        if oh > 23 or om > 59:
            return _js_math.nan
        t -= sign * (oh * 60 + om) * 60000
    if not abs(t) <= 8.64e15:
        return _js_math.nan
    return t


def _js_number_is_finite(value):
    """`Number.isFinite`: a number that is neither NaN nor +-Infinity; no coercion, so a string or
    a boolean is not finite. An int past the double range is Infinity in JS, so not finite."""
    # J103-D7: a float or a safe int is its own `_js_num` (the lines below).
    if type(value) is float:
        return _js_math.isfinite(value)
    if type(value) is int and _JS_SAFE_MIN <= value <= _JS_SAFE_MAX:
        return True
    if not _js_is_number(value):
        return False
    value = _js_num(value)
    return type(value) is int or _js_math.isfinite(value)


def _js_trunc(value):
    """`Math.trunc`: ToNumber, then toward zero; NaN, the infinities and the sign of a zero kept, so
    `Math.trunc(-0.5)` is -0."""
    # J103-D7: a safe int is its own ToNumber and whole; a float is its own ToNumber.
    if type(value) is int and _JS_SAFE_MIN <= value <= _JS_SAFE_MAX:
        return value
    if type(value) is not float:
        value = _js_math_arg(value)
    if type(value) is int or value != value or value in (_js_math.inf, -_js_math.inf):
        return value
    whole = float(_js_math.trunc(value))
    if whole == 0:
        # J105-TF2: +0 (from +0 or a fraction in (0, 1)) is the int 0; only -0 is a float.
        return -0.0 if _js_math.copysign(1.0, value) < 0 else 0
    return _js_double_out(whole)


def _js_m_splice(receiver, start=_JS_ABSENT, *rest):
    """`a.splice(start, deleteCount?, ...items)`: in place; returns the removed elements. `start`
    and `deleteCount` are ToIntegerOrInfinity, clamped as JS clamps them."""
    items = _js_array("splice", receiver)
    if start is _JS_ABSENT:
        start, rest = 0, (0,)
    if _JS_FROZEN and id(items) in _JS_FROZEN:
        _js_frozen_array("splice", items, (start, *rest))
    length = len(items)
    begin = _js_to_integer(start)
    if begin == -_js_math.inf:
        begin = 0
    elif begin < 0:
        begin = max(length + begin, 0)
    else:
        begin = min(begin, length)
    if not rest:
        count = length - begin
    else:
        count = _js_to_integer(rest[0])
        count = 0 if count == -_js_math.inf else count
        count = int(min(max(count, 0), length - begin))
    removed = items[begin : begin + count]
    items[begin : begin + count] = list(rest[1:])
    return removed


def _js_m_reduce(receiver, callback, *initial):
    """`a.reduce(cb, initial?)`: left to right over the length read once at the start (an index the
    callback made disappear is skipped, as a hole is); with no initial value and no element, JS's
    TypeError."""
    items = _js_array("reduce", receiver)
    callback = _js_loosen(callback, 4)
    length = len(items)
    index = 0
    if initial:
        accumulator = initial[0]
    else:
        if length == 0:
            raise _JsTypeError("Reduce of empty array with no initial value")
        accumulator = items[0]
        index = 1
    while index < length:
        if index < len(items):
            accumulator = callback(accumulator, items[index], index, receiver)
        index += 1
    return accumulator


def _js_opt_then(obj, then):
    """ADLC B3 (#27): `obj?.<rest of the chain>`: `undefined` when `obj` is null or undefined (the
    rest short-circuited, never evaluated), else `then(obj)`, the rest."""
    if obj is None or obj is _JS_UNDEFINED:
        return _JS_UNDEFINED
    return then(obj)


def _js_arguments_callee():
    """J105-FM2b (FM1 spec 5.5, 9.3): `arguments.callee` in a strict function, V8's words."""
    raise _JsTypeError(
        "'caller', 'callee', and 'arguments' properties may not be accessed on strict mode "
        "functions or the arguments objects for calls to them"
    )


def _js_opt_get(obj, key):
    """`obj?.[key]` / `obj?.key`: `undefined` when `obj` is null or undefined, else the read."""
    if obj is None or obj is _JS_UNDEFINED:
        return _JS_UNDEFINED
    return _js_get(obj, key)


def _js_json_number(text):
    """A JSON number token as the JS number `JSON.parse` reads it: the nearest double (so a long
    integer rounds and one past the range is Infinity), spelled as an int when integral within
    2^53 and not -0."""
    return _js_double_out(float(text))


@_mypyc_attr(native_class=False)
class _JsJsonParseError(_JsSyntaxError):
    """The SyntaxError `JSON.parse` throws. Its JS `message` is V8's wording, which CPython's
    decoder does not reproduce, so generated code reading it raises instead of answering a different
    sentence; a Python caller sees CPython's own decoder message as the exception's text."""

    def __init__(self, python_message):
        Exception.__init__(self, python_message)
        object.__setattr__(self, "_js_python_message", python_message)

    @property
    def message(self) -> str:  # type: ignore[override]
        raise TypeError("crabpot: the message of a JSON.parse SyntaxError is outside the subset")

    def __str__(self):
        return self._js_python_message


def _js_json_int(text):
    """J90-P: `_js_json_number` for an integer token. One shorter than 16 characters other than
    `-0` (JSON has no leading zeros, so `-0` is the only negative zero) is below 10^15 < 2^53 in
    magnitude, so `int(text)` is the double JS reads, exactly; any other takes `_js_json_number`."""
    if len(text) < 16 and text != "-0":
        return int(text)
    return _js_json_number(text)


def _js_json_ints_exact(text):
    """J90-P: whether `int()` reads every integer token of `text` as `JSON.parse` does: no `-0`
    token and no token of 16 digits or more. A run of 16 digits counts unless what precedes it
    (past a `-` and blanks) is a character no token follows (a letter, a quote): only after `[`,
    `,`, `:` or at the start can a run be a token. Conservative: a string that only looks like
    a token answers False, which costs the per-token hook, never a wrong number.

    J90-PF: a `-0` likewise: only one after `[`, `,`, `:` or at the start (past blanks) can be a
    token; one after any other character is inside a string (`"audit-0"`) or an exponent
    (`1e-0`, a float token) and never reaches `parse_int`. A hot index head names files and
    slugs such as `x-0-y`, and one such `-0` sent the whole 180 KB text through the hook.

    J91-3 (#341): the same answer, read over the UTF-8 bytes (no byte of a multi-byte sequence is
    ASCII, so each ASCII character is one byte at its place): the `-0` candidates by the same
    pattern over the bytes; and the runs of 16 digits first through `_JS_JSON_RUN_PROBE`, which
    maps every digit to `0`, each of `[`, `,`, `:`, `-` and the four blanks to `a`, and any other
    byte to `b`. A run that could be a token starts right after one of those (or at the start), so
    with no `a` + 16 zeros in the probe and the probe not starting with 16 zeros there is none; a
    run after a quote or a letter (an index's 19-digit `mtime_ns` strings) costs no loop. Only a
    probe that has such a candidate walks the runs as before."""
    data = text.encode("utf-8", "surrogatepass")
    for match in _JS_JSON_NEG_ZERO_BYTES.finditer(data):
        before = match.start() - 1
        while before >= 0 and data[before] in b" \t\n\r":
            before -= 1
        if before < 0 or data[before] in b"[,:":
            return False
    probe = data.translate(_JS_JSON_RUN_PROBE)
    if _JS_SIXTEEN_ZEROS not in probe or (
        _JS_JSON_RUN_AFTER_TOKEN not in probe and not probe.startswith(_JS_SIXTEEN_ZEROS)
    ):
        return True
    zeros = data.translate(_JS_DIGITS_TO_ZERO)
    at = zeros.find(_JS_SIXTEEN_ZEROS)
    while at != -1:
        # `find` answers the leftmost match, so `at` starts its run of digits.
        before = at - 1
        if before >= 0 and data[before] == 0x2D:
            before -= 1
        while before >= 0 and data[before] in b" \t\n\r":
            before -= 1
        if before < 0 or data[before] in b"[,:":
            return False
        at = zeros.find(_JS_SIXTEEN_ZEROS, _JS_ZERO_RUN.match(zeros, at).end())
    return True


def _js_json_reject_constant(name):
    # CPython's decoder accepts the bare tokens NaN, Infinity and -Infinity; JSON.parse does not.
    raise ValueError(name)


def _js_json_parse(text):
    """`JSON.parse(text)`: the JSON grammar exactly (CPython's decoder, strict, with the three
    non-standard constants refused), numbers as JS numbers (`_js_json_number`), objects as dicts in
    source order with a repeated key keeping its first position and its last value, as JS's
    CreateDataProperty does, and `__proto__` an ordinary own key. A malformed text is a SyntaxError
    (`_JsJsonParseError`). Nesting deeper than CPython's recursion limit is read without recursion
    (`_js_json_parse_deep`, J88-2), as V8 reads it."""
    if not isinstance(text, str):
        raise TypeError("crabpot: JSON.parse of anything but a string is outside the subset")
    if "\\" in text and not text.isascii() and _JS_JSON_HALF.search(text) and not _js_lacks_surrogate(text):
        text = _js_helper("_js_ob_json_halves")(text)
    # J90-P: one decoder, made once (`json.loads` with hooks builds a new one, and its scanner,
    # per call: half the cost of a short line). `json.loads` refuses a leading BOM before it
    # decodes; so does this, with its error.
    try:
        if text.startswith("\ufeff"):
            raise _js_jsonlib.JSONDecodeError(
                "Unexpected UTF-8 BOM (decode using utf-8-sig)", text, 0
            )
        # J90-P: a long text whose every integer token `int()` reads exactly (no run of 16 digits
        # anywhere, no `-0` token: `_js_json_int`'s test, made once over the raw text, so a string
        # that only looks like such a token costs the per-token hook, never the reverse) takes
        # CPython's own integers; a short one, the per-token hook (cheaper than the scan).
        # J90-PF: and a text of 513-2048 characters with a comma every eight or fewer (an index
        # shard: an integer at nearly every comma), which took twice as long through the hook
        # (the scan costs about 0.17 us and 0.7 ns a character, the hook 0.07 us an integer).
        # An event line (a few integers among strings, mostly under 512 characters) does not
        # qualify. Which decoder is a cost only: both read every text the scan admits alike.
        decoder = _JS_JSON_DECODER
        size = len(text)
        if (
            size > 2048 or (size > 512 and text.count(",") * 8 > size)
        ) and _js_json_ints_exact(text):
            decoder = _JS_JSON_DECODER_INTS
        # J90-P: the cyclic collector off while the decoder only allocates (J68-5 measured a
        # postings shard parse at half the time with it off); back on only if it was on.
        collecting = _js_gc.isenabled()
        _js_gc.disable()
        try:
            return decoder.decode(text)
        finally:
            if collecting:
                _js_gc.enable()
    except _js_b_RecursionError:
        # J88-2: V8 parses any depth; the iterative reading answers what `json.loads` would
        # have answered with no recursion limit.
        pass
    except ValueError as error:
        raise _JsJsonParseError(str(error)) from None
    try:
        return _js_json_parse_deep(text)
    except _JsJsonParseError:
        raise
    except ValueError as error:
        raise _JsJsonParseError(str(error)) from None


def _js_catch(error):
    """`catch`: `error` when a JS `catch` would see it, else re-raised. A JS throw is a `_JsError`,
    an `OSError` an adapter raised where Node throws an fs Error, or the one plain `TypeError` the
    runtime raises with JS's own sentence (`Cannot read properties of null ...`). A subset refusal
    (`crabpot: ...`), a recursion or memory limit, and any other Python exception are not something
    JS could have thrown, so a `catch` never swallows them."""
    if isinstance(error, _JS_ERROR_CLASS) or isinstance(error, _js_b_OSError):
        return error
    if type(error) is TypeError and str(error).startswith("Cannot read properties of "):
        return error
    if type(error) is _js_b_NameError:
        # J105-MS1: a module binding read in its temporal dead zone (unbound in Python): Node's
        # ReferenceError, when the module that read it lists it in its `_JS_TDZ_NAMES`.
        tb = error.__traceback__
        while tb is not None and tb.tb_next is not None:
            tb = tb.tb_next
        names = tb.tb_frame.f_globals.get("_JS_TDZ_NAMES") if tb is not None else None
        if names and error.name in names:
            return _JsReferenceError(f"Cannot access '{names[error.name]}' before initialization")
    # J105-OC5: `this.x` in a method called without a `this`.
    if type(error) is AttributeError and (found := _js_helper("_js_cls_this_error")(error)):
        return found
    if type(error) is _JsThrownValue:
        if error.value is None:
            # The output reads `None` as "nothing was caught".
            raise TypeError("crabpot: catching a thrown null is outside the subset") from None
        return error.value
    raise error


def _js_py_value(value):
    """A JS value lifted into the Python value a hand-written caller is given, as a host's `fromJs`
    (the JS side's lift into a JSON-ready value) lifts it for `dumpJson`: a number that is a safe integer (and not
    -0) is an `int`, any other number a `float`; `undefined` is `None`; lists and dicts are copied
    through. Not used by generated code: shims call it on what a generated function returns."""
    if value is _JS_UNDEFINED or value is None:
        return None
    if isinstance(value, bool) or isinstance(value, str):
        return value
    if isinstance(value, int):
        if -(2**53 - 1) <= value <= 2**53 - 1:
            return value
        return float(_js_num(value))
    if isinstance(value, float):
        if (
            value == value
            and _js_math.isfinite(value)
            and value.is_integer()
            and abs(value) <= 2**53 - 1
            and not (value == 0 and _js_math.copysign(1.0, value) < 0)
        ):
            return int(value)
        return value
    if isinstance(value, list):
        _js_no_holes("lifting an array", value)
        return [_js_py_value(item) for item in value]
    if type(value) is _JsObj and value._js_side is not None:
        # J105-RF1: the enumerable own string-keyed properties, each read with [[Get]].
        return {key: _js_py_value(_js_get(value, key)) for key in _js_own_property_names(value)}
    if isinstance(value, dict):
        return {key: _js_py_value(item) for key, item in value.items()}
    raise TypeError(
        f"crabpot: lifting {type(value).__name__} into a Python value is outside the subset"
    )


# ---------------------------------------------------------------- J88-2 (#316 G2: event log,
# token ledger, log segment)

# A Node `Buffer`: `bytes` (what Node hands back from a read or a `concat`), a `bytearray` (from
# `Buffer.alloc`, which `readSync` fills in place) or a `memoryview` of one (`subarray`, which
# shares the bytes it views, as Node's does).
_JS_BYTES: _Final = (bytes, bytearray, memoryview)


def _js_buffer_to_string(buffer, encoding=_JS_UNDEFINED):
    """`buf.toString(encoding?)`: `utf8` (the default) decodes as Node's does, one U+FFFD per
    maximal invalid subpart and a BOM kept, which `bytes.decode('utf-8', 'replace')` is (J86's
    measurement, the TextDecoder row); `hex` is two lowercase digits a byte; J89-2: `latin1` is one
    character U+0000..U+00FF a byte, as Node's `latin1` (alias `binary`) decoder writes it."""
    if encoding is _JS_UNDEFINED or encoding in ("utf8", "utf-8"):
        return _js_b_bytes(buffer).decode("utf-8", "replace")
    if encoding in ("latin1", "binary"):
        return _js_b_bytes(buffer).decode("latin-1")
    if encoding == "hex":
        return _js_b_bytes(buffer).hex()
    if encoding == "base64":
        # J90-3: RFC 4648 base64 with `=` padding, Node's `base64` encoder (`retention.ts`'s
        # `entry` of a file that is not UTF-8).
        return _js_base64.b64encode(_js_b_bytes(buffer)).decode("ascii")
    raise TypeError(f"crabpot: Buffer.toString({encoding!r}) is outside the subset")


def _js_m_equals(receiver, other):
    """`buf.equals(other)` (J90-3): whether two Buffers hold the same bytes; anything but two
    Buffers is outside the subset (Node throws ERR_INVALID_ARG_TYPE for a second not a Buffer)."""
    if not isinstance(receiver, _JS_BYTES):
        if isinstance(receiver, _JsViewBase):
            # J105-BY1: a Buffer made by `Buffer.from` (`_binary`).
            return receiver._js_equals(other)
        raise _js_outside("equals", receiver)
    if not isinstance(other, _JS_BYTES):
        other = other._js_bytes() if isinstance(other, _JsViewBase) else None
        if other is None:
            raise TypeError("crabpot: Buffer.equals of anything but a Buffer is outside the subset")
    return _js_b_bytes(receiver) == _js_b_bytes(other)


def _js_m_subarray(receiver, start=_JS_UNDEFINED, end=_JS_UNDEFINED):
    """`buf.subarray(start, end)`: a view sharing the bytes (a `memoryview`), bounds as `slice`.
    J105-VR3: a typed array's is its own (`_binary`)."""
    if isinstance(receiver, _JsViewBase):
        return receiver._js_subarray(start, end)
    if not isinstance(receiver, _JS_BYTES):
        raise _js_outside("subarray", receiver)
    length = len(receiver)
    lo = _js_slice_bound(start, length, 0)
    hi = _js_slice_bound(end, length, length)
    return _js_b_memoryview(receiver)[lo : max(lo, hi)]


def _js_m_endsWith(receiver, suffix, end=_JS_UNDEFINED):
    """`s.endsWith(suffix)`, by UTF-16 code unit (as `_js_m_startsWith`)."""
    # J90-P4: two `str`s, the branch below's answer for exactly them, ahead of its calls.
    # J105-TF1X (M1): an ASCII suffix needs no scan of the receiver (as `_js_m_startsWith`).
    if type(receiver) is str and type(suffix) is str and end is _JS_UNDEFINED:
        # J103-U6: a branch, not the call's value: with both narrowed to `str`, mypyc 2.4.1 calls
        # `CPyStr_Endswith` (a C int) and boxed that as an int, so the compiled answer was 1 / 0.
        if suffix.isascii():
            return True if receiver.endswith(suffix) else False
        return True if _js_code_units(receiver).endswith(_js_code_units(suffix)) else False
    if isinstance(receiver, str):
        if isinstance(suffix, _JsRegExp):
            # J105-TF1: IsRegExp of the argument is Node's TypeError.
            raise _js_regexp_search("endsWith")
        suffix = _js_to_string(suffix)
        if end is not _JS_UNDEFINED:
            # J103-U6 (B1a): `s.endsWith(suffix, end)`: the end clamped as `startsWith`'s start.
            units = _js_code_units(receiver)
            return units.endswith(_js_code_units(suffix), 0, _js_clamp_position(end, len(units)))
        if suffix.isascii():
            return receiver.endswith(suffix)
        return _js_code_units(receiver).endswith(_js_code_units(suffix))
    raise _js_outside("endsWith", receiver)


# J95-4 (G7-4): `s.normalize('NFC')`. CPython's `unicodedata` is Node 26.13's (ICU, Unicode 17.0)
# answer except where its Unicode version is older, measured over every code point but the
# surrogates (each alone, its NFD, and the NFC of its NFD) and over the canonical reordering of
# every code point against a mark of each of the 55 classes: Node composes 20 pairs CPython 3.10
# to 3.13 does not know (Unicode 16.0: Todhri, Tulu-Tigalari, Gurung Khema, Kirat Rai; 0 apart on
# 3.14), and gives code points a nonzero combining class CPython calls 0 (J105-PY2: 40 on 3.10;
# Unicode 14.0 to 17.0 marks). The pairs are Node's answer, and the classes are `_unidata` table 7
# (`_js_nfc_tables`); a string holding none of the code points they name (most strings) is
# CPython's NFC unchanged.
_JS_NFC_PAIRS_NODE: _Final = {
    (0x105D2, 0x0307): 0x105C9, (0x105DA, 0x0307): 0x105E4, (0x11382, 0x113C9): 0x11383,
    (0x11384, 0x113BB): 0x11385, (0x1138B, 0x113C2): 0x1138E, (0x11390, 0x113C9): 0x11391,
    (0x113C2, 0x113C2): 0x113C5, (0x113C2, 0x113B8): 0x113C7, (0x113C2, 0x113C9): 0x113C8,
    (0x1611E, 0x1611E): 0x16121, (0x1611E, 0x16129): 0x16122, (0x1611E, 0x1611F): 0x16123,
    (0x16129, 0x1611F): 0x16124, (0x1611E, 0x16120): 0x16125, (0x16121, 0x1611F): 0x16126,
    (0x16122, 0x1611F): 0x16127, (0x16121, 0x16120): 0x16128, (0x16D67, 0x16D67): 0x16D68,
    (0x16D63, 0x16D67): 0x16D69, (0x16D69, 0x16D67): 0x16D6A,
}
# The pairs this CPython does not compose itself, and their composites decomposed (recursively).
_JS_NFC_PAIRS: _Final = {
    pair: composite
    for pair, composite in _JS_NFC_PAIRS_NODE.items()
    if _js_unicodedata.normalize("NFC", chr(pair[0]) + chr(pair[1])) != chr(composite)
}
_JS_NFC_SPLIT: _Final = {composite: pair for pair, composite in _JS_NFC_PAIRS.items()}
_JS_NFC: list = []


def _js_nfc_tables():
    """`[classes, touched]`: the code points whose combining class this CPython reads otherwise
    than Unicode 17.0, as `{code point: class}` (none, and nothing loaded, on a CPython whose
    Unicode is 17.0.0), and every code point that sends a string through `_js_nfc_node`: one of
    those, a composite it does not decompose, the first half of a pair it does not compose."""
    if not _JS_NFC:
        classes = {}
        if _js_unicodedata.unidata_version != _JS_UNICODE_PINNED:
            for cp, kind in _js_module_getattr("_js_unidata_table")(7).items():
                if _js_unicodedata.combining(chr(cp)) != kind:
                    classes[cp] = kind
        touched = frozenset(set(classes) | set(_JS_NFC_SPLIT) | {pair[0] for pair in _JS_NFC_PAIRS})
        # one atomic publish (J105-PY2X)
        _JS_NFC[:] = (classes, touched)
    return _JS_NFC


def _js_nfc_class(ch):
    return _JS_NFC[0].get(ord(ch), _js_unicodedata.combining(ch))


def _js_nfc_decompose(ch, out):
    pair = _JS_NFC_SPLIT.get(ord(ch))
    if pair is None:
        out.append(ch)
        return
    _js_nfc_decompose(chr(pair[0]), out)
    _js_nfc_decompose(chr(pair[1]), out)


def _js_nfc_compose(first, second):
    found = _JS_NFC_PAIRS.get((ord(first), ord(second)))
    if found is not None:
        return chr(found)
    both = _js_unicodedata.normalize("NFC", first + second)
    return both if len(both) == 1 else None


def _js_nfc_node(text):
    """UAX #15 NFC over CPython's decompositions and compositions with Node's two tables on top:
    the canonical decomposition, the canonical ordering (a stable sort of each run of nonzero
    classes), then the canonical composition (a character composes with the last starter unless a
    character between them has class 0 or a class at or above its own)."""
    chars = []
    for ch in _js_unicodedata.normalize("NFD", text):
        _js_nfc_decompose(ch, chars)
    i = 0
    while i < len(chars):
        if _js_nfc_class(chars[i]) == 0:
            i += 1
            continue
        j = i
        while j < len(chars) and _js_nfc_class(chars[j]) != 0:
            j += 1
        chars[i:j] = sorted(chars[i:j], key=_js_nfc_class)
        i = j
    out = []
    starter = -1
    last = 0
    for ch in chars:
        cls = _js_nfc_class(ch)
        if starter >= 0 and (last < cls or last == 0):
            composite = _js_nfc_compose(out[starter], ch)
            if composite is not None:
                out[starter] = composite
                continue
        if cls == 0:
            starter = len(out)
            last = 0
        else:
            last = cls
        out.append(ch)
    return "".join(out)


def _js_m_normalize(receiver, form=_JS_UNDEFINED):
    """`s.normalize()` / `s.normalize('NFC')` (G7-4): canonical composition, Node's answer (the
    tables above); a lone surrogate is kept, as on both sides. Any other form is outside the
    subset."""
    text = _js_string_receiver("normalize", receiver)
    if form is not _JS_UNDEFINED and form != "NFC":
        raise TypeError("crabpot: .normalize() with a form other than 'NFC' is outside the subset")
    if text.isascii():
        return text
    touched = _js_nfc_tables()[1]
    if touched and not touched.isdisjoint(_js_b_map(ord, text)):
        return _js_nfc_node(text)
    return _js_unicodedata.normalize("NFC", text)


def _js_m_trim(receiver):
    """`s.trim()`: WhiteSpace and LineTerminator off both ends (`_JS_WHITESPACE`, which is not
    `str.strip()`'s set: U+FEFF is JS whitespace, U+001C-U+001F and U+0085 are not)."""
    if isinstance(receiver, str):
        return receiver.strip(_JS_WHITESPACE)
    raise _js_outside("trim", receiver)


def _js_m_values(receiver):
    """`m.values()`: a Map's values, a Set's items or an array's elements, in order, each walked
    live as the loop runs (ADLC B3 (#27), X6; an array's: `_js_array_walk`)."""
    if isinstance(receiver, _JsMap):
        return _JsLiveIter((value for _, value in _js_live_walk(receiver)))
    if isinstance(receiver, _JsSet):
        return _JsLiveIter((item for item, _ in _js_live_walk(receiver)))
    if isinstance(receiver, list):
        return _JsLiveIter(_js_array_walk(receiver, 1))
    if isinstance(receiver, _JsViewBase) and receiver._js_params:
        # J105-NG2: a URLSearchParams (`_url`) answers its own `values`.
        return receiver._js_method("values")()
    return _js_chain_method(receiver, "values", ())


def _js_m_keys(receiver):
    """`m.keys()` (J89-4a): a Map's keys, a Set's items or an array's indexes, in order, each
    walked live (ADLC B3 (#27), X6; an array's: `_js_array_walk`)."""
    if isinstance(receiver, _JsMap):
        return _JsLiveIter((key for key, _ in _js_live_walk(receiver)))
    if isinstance(receiver, _JsSet):
        return _JsLiveIter((item for item, _ in _js_live_walk(receiver)))
    if isinstance(receiver, list):
        return _JsLiveIter(_js_array_walk(receiver, 0))
    if isinstance(receiver, _JsViewBase) and receiver._js_params:
        # J105-NG2: a URLSearchParams (`_url`) answers its own `keys`.
        return receiver._js_method("keys")()
    return _js_chain_method(receiver, "keys", ())


def _js_array_walk(receiver, kind):
    """J105-DXX: the walk of V8's Array Iterator, `.keys()` (kind 0), `.values()` (1) or
    `.entries()` (2): the length is read at each step (an element pushed meanwhile is visited) and
    the walk, once ended, stays ended."""
    index = 0
    while index < len(receiver):
        item = receiver[index] if kind else 0
        yield index if kind == 0 else item if kind == 1 else [index, item]
        index += 1


def _js_live_walk(receiver):
    """ADLC B3 (#27), X5/X6: the live walk of a Map (yielding `(key, value)`) or a Set (`(item,
    item)`) that V8's table iteration makes, one step per entry: an entry added meanwhile is
    visited, one deleted before the walk reaches it is not, one deleted and added again is visited
    again at the end, and `clear()` ends the walk (what is added after it is visited). `queue`
    holds the tags still to visit; `visited` those the walk has passed and the table still holds.
    Nothing changing the table's order or size (a `set` of a held key aside) leaves it as it is; a
    `delete` or `clear` tells `gone` (the collection's `_watch`), a plain add shows as growth at
    the end of the table. The watcher is taken off when the walk ends or is closed (a `break`, a
    `return` or a throw out of the loop that drives it)."""
    is_map = isinstance(receiver, _JsMap)
    if is_map and receiver._keys is _JS_REORDER:
        receiver._settle()
    table = receiver._entries if is_map else receiver._items
    keys = receiver._keys if is_map else None
    queue = list(table)
    visited = set()
    gone = set()
    # J105-HP1: a subclass that skipped `__init__` has no `_watch` yet: that reads as `None`.
    if getattr(receiver, "_watch", None) is None:
        receiver._watch = [gone]
    else:
        receiver._watch.append(gone)
    size = len(table)
    index = 0
    try:
        while index < len(queue):
            tag = queue[index]
            index += 1
            if tag not in table:
                continue
            visited.add(tag)
            value = table[tag]
            if is_map:
                yield (tag if keys is None else keys.get(tag, tag)), value
            else:
                yield value, value
            if gone:
                # A delete or clear: what the walk passed and the table still holds comes first in
                # the table, the rest (and anything deleted and added again) after it.
                visited.difference_update(gone)
                gone.clear()
                queue = list(table)
                index = len(visited)
            elif len(table) != size:
                # Entries were only added, at the end of the table.
                queue.extend(reversed(list(_js_itertools.islice(reversed(table), len(table) - size))))
            size = len(table)
            if is_map:
                keys = receiver._keys
    finally:
        left = [other for other in (receiver._watch or ()) if other is not gone]
        receiver._watch = left or None


def _js_collection_for_each(receiver, callback):
    """ADLC B3 (#27), X5: `m.forEach(cb)` on a Map (`cb(value, key, m)`) or a Set (`cb(item, item,
    s)`), over the live walk (`_js_live_walk`)."""
    callback = _js_loosen(callback, 3)
    if isinstance(receiver, _JsMap):
        for key, value in _js_live_walk(receiver):
            callback(value, key, receiver)
    else:
        for item, _ in _js_live_walk(receiver):
            callback(item, item, receiver)
    return _JS_UNDEFINED


def _js_m_forEach(receiver, callback):
    """`a.forEach(cb)` (J89-4a) on an array: `cb(item, index, a)` for each index below the
    length read once at the start that is still present when reached (one the callback removed is
    skipped, as JS skips a missing index); answers `undefined`. A Map or a Set is walked live
    (`_js_collection_for_each`), a subclass of one too (after the exact-type fast path)."""
    if type(receiver) is _JsMap or type(receiver) is _JsSet:
        return _js_collection_for_each(receiver, callback)
    if not isinstance(receiver, list) and isinstance(receiver, (_JsMap, _JsSet)):
        return _js_collection_for_each(receiver, callback)
    if not isinstance(receiver, list) and isinstance(receiver, _JsViewBase) and receiver._js_params:
        # J105-NG2: a URLSearchParams (`_url`): `callback(value, name, params)`.
        return receiver._js_method("forEach")(callback)
    items = _js_array("forEach", receiver)
    callback = _js_loosen(callback, 3)
    for index in range(len(items)):
        if index < len(items):
            callback(items[index], index, receiver)
    return _JS_UNDEFINED


def _js_m_copyWithin(receiver, target, start, end=_JS_UNDEFINED):
    """`a.copyWithin(target, start, end?)` (J89-4a), an array only: ECMA-262's steps (each bound
    ToIntegerOrInfinity, a negative one from the end, clamped to the length; the count the smaller
    of what is left of the source and of the target), copying in place as if through a temporary,
    which is what JS's direction-aware loop amounts to on an array without holes. Answers the
    array."""
    items = _js_array("copyWithin", receiver)
    if _JS_FROZEN and id(items) in _JS_FROZEN:
        _js_frozen_array("copyWithin", items, (target, start, end))
    length = len(items)

    def bound(value, default):
        if value is _JS_UNDEFINED:
            return default
        n = _js_to_integer(value)
        if n == -_js_math.inf:
            return 0
        if n < 0:
            return max(length + int(n), 0)
        return length if n == _js_math.inf else min(int(n), length)

    to = bound(target, 0)
    begin = bound(start, 0)
    finish = bound(end, length)
    count = min(finish - begin, length - to)
    if count > 0:
        items[to : to + count] = items[begin : begin + count]
    return items


def _js_to_int32(value):
    number = _js_to_number(_js_to_primitive(value))
    if number != number or number in (_js_math.inf, -_js_math.inf):
        return 0
    n = int(number) & 0xFFFFFFFF
    return n - 0x100000000 if n >= 0x80000000 else n


def _js_sar(left, right):
    """`left >> right` (J89-4a): ToInt32 of the left, ToUint32 of the count mod 32 (the low five
    bits, which ToInt32's carry too), and the sign-propagating shift: a Python `>>` of an int in
    Int32 range is that arithmetic shift."""
    kind_l, kind_r = type(left), type(right)
    if (kind_l is not int and kind_l is not float or kind_r is not int and kind_r is not float) and (
        kind_l not in _JS_BIT_PLAIN or kind_r not in _JS_BIT_PLAIN
    ):
        return _js_bitwise_slow(left, right, _js_sar, _js_big_sar)
    return _js_to_int32(left) >> (_js_to_int32(right) & 31)


# J105-BI1: the types of a primitive that is not a BigInt, whose ToNumeric is its ToNumber: the
# operands of the number path of the bitwise operators (a set: one lookup per operand).
_JS_BIT_PLAIN: _Final = frozenset({int, float, str, bool, type(None), type(_JS_UNDEFINED)})


def _js_bitwise_slow(left, right, number_op, big_op):
    """J105-BI1: a bitwise operator with an operand that is a BigInt or an object: ToNumeric of
    each once, left first (an object's `valueOf` may answer a BigInt), then the BigInt operator
    (exact for two BigInts, JS's mixing TypeError otherwise) or the number one on the primitives."""
    left, right = _js_to_numeric(left), _js_to_numeric(right)
    if isinstance(left, _JsBigInt) or isinstance(right, _JsBigInt):
        return big_op(left, right)
    return number_op(left, right)


# J103-U6 (B4): an operator with a proven BigInt operand. Two BigInts answer exactly (Python's ints
# are two's complement of unbounded width, as BigInt's bitwise operators define them); a BigInt and
# anything else throw JS's TypeError (`_js_bigint_operands`). J103-UX2 (e6): a shift whose answer
# is wider than V8's `BigInt::kMaxLengthBits` (2**30 bits of magnitude) throws V8's RangeError.
_JS_BIG_MAX_BITS: _Final = 1 << 30


def _js_big_shift(value, count):
    """`value * 2**count` floored (BigInt's `<<`; `>>` is a negated count)."""
    if count >= 0:
        if value and abs(value).bit_length() + count > _JS_BIG_MAX_BITS:
            raise _JsRangeError("Maximum BigInt size exceeded")
        return _JsBigInt(value << count)
    if -count > value.bit_length() + 1:
        return _JsBigInt(-1 if value < 0 else 0)
    return _JsBigInt(value >> -count)


def _js_big_sar(left, right):
    a, b = _js_bigint_operands(left, right)
    return _js_big_shift(a, -b)


# J103-U6 (B2): deterministic builtin functions.


def _js_number_arg(value):
    """ToNumber of an argument (ToPrimitive first); a BigInt throws, as in JS."""
    return _js_to_number(_js_to_primitive(value))


def _js_array_from(items, map_fn=_JS_UNDEFINED):
    """`Array.from(items, mapFn?)` (J103-UX2, audit B2e): an array, a string (by code point), a
    `Set` or a `Map` (its `[key, value]` entries) is iterated as `for ... of` iterates it; a plain
    object is array-like (ToLength of its `length`, then each index key read, a missing one
    `undefined`; past 2**32 - 1 elements V8's RangeError); a number, boolean or BigInt has no
    length (`[]`). `mapFn(value, index)` maps each element as it is read. `null` / `undefined`
    throw JS's TypeError; a mapFn that is not a function, and any other value, are outside the
    subset."""
    if map_fn is not _JS_UNDEFINED and not callable(map_fn):
        raise TypeError(
            "crabpot: Array.from with a mapFn that is not a function is outside the subset"
        )
    if map_fn is not _JS_UNDEFINED:
        map_fn = _js_loosen(map_fn, 2)
    if items is None or items is _JS_UNDEFINED:
        shown = "undefined" if items is _JS_UNDEFINED else "object null"
        raise _JsTypeError(
            f"{shown} is not iterable (cannot read property Symbol(Symbol.iterator))"
        )
    out = []
    if type(items) is list or type(items) is _JS_HOLEY_CLASS:
        # ADLC B3 (#27): a hole reads as `undefined`, which its slot holds.
        index = 0
        while index < len(items):
            value = items[index]
            out.append(value if map_fn is _JS_UNDEFINED else map_fn(value, index))
            index += 1
        return out
    if type(items) is _JsObj and items._js_side is not None and _JS_SYM_ITERATOR in items._js_side.props:
        # J105-RF1 (4.3): an own @@iterator method is iterated, not the array-like.
        stepped = _js_ob_iterate(items)
        if stepped is not None:
            items = list(stepped)
    elif isinstance(items, _JsProxyBase):
        # J105-RFX (RFR B3): Node's trap sequence, mapped per step.
        items = _js_px_iterate(items)
        for index, value in enumerate(items):
            out.append(value if map_fn is _JS_UNDEFINED else map_fn(value, index))
        return out
    if isinstance(items, (str, _JsSet, _JsMap, _JS_ITER_TYPES)) or type(items) is list:
        for index, value in enumerate(items):
            out.append(value if map_fn is _JS_UNDEFINED else map_fn(value, index))
        return out
    if isinstance(items, (bool, int, float, _JsBigInt)):
        return out
    if not isinstance(items, dict):
        raise TypeError(f"crabpot: Array.from of a {type(items).__name__} is outside the subset")
    length = _js_to_integer(_js_get(items, "length"))
    length = int(min(max(length, 0), 2**53 - 1))
    if length > 2**32 - 1:
        raise _JsRangeError("Invalid array length")
    for index in range(length):
        value = _js_get(items, str(index))
        out.append(value if map_fn is _JS_UNDEFINED else map_fn(value, index))
    return out


def _js_from_char_code(*codes):
    """`String.fromCharCode(...codes)`: ToUint16 of each (ToNumber; NaN and the infinities are 0,
    a fraction truncates, the rest modulo 2**16), one UTF-16 code unit each, so a lone surrogate
    stays one and a lead followed by a trail is one astral character."""
    units = []
    for code in codes:
        if type(code) is int and 0 <= code <= 0xFFFF:
            units.append(chr(code))
            continue
        number = _js_number_arg(code)
        if number != number or number in (_js_math.inf, -_js_math.inf):
            units.append("\x00")
        else:
            units.append(chr(int(number) & 0xFFFF))
    return _js_from_units("".join(units))


def _js_number_is_safe_integer(value):
    """`Number.isSafeInteger`: a number that is an integer of magnitude at most 2**53 - 1."""
    if type(value) is int:
        return -9007199254740991 <= value <= 9007199254740991
    if not _js_is_number(value):
        return False
    value = _js_num(value)
    if isinstance(value, int):
        return -9007199254740991 <= value <= 9007199254740991
    return (
        _js_math.isfinite(value) and value.is_integer() and abs(value) <= 9007199254740991.0
    )


def _js_object_is(left, right):
    """`Object.is` (SameValue): `===`, except that NaN is itself and -0 is not 0."""
    if _js_is_number(left) and _js_is_number(right):
        a = _js_num(left)
        b = _js_num(right)
        if a != a:
            return b != b
        if a == 0 and b == 0:
            return _js_math.copysign(1.0, a) == _js_math.copysign(1.0, b)
        return a == b
    return _js_strict_eq(left, right)


# J103-U6 (B3): deterministic builtin methods.


def _js_own_method_call(receiver, key, args):
    """J105-TF1: `receiver.key(...args)` where `receiver` is not the builtin's own kind: a function
    held under `key` is called with the arguments and its answer passed through, as Node calls it;
    anything else (Node's `... is not a function`, worded by the source text) is outside the
    subset."""
    fn = _js_call_member(receiver, key, key)
    if _js_typeof(fn) != "function" or getattr(fn, "__name__", "") == "not_callable":
        raise _js_outside(key, receiver)
    return fn(*args)


def _js_other_receiver(receiver, key, args):
    """J105-TF1X (m1): `receiver.key(...args)` for a builtin row's receiver of no kind the row
    knows (`split`, `includes`): Node's TypeError for a nullish one, else its own `key` called
    (`_js_own_method_call`, as `concat` and `shift` do). A typed array or buffer view stays
    outside the subset (its `includes` is job BY's row)."""
    if isinstance(receiver, _JsViewBase):
        raise _js_outside(key, receiver)
    return _js_own_method_call(receiver, key, args)


def _js_m_matchAll(receiver, pattern):
    """`s.matchAll(re)`, `re` a `g` regex literal: every match array (`exec`'s, with `index` and
    `input`), over the UTF-16 code units. The next search starts where the last match ended, one
    unit further after an empty one (`AdvanceStringIndex`); Python's `finditer` may instead take a
    longer match at the empty match's own position. A regex without `g` throws, as in JS."""
    text = _js_string_receiver("matchAll", receiver)
    if isinstance(pattern, _JsRegExp):
        return _js_regexp_each(pattern, text)
    if isinstance(pattern, str) or pattern is _JS_UNDEFINED:
        # DR-TX1F1: a string (or any primitive) is made a `g` RegExp, `new RegExp(x, "g")`.
        return _js_helper("_js_regexp_each")(_js_regexp_new(pattern, "g"), text)
    return _js_helper("_js_member_by")("matchAll", text, pattern)


def _js_m_replaceAll(receiver, pattern, replacement):
    """`s.replaceAll(search, replacement)`: a string search finds every occurrence of its UTF-16
    units, left to right, never overlapping (an empty search is every position, both ends
    included); a regex search must have `g` (a TypeError otherwise). The replacement is a function
    or text with `$` patterns, as for `.replace` (DR-TX1)."""
    text = _js_string_receiver("replaceAll", receiver)
    if isinstance(pattern, _JsRegExp) and "g" not in pattern.program.flags:
        raise _JsTypeError("String.prototype.replaceAll called with a non-global RegExp argument")
    if isinstance(pattern, _JsRegExp):
        return _js_regexp_replace(pattern, text, replacement)
    if type(pattern) is not str and type(pattern) is not int and not _js_is_primitive(pattern):
        return _js_helper("_js_member_by")("replaceAll", text, pattern, replacement)
    needle = _js_code_units(_js_str(pattern))
    plan = _js_replacement_plan(replacement, 0, False)
    units = _js_code_units(text)
    if plan[0] == "lit":
        return _js_from_units(units.replace(needle, plan[1]))
    hits = []
    step = max(1, len(needle))
    at = units.find(needle)
    while at != -1:
        hits.append((at, at + len(needle), [], None))
        at = units.find(needle, at + step)
    return _js_replace_build(text, units, hits, plan)


def _js_now():
    """`Date.now()`: whole milliseconds since the epoch, the realtime clock floored."""
    return _js_time.time_ns() // 1_000_000


def _js_sleep_ms(ms):
    """`Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, ms)`: nothing ever notifies a
    fresh buffer, so the call blocks for `ms` milliseconds (ToNumber; NaN is forever, a negative
    count no time) and answers `"timed-out"`."""
    wait = _js_to_number(_js_to_primitive(ms))
    if wait != wait or wait == _js_math.inf:
        raise TypeError("crabpot: an Atomics.wait that never times out is outside the subset")
    if wait > 0:
        _js_time.sleep(wait / 1000)
    return "timed-out"


def _js_civil(days):
    """(year, month, day) of a day count since 1970-01-01, proleptic Gregorian, any year."""
    z = days + 719468
    era = z // 146097
    doe = z - era * 146097
    yoe = (doe - doe // 1460 + doe // 36524 - doe // 146096) // 365
    year = yoe + era * 400
    doy = doe - (365 * yoe + yoe // 4 - yoe // 100)
    mp = (5 * doy + 2) // 153
    day = doy - (153 * mp + 2) // 5 + 1
    month = mp + 3 if mp < 10 else mp - 9
    return year + (month <= 2), month, day


def _js_is_date(value) -> bool:
    """ADLC B3 (#27): `value instanceof Date`. J105-DT1: a Date is `_date`'s `_JsDate` (a
    `_JsTimeBase`); `fromJs` lifts no host value to one. `value` is evaluated by the call."""
    if _JS_PROXY_KINDS and type(value) in _JS_PROXY_KINDS:
        return _js_helper("_js_instanceof_builtin")(value, "Date")
    return isinstance(value, _JsTimeBase)


def _js_date_method(value, method):
    """ADLC B3 (#27): `value.getTime()` / `value.toISOString()` of a receiver that is not
    `new Date(...)`: J105-DT1: a Date's own method; any other receiver is outside the subset at
    run time (in JS whatever the receiver holds under that name)."""
    if isinstance(value, _JsTimeBase):
        return value._js_method(method)()
    raise TypeError(
        f"crabpot: .{method}() of {type(value).__name__} is outside the subset (a Date value)"
    )


def _js_time_clip(value):
    """The time value of `new Date(value)` as an int, toward zero (ToIntegerOrInfinity; -0 is +0), or
    None for an invalid Date: a value that is not finite or past 8.64e15 in magnitude."""
    if isinstance(value, bool) or value is None:
        # ToNumber(true) is 1; false and null are 0
        return 1 if value is True else 0
    if value is _JS_UNDEFINED:
        # ToNumber(undefined) is NaN
        return None
    if not isinstance(value, (int, float)):
        # J105-DT1: a string, a Date or another object is `new Date(value)`'s (`_date`).
        value = _js_module_getattr("_js_dt_new")(value)._js_time()
    # A NaN fails the comparison, an infinity is past the limit.
    return int(value) if abs(value) <= 8.64e15 else None


def _js_date_to_iso(value):
    """`new Date(value).toISOString()` for a number (a boolean or `null` read through ToNumber,
    `undefined` as NaN; a string, which `Date.parse` would read, is outside the subset): TimeClip
    (a value that is not finite or past 8.64e15 in magnitude is the RangeError `Invalid time
    value`), the time truncated toward zero, then `YYYY-MM-DDTHH:mm:ss.sssZ`, a year outside
    0..9999 spelled `+YYYYYY` / `-YYYYYY`."""
    ms = _js_time_clip(value)
    if ms is None:
        raise _JsRangeError("Invalid time value")
    days, rest = divmod(ms, 86_400_000)
    year, month, day = _js_civil(days)
    hours, rest = divmod(rest, 3_600_000)
    minutes, rest = divmod(rest, 60_000)
    seconds, millis = divmod(rest, 1000)
    if 0 <= year <= 9999:
        spelled = f"{year:04d}"
    else:
        spelled = ("-" if year < 0 else "+") + f"{abs(year):06d}"
    return f"{spelled}-{month:02d}-{day:02d}T{hours:02d}:{minutes:02d}:{seconds:02d}.{millis:03d}Z"


def _js_date_utc(value, part):
    """`new Date(value).getUTC<part>()` (J93-3) for a number (a boolean or `null` read through
    ToNumber, `undefined` as NaN; a string, which `Date.parse` would read, is outside the subset),
    `part` one of `FullYear`, `Month` (0-based), `Date`, `Hours`, `Minutes`, `Seconds` and (J94-4)
    `Milliseconds`. TimeClip
    as `_js_date_to_iso`'s: a value that is not finite or past 8.64e15 in magnitude is an invalid
    Date, whose every getter answers NaN (no RangeError: only `toISOString` throws); else the time
    truncated toward zero and split on UTC days by floor division, so a time before 1970 counts
    back from midnight, and the day is the proleptic Gregorian date `_js_civil` gives."""
    ms = _js_time_clip(value)
    if ms is None:
        return _JS_NAN
    days, rest = divmod(ms, 86_400_000)
    if part == "FullYear":
        return _js_civil(days)[0]
    if part == "Month":
        return _js_civil(days)[1] - 1
    if part == "Date":
        return _js_civil(days)[2]
    if part == "Hours":
        return rest // 3_600_000
    if part == "Minutes":
        return rest // 60_000 % 60
    if part == "Seconds":
        return rest // 1000 % 60
    if part == "Milliseconds":
        # J94-4: the millisecond of the second, 0-999 before 1970 too
        return rest % 1000
    raise TypeError("crabpot: Date.prototype.getUTC" + str(part) + " is outside the subset")


def _js_object_assign(target=_JS_UNDEFINED, *sources):
    # `Object.assign(target, ...sources)` onto a class instance (an Error), a plain object or
    # (J105-PMX) a function: each source's own enumerable properties [[Set]] in key order (a
    # function's are its expandos); `null`/`undefined` sources skipped.
    if target is None or target is _JS_UNDEFINED:
        raise _JsTypeError("Cannot convert undefined or null to object")
    if not isinstance(target, (_JS_OBJECT_CLASS, dict)) and not _js_is_fn(target):
        raise TypeError("crabpot: Object.assign onto anything but an object is outside the subset")
    for source in sources:
        if source is None or source is _JS_UNDEFINED:
            continue
        if isinstance(source, _JsProxyBase) or (
            (type(source) is _JsObj or isinstance(source, _JS_OBJECT_CLASS)) and source._js_side is not None
        ):
            # J105-RF1 (3.2, o07): [[Get]] then [[Set]], key by key, symbols too.
            _js_ob_assign_from(target, source)
            continue
        if _js_is_fn(source) or type(source) is _JsBound:
            # J105-PMX: a function's own enumerable properties are its expandos (6.7).
            if source in _JS_FN_PROPS:
                _js_ob_assign_from(target, _JS_FN_PROPS.get(source), source)
            continue
        for key in _js_own_property_names(source):
            if type(source) is dict:
                if key in source:
                    _js_put(target, key, source[key])
            elif isinstance(source, type) or _js_object_has_own(source, key):
                _js_put(target, key, _js_get(source, key))
    return target


def _js_constructor_of(value):
    # J105-PMX: moved (the core limit)
    _js_submodule("_object")
    return _js_ob_constructor_of(value)


def _js_constructor_name(value):
    """`value.constructor.name`: the constructor's JS name (a plain object's is `Object`, an
    array's `Array`, a compiled class's or a built-in Error's its JS name, a Python exception a
    hand-written caller passed its Python class name); an own `constructor` property is read for
    its `name`."""
    if value is None or value is _JS_UNDEFINED:
        raise _js_outside("constructor", value)
    if type(value) is dict and "constructor" in value:
        return _js_get(value["constructor"], "name")
    if type(value) is _JsObj and (value._js_proto is not _JS_OBJECT_PROTOTYPE or _js_object_has_own(value, "constructor")):
        return _js_get(_js_get(value, "constructor"), "name")
    if isinstance(value, _JsNullProto) or (type(value) is _JsObj and value._js_proto is None):
        # J105-RF2 (5.4): its `constructor` is an own property or `undefined`.
        return _js_get(_js_constructor_of(value), "name")
    if isinstance(value, _JS_OBJECT_CLASS):
        return type(value)._js_name
    if isinstance(value, bool):
        return "Boolean"
    if isinstance(value, (int, float)):
        return "Number"
    if isinstance(value, str):
        return "String"
    if isinstance(value, list):
        return "Array"
    if isinstance(value, dict):
        return "Object"
    if isinstance(value, _JsMap):
        return "Map"
    if isinstance(value, _JsSet):
        return "Set"
    if isinstance(value, BaseException):
        return type(value).__name__
    if getattr(type(value), "_js_unwrap", None) is not None:
        # J105-RFX (merge of FM #91): a wrapper (J105-RF2 5.6) names its primitive's constructor.
        return _js_constructor_name(value._js_unwrap())
    if value is _JS_OBJECT_PROTOTYPE:
        return "Object"
    kind = _js_is_async_fn(value)
    if kind:
        # J105-AS2: an async function's constructor is `AsyncFunction` (J105-ASX: an async
        # generator function's `AsyncGeneratorFunction`).
        return kind
    if isinstance(value, _JsViewBase) and _js_b_hasattr(type(value), "_js_ctor_name"):
        # J105-AS2: a Timeout's / Immediate's class.
        return type(value)._js_ctor_name
    # J105-FM4: a Date, a RegExp, binary data: its builtin's name.
    kind = _js_builtin_kind(value)
    if kind is not None:
        return kind
    if type(value).__name__ == "_JsBinBuffer":
        return "Buffer"
    if _js_typeof(value) == "function":
        # J105-FMX, J105-EV
        return _js_helper("_js_code_ctor")(value)._js_label
    raise TypeError(f"crabpot: the constructor of {type(value).__name__} is outside the subset")


def _js_is_async_fn(value):
    # J105-AS2: `"AsyncFunction"` when `value` is an async function of package mode: the
    # function answering the promise that the compiler writes in front of an async body
    # (`return _js_async(...)`; the `_js` names are the compiler's own, so no source function reads
    # them), or a method value of one; `"AsyncGeneratorFunction"` for an async generator function
    # (`return _js_p_agen(...)`, J105-ASX); else None.
    if type(value) is _JsMethodValue:
        value = value._js_fn
    code = value.__code__ if type(value) is _JS_FN else _js_code(value)
    if code is None:
        return None
    names = code.co_names
    if "_js_async" in names or "_js_async_sync" in names:
        return "AsyncFunction"
    # J105-ASX: the function the compiler writes in front of an async generator body.
    if "_js_p_agen" in names:
        return "AsyncGeneratorFunction"
    return None


def _js_json_gap(space):
    if isinstance(space, bool) or space is None or space is _JS_UNDEFINED:
        return ""
    if isinstance(space, (int, float)):
        count = min(10, int(_js_to_integer(space)))
        return " " * count if count >= 1 else ""
    if isinstance(space, str):
        return _js_from_units(_js_code_units(space)[:10])
    raise TypeError("crabpot: a JSON.stringify space of that type is outside the subset")


def _js_json_full(value, replacer, gap):
    # SerializeJSONProperty over the whole value with a function `replacer` and a `gap`, both as
    # ECMA-262 25.5.2.2 orders them (the replacer sees the root under the key `""`). A cycle is the
    # TypeError JS throws; nesting past Python's recursion limit is outside the subset.
    stack = []
    # J105-OC4: a function that never reads `this` is called straight; any other gets its holder.
    raw = _js_code(replacer) and not _js_takes_this(replacer) and _js_loosen(replacer, 2)

    def prop(holder_value, key, indent):
        value = holder_value
        if isinstance(value, _JsTimeBase):
            # J105-DTX (DTR m2): a Date's `toJSON` first (its ISO text, or null when invalid),
            # before the replacer sees the value, as SerializeJSONProperty orders them.
            value = value._js_method("toJSON")(key)
        elif (method := _js_to_json_of(value)) is not None:
            # J105-FMX (M1): an object's own or class `toJSON`, the object its `this`.
            value = _js_call_this(method, value, (key,))
        if raw:
            value = raw(key, value)
        elif replacer is not None:
            value = _js_call_this(replacer, stack[-1] if stack else {"": holder_value}, (key, value))
        if value is None:
            return "null"
        if value is _JS_UNDEFINED or (callable(value) and not isinstance(value, _JS_OBJECT_CLASS)):
            return None
        if isinstance(value, bool):
            return "true" if value else "false"
        if isinstance(value, (int, float)):
            number = _js_num(value)
            if isinstance(number, float) and not _js_math.isfinite(number):
                return "null"
            return _js_num_str(number)
        if isinstance(value, str):
            return _js_json_quote(value)
        if isinstance(value, _JsBigInt):
            raise _JsTypeError("Do not know how to serialize a BigInt")
        if isinstance(value, (_JsMap, _JsSet, _JsWeakMap, _JsWeakSet, _JsWeakRef, _JsRegExp)):
            items = []
        elif isinstance(value, (list, dict, _JS_OBJECT_CLASS)):
            items = None
        else:
            raise TypeError(
                f"crabpot: JSON.stringify of {type(value).__name__} is outside the subset"
            )
        if any(entry is value for entry in stack):
            raise _JsTypeError("Converting circular structure to JSON")
        stack.append(value)
        inner = indent + gap
        if isinstance(value, list):
            parts = []
            for index, item in enumerate(value):
                part = prop(item, str(index), inner)
                parts.append("null" if part is None else part)
            open_, close = "[", "]"
        else:
            parts = []
            if items is None:
                # J105-RF1 (J105-OC4: a class instance's too): the enumerable own string keys, each read with [[Get]].
                live = not isinstance(value, dict) or type(value) is _JsObj and value._js_side is not None
                lookup = {} if live else {k if isinstance(k, str) else _js_str(k): k for k in value}
                for k in _js_own_property_names(value) if live else _js_own_keys(value):
                    part = prop(_js_get(value, k) if live else value[lookup[k]], k, inner)
                    if part is not None:
                        parts.append(_js_json_quote(k) + (": " if gap else ":") + part)
            open_, close = "{", "}"
        stack.pop()
        if not gap or not parts:
            return open_ + ",".join(parts) + close
        return open_ + "\n" + inner + (",\n" + inner).join(parts) + "\n" + indent + close

    try:
        return prop(value, "", "")
    except _js_b_RecursionError:
        raise TypeError(
            "crabpot: JSON.stringify nested deeper than the recursion limit is outside the subset"
        ) from None


def _js_json_stringify_with(value, replacer=_JS_UNDEFINED, space=_JS_UNDEFINED):
    """`JSON.stringify(value, replacer, space)`: `replacer` a function or `null`/`undefined` (an
    array of keys is outside the subset), `space` a count or a string, as JS reads them."""
    if replacer is None or replacer is _JS_UNDEFINED:
        replacer = None
    elif not callable(replacer) or isinstance(replacer, (list, dict, _JS_OBJECT_CLASS)):
        raise TypeError(
            "crabpot: a JSON.stringify replacer that is not a function is outside the subset"
        )
    gap = _js_json_gap(space)
    if replacer is None and not gap:
        return _js_json_stringify(value)
    text = _js_json_full(value, replacer, gap)
    return _JS_UNDEFINED if text is None else text


_JS_JSON_HALF: _Final = _js_re.compile(r"\\u[dD]")
_JS_JSON_WS: _Final = _js_re.compile(r"[ \t\n\r]*")
_JS_JSON_DECODER: _Final = _js_jsonlib.JSONDecoder(
    parse_int=_js_json_int,
    parse_float=_js_json_number,
    parse_constant=_js_json_reject_constant,
)
_JS_JSON_DECODER_INTS: _Final = _js_jsonlib.JSONDecoder(
    parse_int=int,
    parse_float=_js_json_number,
    parse_constant=_js_json_reject_constant,
)
# The digits of the UTF-8 bytes as `0` (a multi-byte character's bytes are all >= 0x80, never
# an ASCII digit), so a run of 16 digits in the text is 16 zero bytes in a row.
_JS_DIGITS_TO_ZERO: _Final = bytes.maketrans(b"123456789", b"000000000")
_JS_SIXTEEN_ZEROS: _Final = b"0" * 16
# J91-3 (#341): `_js_json_ints_exact` over the UTF-8 bytes (was `-0(?![.eE0-9])` over the `str`).
_JS_JSON_NEG_ZERO_BYTES: _Final = _js_re.compile(rb"-0(?![.eE0-9])")
_JS_JSON_RUN_PROBE: _Final = bytes(
    0x30 if 0x30 <= b <= 0x39 else 0x61 if b in b"[,:- \t\n\r" else 0x62 for b in range(256)
)
_JS_JSON_RUN_AFTER_TOKEN: _Final = b"a" + b"0" * 16
_JS_ZERO_RUN: _Final = _js_re.compile(b"0+")
_JS_JSON_NUMBER: _Final = _js_re.compile(r"-?(?:0|[1-9][0-9]*)(\.[0-9]+)?([eE][-+]?[0-9]+)?")


def _js_json_parse_deep(text):
    """`JSON.parse` for a text nested past CPython's recursion limit: the same grammar, strings
    read by `json.decoder.scanstring` (the decoder's own, so escapes, surrogates and control
    characters are refused or kept exactly as `json.loads` does), with an explicit stack in place
    of recursion. V8's parser is iterative, so such a text is a value in JS too."""
    scan = _js_jsonlib.decoder.scanstring
    ws = _JS_JSON_WS.match
    number = _JS_JSON_NUMBER.match
    n = len(text)

    def fail(at):
        raise _JsJsonParseError(f"Expecting value: char {at}")

    # Each frame: [container, pending key or None]
    stack = []
    i = ws(text, 0).end()
    while True:
        if i >= n:
            fail(i)
        ch = text[i]
        # 1. read one value (or open a container)
        if ch == "{":
            i = ws(text, i + 1).end()
            if i < n and text[i] == "}":
                value = {}
                i += 1
            else:
                if i >= n or text[i] != '"':
                    fail(i)
                key, i = scan(text, i + 1, True)
                i = ws(text, i).end()
                if i >= n or text[i] != ":":
                    fail(i)
                i = ws(text, i + 1).end()
                stack.append([{}, key])
                continue
        elif ch == "[":
            i = ws(text, i + 1).end()
            if i < n and text[i] == "]":
                value = []
                i += 1
            else:
                stack.append([[], None])
                continue
        elif ch == '"':
            value, i = scan(text, i + 1, True)
        elif ch == "n" and text.startswith("null", i):
            value, i = None, i + 4
        elif ch == "t" and text.startswith("true", i):
            value, i = True, i + 4
        elif ch == "f" and text.startswith("false", i):
            value, i = False, i + 5
        else:
            m = number(text, i)
            if m is None:
                fail(i)
            value, i = _js_json_number(m.group()), m.end()
        # 2. hand it to the open container, closing every container that ends here
        while True:
            if not stack:
                i = ws(text, i).end()
                if i != n:
                    raise _JsJsonParseError(f"Extra data: char {i}")
                return value
            frame = stack[-1]
            container = frame[0]
            if isinstance(container, list):
                container.append(value)
            else:
                container[frame[1]] = value
            i = ws(text, i).end()
            if i < n and text[i] == ",":
                i = ws(text, i + 1).end()
                if isinstance(container, dict):
                    if i >= n or text[i] != '"':
                        fail(i)
                    key, i = scan(text, i + 1, True)
                    i = ws(text, i).end()
                    if i >= n or text[i] != ":":
                        fail(i)
                    i = ws(text, i + 1).end()
                    frame[1] = key
                break
            closer = "]" if isinstance(container, list) else "}"
            if i < n and text[i] == closer:
                i += 1
                stack.pop()
                value = container
                continue
            fail(i)


# ---------------------------------------------------------------- J89-2 (#316 G3): usage, retrieval


def _js_inc(value):
    """`x++` / `++x` as a statement: ToNumeric(x) + 1 (a string `"1"` becomes 2, never `"11"`)."""
    value = _js_to_numeric(value)
    if isinstance(value, _JsBigInt):
        return _JsBigInt(value.value + 1)
    return _js_num(value + 1)


def _js_dec(value):
    """`x--` / `--x` as a statement: ToNumeric(x) - 1."""
    value = _js_to_numeric(value)
    if isinstance(value, _JsBigInt):
        return _JsBigInt(value.value - 1)
    return _js_num(value - 1)


def _js_prop_update(obj, key, delta, prefix):
    """ADLC B3 (#27): `o.k++` / `o.k--` / `++o.k` / `--o.k` as a value: the old value read once,
    ToNumeric'd, plus `delta` (1 or -1), written back with `_js_put`; the answer is the new
    value when `prefix`, else the old one as a number (`"5"` answers 5)."""
    old = _js_to_numeric(_js_get(obj, key))
    if isinstance(old, _JsBigInt):
        new = _JsBigInt(old.value + delta)
    else:
        old = _js_num(old)
        new = _js_num(old + delta)
    _js_put(obj, key, new)
    return new if prefix else old


def _js_array_filled(length, value):
    """ADLC B3 (#27): `new Array(n).fill(v)`: a number `n` is an array length (a whole number in
    [0, 2**32 - 1], else Node's RangeError) and gives `n` copies of `v`; any other `n` is the
    one-element array `[n]`, filled: `[v]`."""
    if _js_is_number(length):
        if not (length == length and float(length).is_integer() and 0 <= length <= 4294967295):
            raise _JsRangeError("Invalid array length")
        return [value] * int(length)
    return [value]


@_mypyc_attr(native_class=False)
class _JsHoleyArray(list):
    """ADLC B3 (#27): what `new Array(n)` makes: `n` slots, each a hole until written. A hole's
    slot holds `_JS_UNDEFINED`, so whatever reads it as JS reads a hole (an index, a for-of, a
    spread, `join`, JSON) answers as JS does. `_js_holes` counts the holes left and `_js_hole_at`
    marks them (1: a hole). What tells a hole from `undefined` (forEach, map, filter, reduce,
    some, every, indexOf, sort, slice, reverse, splice, ...) raises outside the subset while any
    hole is left; `Object.keys`, `in` and `Object.hasOwn` leave a hole out, as JS does. With none
    left it is an array like any other. Only `_js_put` writes a slot (the generated code's own
    writes test `type(xs) is list`); only growing it (`_js_xp_grow`) makes a hole."""

    __slots__ = ("_js_holes", "_js_hole_at")


_JS_HOLEY_CLASS: type = _JsHoleyArray

# ADLC B3 (#27): the `_js_array` methods that answer the same for a hole as for `undefined`
# (`push` appends past every hole; J105-VR3: `fill` writes over one, through `_js_put`).
_JS_HOLE_BLIND: _Final = frozenset({"at", "push", "find", "findIndex", "join", "fill"})


def _js_array_holey(length):
    """ADLC B3 (#27): `new Array(n)` / `Array(n)`: a number `n` is an array length (a whole number
    in [0, 2**32 - 1], else Node's RangeError) and gives `n` holes; any other `n` is the
    one-element array `[n]`."""
    if type(length) is int and not length:
        out = _JsHoleyArray()
        out._js_holes = 0
        out._js_hole_at = _js_b_bytearray()
        return out
    if _js_is_number(length):
        if not (length == length and float(length).is_integer() and 0 <= length <= 4294967295):
            raise _JsRangeError("Invalid array length")
        n = int(length)
        if n > _JS_HOLE_GROWTH_MAX:
            raise TypeError(
                "crabpot: growing an array through its length past 2**24 elements is outside the subset"
            )
        out = _JsHoleyArray([_JS_UNDEFINED] * n)
        out._js_holes = n
        out._js_hole_at = _js_b_bytearray(b"\x01") * n
        return out
    return [length]


def _js_is_hole(obj, index):
    """ADLC B3 (#27): whether index `index` of the array `obj` is a hole."""
    if type(obj) is not _JS_HOLEY_CLASS or not obj._js_holes:
        return False
    marks = obj._js_hole_at
    return 0 <= index < len(marks) and index < len(obj) and marks[index] == 1


def _js_holes_outside(what):
    return TypeError(f"crabpot: {what} on an array with holes is outside the subset")


def _js_no_holes(what, value):
    """ADLC B3 (#27): refuses `value`, an array with a hole left, where a hole and `undefined`
    answer differently."""
    if type(value) is _JS_HOLEY_CLASS and value._js_holes:
        raise _js_holes_outside(what)


# ADLC B3 (#27), F1: Node throws a RangeError for a clone nested ~2385 levels deep (a plain object
# chain; arrays, Maps and Sets go deeper) with its default stack, ~1194 with a 500 KB one. The
# subset refuses past 1000 levels (a level is a container on the path from the root, the root
# being level 1), so it never answers where Node throws.
_JS_CLONE_DEPTH: _Final = 1000


def _js_structured_clone_fill(source, out):
    """ADLC B3 (#27), F2: `_js_structured_clone`'s filler for one container, a generator: it yields
    each child in V8's order (property / element order; a Map's key, then its value; a Set's
    items) and receives that child's copy back, once the child's own subtree is walked."""
    kind = type(source)
    if kind is _JsNullProto:
        kind = dict
    if kind is _JsObj:
        # J105-RF1: a promoted object clones as its enumerable own string keys (getters run).
        kind = dict
        if source._js_side is not None:
            source = {key: _js_get(source, key) for key in _js_own_property_names(source)}
    if kind is dict:
        # V8's own-key order (array indices ascending, then insertion order), as `Object.keys`
        # answers it (`_js_own_keys`); a key kept as it is in the copy.
        lookup = {key if isinstance(key, str) else _js_str(key): key for key in source}
        for name in _js_own_keys(source):
            key = lookup[name]
            out[key] = yield source[key]
    elif kind is _JsMap:
        for key, item in source:
            copied_key = yield key
            out.set(copied_key, (yield item))
    elif kind is _JsSet:
        for item in source:
            out.add((yield item))
    else:
        for item in source:
            out.append((yield item))
        if _JS_ARRAY_PROPS:
            for key, item in list(_js_xp_props(source).items()):
                _js_put(out, key, (yield item))


def _js_structured_clone(value):
    """ADLC B3 (#27), R2.22 (owner ruling 2026-12-18): `structuredClone(value)` over the subset's
    values: a primitive is itself; a plain object (`dict`), an array (`list`, holes kept), a `Map`
    and a `Set` are copied deeply, each source container copied once, so cycles and shared
    references keep their shape. The copy is never frozen, as Node's is not. A class instance, a
    function, or any other value (a WeakMap, an Error) is refused at run time (JS would throw a
    DataCloneError for a function and drop an instance's prototype).

    Iterative, and in V8's own order: a pre-order, depth-first walk, a new container entered
    before its next sibling (an explicit stack of fillers). The nesting depth is the stack's depth
    at that moment, so a shared container met again (a memo hit) never deepens the walk; past
    `_JS_CLONE_DEPTH` the clone is refused, as Node would throw a RangeError somewhere beyond."""
    memo = {}

    def visit(v):
        """`(copy, filler)`: a primitive or an already-seen container answers its copy and no
        filler; a new container its empty copy (memoised at once, so a cycle finds it) and the
        generator that fills it."""
        if v is None or v is _JS_UNDEFINED or isinstance(v, (bool, int, float, str, _JsBigInt)):
            return v, None
        done = memo.get(id(v))
        if done is not None:
            return done, None
        kind = type(v)
        if kind is _JsNullProto or kind is _JsObj:
            kind = dict
        if kind is _JsRegExp:
            # DR-T12F1: V8 clones source and flags; `lastIndex` starts at 0 in the copy.
            copy = _JsRegExp(v.program)
            memo[id(v)] = copy
            return copy, None
        if kind is dict:
            out = {}
        elif kind is list:
            out = []
        elif kind is _JS_HOLEY_CLASS:
            out = _JsHoleyArray()
            out._js_holes = v._js_holes
            out._js_hole_at = _js_b_bytearray(v._js_hole_at)
        elif kind is _JsMap:
            out = _JsMap()
        elif kind is _JsSet:
            out = _JsSet()
        else:
            if callable(v):
                what = _js_typeof(v)
            elif isinstance(v, _JS_OBJECT_CLASS):
                what = v._js_name
            else:
                what = type(v).__name__
            raise TypeError(f"crabpot: structuredClone of {what} is outside the subset")
        memo[id(v)] = out
        return out, _js_structured_clone_fill(v, out)

    result, filler = visit(value)
    stack = []
    send = None
    if filler is not None:
        stack.append((filler, result))
    while stack:
        filler, mine = stack[-1]
        try:
            child = filler.send(send)
        except _js_b_StopIteration:
            stack.pop()
            send = mine
            continue
        copy, inner = visit(child)
        if inner is None:
            send = copy
            continue
        stack.append((inner, copy))
        if len(stack) > _JS_CLONE_DEPTH:
            raise TypeError(
                f"crabpot: structuredClone nesting deeper than {_JS_CLONE_DEPTH} levels"
                " is outside the subset"
            )
        send = None
    return result


def _js_put_holey(obj, key, value):
    """ADLC B3 (#27): `xs[i] = value` on an array `new Array(n)` made: as `_js_put` writes a list
    (an index within it or exactly its length), the slot no longer a hole; J105-G1CXb: one past the end leaves
    holes before it."""
    if key == "length" and type(key) is str:
        _js_set_length(obj, value)
        return
    index = _js_index_key(key)
    if index is None or _js_str(index) != _js_str(key) or not -1 < index < 2**32 - 1:
        _js_submodule("_rare")
        _js_xp_put(obj, key, value)
        return
    if index < len(obj):
        obj[index] = value
        marks = obj._js_hole_at
        if obj._js_holes and index < len(marks) and marks[index] == 1:
            marks[index] = 0
            obj._js_holes -= 1
        return
    if index > len(obj):
        _js_submodule("_rare")
        _js_xp_grow(obj, index)
    obj.append(value)


def _js_update_at(obj, key, delta, prefix):
    """ADLC B3 (#27): `o[k]++` / `++o[k]` / `o[k]--` / `--o[k]`: the element read once and
    ToNumeric once, the number plus `delta` put back (`_js_put`), and the expression's value: the
    new number (prefix) or the old one (postfix)."""
    old = _js_to_numeric(_js_get(obj, key))
    if isinstance(old, _JsBigInt):
        new = _JsBigInt(old.value + delta)
    else:
        new = _js_num(old + delta)
    _js_put(obj, key, new)
    return new if prefix else old


def _js_m_charCodeAt(receiver, position=_JS_UNDEFINED):
    """`s.charCodeAt(i)`: the UTF-16 code unit at `i` (half of an astral character's pair), NaN
    outside the string; `i` is ToIntegerOrInfinity (missing or NaN is 0)."""
    # J90-P: a `str` and a plain int index, the path below without its type tests.
    if type(receiver) is str and type(position) is int:
        units = receiver if receiver.isascii() else _js_code_units(receiver)
        return ord(units[position]) if 0 <= position < len(units) else _js_math.nan
    text = _js_string_receiver("charCodeAt", receiver)
    if type(position) is int:
        index = position
    else:
        index = _js_to_integer(position)
    units = text if text.isascii() else _js_code_units(text)
    if 0 <= index < len(units):
        return ord(units[int(index)])
    return _js_math.nan


def _js_m_match(receiver, pattern):
    """`s.match(re)` for a `_JsRegExp`: `@@match` (`_js_regexp_matches`); a string is the source of one."""
    text = _js_string_receiver("match", receiver)
    if isinstance(pattern, _JsRegExp):
        return _js_regexp_matches(pattern, text)
    if isinstance(pattern, str) or pattern is _JS_UNDEFINED:
        return _js_helper("_js_regexp_matches")(_js_regexp_new(pattern), text)
    return _js_helper("_js_member_by")("match", text, pattern)


# Wide enough for every double times 10**100 exactly (a double's decimal expansion has at most 767
# significant digits), so `scaleb` rounds nothing.
_JS_EXACT: _Final = _js_decimal.Context(prec=1200, Emax=2000, Emin=-2000)


def _js_m_toFixed(receiver, *args):
    """`x.toFixed(f)` (Number.prototype.toFixed): the integer `n` nearest to `x * 10**f` on the
    EXACT binary value of `x`, the LARGER of two on a tie (so a tie rounds away from zero, where
    Python's `format(x, '.9f')` rounds it to even), written with `f` fraction digits; `-0` is
    `"0"`, NaN and the infinities are their `String()`, and from 1e21 the number's `String()`."""
    if isinstance(receiver, bool) or not isinstance(receiver, (int, float)):
        # J105-BIX (m1): a receiver that is not a number calls its own `toFixed`, as Node does;
        # none (a BigInt, a string) is Node's `<source text> is not a function`, which the
        # runtime cannot word, so it is outside the subset.
        return _js_own_method_call(receiver, "toFixed", args)
    f = _js_to_integer(args[0] if args else _JS_UNDEFINED)
    if f in (_js_math.inf, -_js_math.inf) or not 0 <= f <= 100:
        raise _JsRangeError("toFixed() digits argument must be between 0 and 100")
    x = _js_num(receiver)
    if x != x or x in (_js_math.inf, -_js_math.inf):
        return _js_str(x)
    sign = ""
    if x < 0:
        sign, x = "-", -x
    if x >= 1e21:
        return sign + _js_str(x)
    exact = _js_decimal.Decimal(x).scaleb(int(f), _JS_EXACT)
    n = int(exact.to_integral_value(_js_decimal.ROUND_HALF_UP, _JS_EXACT))
    m = str(n)
    if f != 0:
        k = len(m)
        if k <= f:
            m = "0" * (int(f) + 1 - k) + m
            k = int(f) + 1
        m = m[: k - int(f)] + "." + m[k - int(f) :]
    return sign + m


def _js_buffer_index_of(buffer, search, offset):
    """`buf.indexOf(value, byteOffset)` for a number `value` (lib/buffer.js `bidirectionalIndexOf`
    and node_buffer.cc `IndexOfNumber`): the byte `value >>> 0` truncated to eight bits; the
    offset is ToNumber, NaN (or missing) is 0, a negative one counts from the end (clamped to 0),
    and a fraction truncates toward zero. J94-5: a NON-EMPTY Buffer `value` (node_buffer.cc
    `IndexOfBuffer`, the same offset rule) is the first index at or after the offset where its
    bytes start; an empty one is outside the subset.

    J94-5P: a non-empty `bytes` needle or a byte number 0..255, with no offset or a whole offset
    >= 0, is answered at once: every step below leaves those as they are (the byte is its own
    `% 256`, the offset its own ToNumber and ToIntegerOrInfinity)."""
    kind = type(search)
    if (kind is _js_b_bytes and search or kind is int and 0 <= search <= 255) and (
        offset is _JS_UNDEFINED or type(offset) is int and offset >= 0
    ):
        at = 0 if offset is _JS_UNDEFINED else offset
        if at >= len(buffer):
            return -1
        if type(buffer) is _js_b_bytes or type(buffer) is _js_b_bytearray:
            return buffer.find(search, at)
        return _js_b_bytes(buffer).find(search, at)
    if isinstance(search, _JS_BYTES):
        needle = _js_b_bytes(search)
        if not needle:
            raise TypeError("crabpot: Buffer.indexOf of an empty Buffer is outside the subset")
    elif isinstance(search, bool) or not isinstance(search, (int, float)):
        raise TypeError("crabpot: Buffer.indexOf of anything but a byte number is outside the subset")
    else:
        number = _js_to_number(_js_to_primitive(search))
        infinite = number in (_js_math.inf, -_js_math.inf)
        needle = 0 if number != number or infinite else int(number) % 256
    length = len(buffer)
    start = _js_to_number(_js_to_primitive(offset)) if offset is not _JS_UNDEFINED else 0
    if start != start:
        start = 0
    start = _js_to_integer(start)
    if start < 0:
        start = max(length + start, 0)
    if start >= length:
        return -1
    if isinstance(buffer, (_js_b_bytes, _js_b_bytearray)):
        return buffer.find(needle, int(start))
    return _js_b_bytes(buffer).find(needle, int(start))


def _js_buffer_last_index_of(buffer, search, offset):
    """`buf.lastIndexOf(value, byteOffset)` for a number `value` (J94-5; lib/buffer.js
    `bidirectionalIndexOf` and node_buffer.cc `IndexOfNumber` / `IndexOfOffset` searching back):
    the byte `value >>> 0` truncated to eight bits; the offset is ToNumber, NaN (or missing) the
    whole buffer, a fraction truncated toward zero, a negative one counted from the end (before
    the start: -1), one past the end the whole buffer; the last index at or before it holding the
    byte, else -1.

    J94-5P: a byte number 0..255 with no offset or a whole offset >= 0 is answered at once (the
    offset clamped to the last index, as below; nothing in an empty buffer)."""
    if (
        type(search) is int
        and 0 <= search <= 255
        and (offset is _JS_UNDEFINED or type(offset) is int and offset >= 0)
    ):
        size = len(buffer)
        if size == 0:
            return -1
        end = size if offset is _JS_UNDEFINED or offset >= size else offset + 1
        if type(buffer) is _js_b_bytes or type(buffer) is _js_b_bytearray:
            return buffer.rfind(search, 0, end)
        return _js_b_bytes(buffer).rfind(search, 0, end)
    if isinstance(search, bool) or not isinstance(search, (int, float)):
        raise TypeError(
            "crabpot: Buffer.lastIndexOf of anything but a byte number is outside the subset"
        )
    number = _js_to_number(_js_to_primitive(search))
    byte = 0 if number != number or number in (_js_math.inf, -_js_math.inf) else int(number) % 256
    length = len(buffer)
    start = _js_to_number(_js_to_primitive(offset)) if offset is not _JS_UNDEFINED else length
    if start != start:
        start = length
    start = _js_to_integer(start)
    if start < 0:
        if start + length < 0:
            return -1
        start = length + start
    elif start + 1 > length:
        start = length - 1
    if start < 0 or length == 0:
        return -1
    if isinstance(buffer, (_js_b_bytes, _js_b_bytearray)):
        return buffer.rfind(byte, 0, int(start) + 1)
    return _js_b_bytes(buffer).rfind(byte, 0, int(start) + 1)


# ---------------------------------------------------------------- J89-3 (#316 G3): numeric lowering
#
# A `Float64Array` is a Python `list` whose every element is a `float` (SUBSET.md, *Typed arrays*):
# the compiler admits one only as a `const`'s initializer and only indexed, written by index or
# measured (`.length`), so nothing but these helpers and the proven fast lowerings ever touch it,
# and every write stores a `float`.

# The longest Float64Array a Python list is built for (Node allocates far longer ones lazily).
_JS_F64_MAX: _Final = 2**26
_JS_FLOAT_KINDS: _Final = frozenset({float})
_JS_NUMBER_KINDS: _Final = frozenset({float, int})
_JS_INT_KINDS: _Final = frozenset({int})


def _js_f64_new(length):
    """`new Float64Array(length)` for a primitive `length`: ToIndex (ToNumber, a fraction truncated
    toward zero, NaN as 0); a negative length, or one past 2**53 - 1, is the RangeError Node throws,
    naming the value as given. Every element is the float 0.0. An object argument (Node copies its
    elements) is outside the subset."""
    original = length
    if not _js_is_number(length):
        if not (length is None or length is _JS_UNDEFINED or isinstance(length, (bool, str, _JsBigInt))):
            raise TypeError(
                "crabpot: new Float64Array of anything but a length is outside the subset"
            )
        length = _js_to_number(length)
    length = _js_num(length)
    if length != length:
        count = 0
    elif length in (_js_math.inf, -_js_math.inf):
        count = -1
    else:
        count = int(length)
    if count < 0 or count > 2**53 - 1:
        raise _JsRangeError("Invalid typed array length: " + _js_str(original))
    if count > _JS_F64_MAX:
        raise TypeError("crabpot: a Float64Array longer than 2**26 elements is outside the subset")
    return [0.0] * count


def _js_f64_index(array, key):
    """The element index `array[key]` names (a number, or a string that is a canonical numeric
    string), or -1 when that numeric key is not a valid integer index (out of range, a fraction,
    -0 spelled as the string `"-0"`, NaN, an infinity). Any other key would be an ordinary property
    of the typed array, which the subset does not have."""
    kind = type(key)
    if kind is int:
        return key if 0 <= key < len(array) else -1
    if kind is float:
        # `-0.0` is the key "0" (ToPropertyKey), so it names element 0.
        if key.is_integer() and 0 <= key < len(array):
            return int(key)
        return -1
    if kind is str:
        if key == "-0":
            return -1
        number = _js_to_number(key)
        if _js_num_str(number) == key:
            return _js_f64_index(array, number)
    # a subclass of int or float, or an int past 2**53
    if _js_is_number(key):
        return _js_f64_index(array, float(_js_num(key)))
    raise TypeError("crabpot: a Float64Array key that is not a number is outside the subset")


def _js_ta_get(array, key):
    """`array[key]` on a Float64Array: the element, or `undefined` for a numeric key that is not a
    valid index."""
    if type(key) is int:
        return array[key] if 0 <= key < len(array) else _JS_UNDEFINED
    at = _js_f64_index(array, key)
    return array[at] if at >= 0 else _JS_UNDEFINED


def _js_to_f64(value):
    """What a Float64Array stores for `value`: ToNumber (a BigInt is the TypeError Node throws), as
    a float."""
    if type(value) is float:
        return value
    return float(_js_math_arg(value))


def _js_ta_put(array, key, value):
    """`array[key] = value` on a Float64Array: the value is converted first (ToNumber), then stored
    as a float at a valid index; a numeric key that is not one stores nothing."""
    number = _js_to_f64(value)
    if type(key) is int:
        if 0 <= key < len(array):
            array[key] = number
        return
    at = _js_f64_index(array, key)
    if at >= 0:
        array[at] = number


def _js_doubles(items, start, stop):
    """The guard of a counted loop that reads `items[i]` for `start <= i < stop` (the caller has
    checked `0 <= start` and `stop <= len(items)`): every element read is a float or an int a
    double holds exactly, so each read is a proven number."""
    part = items if start == 0 and stop == len(items) else items[start:stop]
    kinds = frozenset(_js_b_map(type, part))
    if kinds <= _JS_FLOAT_KINDS:
        return True
    if not kinds <= _JS_NUMBER_KINDS:
        return False
    if kinds == _JS_INT_KINDS:
        return _JS_SAFE_MIN <= min(part) and max(part) <= _JS_SAFE_MAX
    return all(_JS_SAFE_MIN <= v <= _JS_SAFE_MAX for v in part if type(v) is int)


# J89-3: V8's Array.prototype.sort (`third_party/v8/builtins/array-sort.tq`, a port of CPython's
# listsort as it was before 3.11), step for step: the comparator is called on the same pairs in the
# same order, so an inconsistent comparator (one a NaN makes so) leaves the order V8 leaves.
# CPython's own `list.sort` is TimSort too, but since 3.11 merges runs by another rule
# (powersort), and V8 insertion-sorts a short array without looking for a run first: on an
# inconsistent comparator the two orders differ (J89-3 measured 561 of 30,000 seeded sorts against
# Node; this port, 0, with the same number of comparator calls in every one).
_JS_V8_MIN_GALLOP: _Final = 7


def _js_v8_timsort(items, cmp, short):
    n = len(items)
    if n < 2:
        return items
    # work array, sorted in place
    a = items
    # Node v26.13.0 (V8) sorts seven or fewer elements by binary insertion alone, without
    # looking for a run first (measured: the comparator calls it makes); `toSorted` does not (`short` 0).
    if n <= short:
        _js_v8_binary_insertion(a, cmp, 0, 1, n)
        return items
    st = {"min_gallop": _JS_V8_MIN_GALLOP}
    # [base, len]
    runs = []
    remaining = n
    low = 0
    minrun = _js_v8_min_run(n)
    while remaining:
        run = _js_v8_count_run(a, cmp, low, low + remaining)
        if run < minrun:
            forced = min(minrun, remaining)
            _js_v8_binary_insertion(a, cmp, low, low + run, low + forced)
            run = forced
        runs.append([low, run])
        _js_v8_merge_collapse(a, cmp, runs, st)
        low += run
        remaining -= run
    _js_v8_merge_force_collapse(a, cmp, runs, st)
    return items


def _js_v8_lt(cmp, x, y):
    return cmp(x, y) < 0


def _js_v8_min_run(n):
    r = 0
    while n >= 64:
        r |= n & 1
        n >>= 1
    return n + r


def _js_v8_binary_insertion(a, cmp, low, start, high):
    if start == low:
        start += 1
    while start < high:
        pivot = a[start]
        left, right = low, start
        while left < right:
            mid = left + ((right - left) >> 1)
            if _js_v8_lt(cmp, pivot, a[mid]):
                right = mid
            else:
                left = mid + 1
        a[left + 1 : start + 1] = a[left:start]
        a[left] = pivot
        start += 1


def _js_v8_count_run(a, cmp, low, high):
    lo = low + 1
    if lo == high:
        return 1
    run = 2
    descending = _js_v8_lt(cmp, a[lo], a[lo - 1])
    prev = a[lo]
    idx = lo + 1
    while idx < high:
        cur = a[idx]
        order_lt = _js_v8_lt(cmp, cur, prev)
        if descending:
            if not order_lt:
                break
        elif order_lt:
            break
        prev = cur
        run += 1
        idx += 1
    if descending:
        a[low : low + run] = a[low : low + run][::-1]
    return run


def _js_v8_merge_collapse(a, cmp, runs, st):
    while len(runs) > 1:
        n = len(runs) - 2
        if (n > 0 and runs[n - 1][1] <= runs[n][1] + runs[n + 1][1]) or (
            n > 1 and runs[n - 2][1] <= runs[n - 1][1] + runs[n][1]
        ):
            if runs[n - 1][1] < runs[n + 1][1]:
                n -= 1
            _js_v8_merge_at(a, cmp, runs, n, st)
        elif runs[n][1] <= runs[n + 1][1]:
            _js_v8_merge_at(a, cmp, runs, n, st)
        else:
            break


def _js_v8_merge_force_collapse(a, cmp, runs, st):
    while len(runs) > 1:
        n = len(runs) - 2
        if n > 0 and runs[n - 1][1] < runs[n + 1][1]:
            n -= 1
        _js_v8_merge_at(a, cmp, runs, n, st)


def _js_v8_merge_at(a, cmp, runs, i, st):
    base_a, len_a = runs[i]
    base_b, len_b = runs[i + 1]
    runs[i][1] = len_a + len_b
    del runs[i + 1]
    k = _js_v8_gallop_right(a, cmp, a[base_b], base_a, len_a, 0)
    base_a += k
    len_a -= k
    if len_a == 0:
        return
    len_b = _js_v8_gallop_left(a, cmp, a[base_a + len_a - 1], base_b, len_b, len_b - 1)
    if len_b == 0:
        return
    if len_a <= len_b:
        _js_v8_merge_low(a, cmp, base_a, len_a, base_b, len_b, st)
    else:
        _js_v8_merge_high(a, cmp, base_a, len_a, base_b, len_b, st)


def _js_v8_gallop_left(arr, cmp, key, base, length, hint):
    """The leftmost position in arr[base:base+length] where key belongs (a[k-1] < key <= a[k])."""
    last_ofs, ofs = 0, 1
    if _js_v8_lt(cmp, arr[base + hint], key):
        max_ofs = length - hint
        while ofs < max_ofs:
            if _js_v8_lt(cmp, arr[base + hint + ofs], key):
                last_ofs = ofs
                ofs = (ofs << 1) + 1
            else:
                break
        if ofs > max_ofs:
            ofs = max_ofs
        last_ofs += hint
        ofs += hint
    else:
        max_ofs = hint + 1
        while ofs < max_ofs:
            if _js_v8_lt(cmp, arr[base + hint - ofs], key):
                break
            last_ofs = ofs
            ofs = (ofs << 1) + 1
        if ofs > max_ofs:
            ofs = max_ofs
        last_ofs, ofs = hint - ofs, hint - last_ofs
    last_ofs += 1
    while last_ofs < ofs:
        m = last_ofs + ((ofs - last_ofs) >> 1)
        if _js_v8_lt(cmp, arr[base + m], key):
            last_ofs = m + 1
        else:
            ofs = m
    return ofs


def _js_v8_gallop_right(arr, cmp, key, base, length, hint):
    """The rightmost position where key belongs (a[k-1] <= key < a[k])."""
    last_ofs, ofs = 0, 1
    if _js_v8_lt(cmp, key, arr[base + hint]):
        max_ofs = hint + 1
        while ofs < max_ofs:
            if _js_v8_lt(cmp, key, arr[base + hint - ofs]):
                last_ofs = ofs
                ofs = (ofs << 1) + 1
            else:
                break
        if ofs > max_ofs:
            ofs = max_ofs
        last_ofs, ofs = hint - ofs, hint - last_ofs
    else:
        max_ofs = length - hint
        while ofs < max_ofs:
            if _js_v8_lt(cmp, key, arr[base + hint + ofs]):
                break
            last_ofs = ofs
            ofs = (ofs << 1) + 1
        if ofs > max_ofs:
            ofs = max_ofs
        last_ofs += hint
        ofs += hint
    last_ofs += 1
    while last_ofs < ofs:
        m = last_ofs + ((ofs - last_ofs) >> 1)
        if _js_v8_lt(cmp, key, arr[base + m]):
            ofs = m
        else:
            last_ofs = m + 1
    return ofs


def _js_v8_merge_low(a, cmp, base_a, len_a, base_b, len_b, st):
    temp = a[base_a : base_a + len_a]
    dest = base_a
    ct = 0
    cb = base_b
    a[dest] = a[cb]
    dest += 1
    cb += 1
    len_b -= 1
    if len_b == 0:
        a[dest : dest + len_a] = temp[ct : ct + len_a]
        return
    if len_a == 1:
        a[dest : dest + len_b] = a[cb : cb + len_b]
        a[dest + len_b] = temp[ct]
        return
    min_gallop = st["min_gallop"]
    while True:
        wins_a = wins_b = 0
        done = None
        while True:
            if _js_v8_lt(cmp, a[cb], temp[ct]):
                a[dest] = a[cb]
                dest += 1
                cb += 1
                wins_b += 1
                wins_a = 0
                len_b -= 1
                if len_b == 0:
                    done = "succeed"
                    break
                if wins_b >= min_gallop:
                    break
            else:
                a[dest] = temp[ct]
                dest += 1
                ct += 1
                wins_a += 1
                wins_b = 0
                len_a -= 1
                if len_a == 1:
                    done = "copyb"
                    break
                if wins_a >= min_gallop:
                    break
        if done is None:
            min_gallop += 1
            first = True
            while first or wins_a >= _JS_V8_MIN_GALLOP or wins_b >= _JS_V8_MIN_GALLOP:
                first = False
                min_gallop = max(1, min_gallop - 1)
                st["min_gallop"] = min_gallop
                wins_a = _js_v8_gallop_right(temp, cmp, a[cb], ct, len_a, 0)
                if wins_a > 0:
                    a[dest : dest + wins_a] = temp[ct : ct + wins_a]
                    dest += wins_a
                    ct += wins_a
                    len_a -= wins_a
                    if len_a == 1:
                        done = "copyb"
                        break
                    if len_a == 0:
                        done = "succeed"
                        break
                a[dest] = a[cb]
                dest += 1
                cb += 1
                len_b -= 1
                if len_b == 0:
                    done = "succeed"
                    break
                wins_b = _js_v8_gallop_left(a, cmp, temp[ct], cb, len_b, 0)
                if wins_b > 0:
                    a[dest : dest + wins_b] = a[cb : cb + wins_b]
                    dest += wins_b
                    cb += wins_b
                    len_b -= wins_b
                    if len_b == 0:
                        done = "succeed"
                        break
                a[dest] = temp[ct]
                dest += 1
                ct += 1
                len_a -= 1
                if len_a == 1:
                    done = "copyb"
                    break
            if done is None:
                min_gallop += 1
                st["min_gallop"] = min_gallop
                continue
        if done == "succeed":
            if len_a > 0:
                a[dest : dest + len_a] = temp[ct : ct + len_a]
        else:
            a[dest : dest + len_b] = a[cb : cb + len_b]
            a[dest + len_b] = temp[ct]
        return


def _js_v8_merge_high(a, cmp, base_a, len_a, base_b, len_b, st):
    temp = a[base_b : base_b + len_b]
    dest = base_b + len_b - 1
    ct = len_b - 1
    ca = base_a + len_a - 1
    a[dest] = a[ca]
    dest -= 1
    ca -= 1
    len_a -= 1
    if len_a == 0:
        a[dest - (len_b - 1) : dest + 1] = temp[0:len_b]
        return
    if len_b == 1:
        dest -= len_a
        ca -= len_a
        a[dest + 1 : dest + 1 + len_a] = a[ca + 1 : ca + 1 + len_a]
        a[dest] = temp[ct]
        return
    min_gallop = st["min_gallop"]
    while True:
        wins_a = wins_b = 0
        done = None
        while True:
            if _js_v8_lt(cmp, temp[ct], a[ca]):
                a[dest] = a[ca]
                dest -= 1
                ca -= 1
                wins_a += 1
                wins_b = 0
                len_a -= 1
                if len_a == 0:
                    done = "succeed"
                    break
                if wins_a >= min_gallop:
                    break
            else:
                a[dest] = temp[ct]
                dest -= 1
                ct -= 1
                wins_b += 1
                wins_a = 0
                len_b -= 1
                if len_b == 1:
                    done = "copya"
                    break
                if wins_b >= min_gallop:
                    break
        if done is None:
            min_gallop += 1
            first = True
            while first or wins_a >= _JS_V8_MIN_GALLOP or wins_b >= _JS_V8_MIN_GALLOP:
                first = False
                min_gallop = max(1, min_gallop - 1)
                st["min_gallop"] = min_gallop
                k = _js_v8_gallop_right(a, cmp, temp[ct], base_a, len_a, len_a - 1)
                wins_a = len_a - k
                if wins_a > 0:
                    dest -= wins_a
                    ca -= wins_a
                    a[dest + 1 : dest + 1 + wins_a] = a[ca + 1 : ca + 1 + wins_a]
                    len_a -= wins_a
                    if len_a == 0:
                        done = "succeed"
                        break
                a[dest] = temp[ct]
                dest -= 1
                ct -= 1
                len_b -= 1
                if len_b == 1:
                    done = "copya"
                    break
                k = _js_v8_gallop_left(temp, cmp, a[ca], 0, len_b, len_b - 1)
                wins_b = len_b - k
                if wins_b > 0:
                    dest -= wins_b
                    ct -= wins_b
                    a[dest + 1 : dest + 1 + wins_b] = temp[ct + 1 : ct + 1 + wins_b]
                    len_b -= wins_b
                    if len_b == 1:
                        done = "copya"
                        break
                    if len_b == 0:
                        done = "succeed"
                        break
                a[dest] = a[ca]
                dest -= 1
                ca -= 1
                len_a -= 1
                if len_a == 0:
                    done = "succeed"
                    break
            if done is None:
                min_gallop += 1
                st["min_gallop"] = min_gallop
                continue
        if done == "succeed":
            if len_b > 0:
                a[dest - (len_b - 1) : dest + 1] = temp[0:len_b]
        else:
            dest -= len_a
            ca -= len_a
            a[dest + 1 : dest + 1 + len_a] = a[ca + 1 : ca + 1 + len_a]
            a[dest] = temp[ct]
        return


def _js_rows(items, n, wanted):
    """J90-P: `for (const [a, b, , d] of items)`, `n` names (holes included) and `wanted` the
    indices named. A list of at least `n` items is its first `n` at once (each `_js_get(item, k)`
    of it is `item[k]`); anything else is read as the general lowering reads it: `_js_get` of each
    wanted index, in order (a hole is never read).

    J90-PF: two names over a plain Map (not a subclass): `_JsMap.__iter__`'s own live walk, each
    `[key, value]` pair yielded as a tuple (the loop unpacks it at once, so its type is never
    seen)."""
    if n == 2 and type(items) is _JsMap:
        # ADLC B3 (#27), X6: the live walk, each pair a tuple.
        yield from _js_live_walk(items)
        return
    for item in items:
        if type(item) is list and len(item) >= n:
            yield item if len(item) == n else item[:n]
        else:
            yield _js_row(item, n, wanted)


def _js_row(item, n, wanted):
    """J91-2 (#341): what `_js_rows(items, n, wanted)` yields for the one item `item` of a list
    (its second branch): a list of at least `n` items is its first `n`, anything else the general
    lowering's `_js_get` of each wanted index, in order (a hole is never read). The lowering of a
    destructuring for-of over a proven list unpacks a list of exactly `n` items itself and calls
    this for every other item."""
    if type(item) is list and len(item) >= n:
        return item[:n]
    if isinstance(item, list):
        # A short or holey array: `undefined` past its end and at a hole, as its iterator reads.
        return [_js_get(item, k) if k in wanted else None for k in range(n)]
    if isinstance(item, (str, _JsMap, _JsSet, _JS_ITER_TYPES, _JsProxyBase)) or type(item) is _JsObj:
        # ADLC B3 (#27), X6F2: a Map or Set iterator as an item iterates, each name a step.
        # J105-CF1: so do a string (by code point), a Map (its entries) and a Set. J105-G1RT3: an @@iterator, a proxy.
        return _js_destructure(item, n, ".for")
    # J105-CF1 (J105-VR3's finding): what does not iterate is V8's TypeError, which V8 words
    # `.for is not iterable` in a for-of head whatever the item.
    if (
        item is None
        or item is _JS_UNDEFINED
        or isinstance(item, (bool, int, float, _JsBigInt, dict, _JS_OBJECT_CLASS))
        or callable(item)
    ):
        raise _JsTypeError(".for is not iterable")
    raise TypeError("crabpot: destructuring this for-of item is outside the subset")


def _js_sort_keyed(items, key, descending, compare):
    """J90-P: `items.sort((a, b) => key(a) - key(b))` (`descending`: `key(b) - key(a)`), `key`
    an expression with no effect (crabpot proved it). When every key is a number JS holds exactly (a
    float, or an int within 2^53) and none is NaN, the comparator is a consistent total preorder,
    so every stable sort gives the one order V8's does: stably by key (`0` and `-0` tie, their
    difference being 0; so do two infinities of one sign, whose difference is NaN, read as 0).
    Otherwise, and when computing a key raises (JS may never have compared that item), the
    general sort with `compare`."""
    if type(items) is list and len(items) > 1 and _JS_UNDEFINED not in items and id(items) not in _JS_FROZEN:
        try:
            keys = list(_js_b_map(key, items))
        except Exception:  # noqa: BLE001 - the general sort below raises what JS would
            return _js_m_sort(items, compare)
        if _js_doubles(keys, 0, len(keys)) and not any(_js_b_map(_js_math.isnan, keys)):
            order = sorted(range(len(items)), key=keys.__getitem__, reverse=descending)
            items[:] = list(_js_b_map(items.__getitem__, order))
            return items
    return _js_m_sort(items, compare)


def _js_sort_num(items, descending, compare):
    """J90-PF: `items.sort((a, b) => a - b)` (`descending`: `b - a`), `_js_sort_keyed` with each
    item its own key. A list of two or more plain ints a double holds exactly is sorted by value:
    `_js_sort_keyed`'s stable order by key, since items that tie are equal ints and no order of
    them differs from another. Anything else: `_js_sort_keyed`, as before."""
    if _JS_FROZEN and id(items) in _JS_FROZEN:
        return _js_m_sort(items, compare)
    if (
        type(items) is list
        and len(items) > 1
        and set(_js_b_map(type, items)) == _JS_INT_ONLY
        and _JS_SAFE_MIN <= min(items)
        and max(items) <= _JS_SAFE_MAX
    ):
        items.sort(reverse=descending is True)
        return items
    return _js_sort_keyed(items, _js_sort_self, descending, compare)


def _js_sort_self(a, *_):
    """The key of `_js_sort_num`'s general path: the item itself (`(a, b) => a - b`'s `a`)."""
    return a


def _js_sort_unique(items, compare):
    """J90-PF: `[...new Set(items)].sort(compare)`, `compare` an adapter whose row promises
    code-point order (crabpot proved the name; its `_js_codepoint_order` is checked again here, as
    `_js_m_sort` checks it). A list of `str`s only: its distinct strings in `str` order, which is
    the general path's answer (`_JsSet` keeps one of each equal string, and `_js_m_sort` sorts a
    list of `str`s by `<` under such a comparator). Anything else: the general path, as written."""
    if (
        type(items) is list
        and getattr(compare, "_js_codepoint_order", False)
        and set(_js_b_map(type, items)) <= _JS_STR_ONLY
    ):
        return sorted(set(items))
    return _js_m_sort([*_JsSet(items)], compare)


def _js_sort_lex(items, parts, compare):
    """J90-P2: `items.sort((a, b) => c1 || c2 || ...)`, each part `(key, descending, codepoint)`
    one `ci`: `key(a) - key(b)` (`descending`: `key(b) - key(a)`), or `cmpCodepoint` of the two
    keys (`codepoint`), every key an expression with no effect (crabpot proved it). When every
    number key is a number JS holds exactly and none is NaN, and every code-point key is a `str`,
    the comparator is a consistent total preorder (a part answers 0, or NaN read as 0, exactly
    when its keys tie: two infinities of one sign; `cmpCodepoint` is `str` order), so every stable
    sort gives V8's order: stably by each key, the last first. Otherwise, and when computing a
    key raises, the general sort with `compare`."""
    if type(items) is list and len(items) > 1 and _JS_UNDEFINED not in items and id(items) not in _JS_FROZEN:
        try:
            cols = [list(_js_b_map(key, items)) for key, _, _ in parts]
        except Exception:  # noqa: BLE001 - the general sort below raises what JS would
            return _js_m_sort(items, compare)
        for (_, _, codepoint), keys in _js_b_zip(parts, cols, strict=True):
            if codepoint:
                if not all(type(k) is str for k in keys):
                    return _js_m_sort(items, compare)
            elif not _js_doubles(keys, 0, len(keys)) or any(_js_b_map(_js_math.isnan, keys)):
                return _js_m_sort(items, compare)
        order = list(range(len(items)))
        for (_, descending, _), keys in reversed(list(_js_b_zip(parts, cols, strict=True))):
            order.sort(key=keys.__getitem__, reverse=descending)
        items[:] = list(_js_b_map(items.__getitem__, order))
        return items
    return _js_m_sort(items, compare)


def _js_sort_by_f64(items, keys, descending, compare):
    """`items.sort((a, b) => keys[b] - keys[a] || a - b)` (`descending`), or with `keys[a] -
    keys[b]`, for `keys` a Float64Array. When every item is an int index into `keys` and no key it
    names is NaN, the comparator is a total order (key, then index), so any stable sort gives V8's
    order: ascending by index, then stably by key. Otherwise (a NaN key makes the comparator
    inconsistent) V8's own sort runs with `compare` (`_js_m_sort`), so the order is still V8's.
    Anything but a list is the general `.sort`'s refusal."""
    if type(items) is list and id(items) not in _JS_FROZEN:
        if not items:
            return items
        ints = frozenset(_js_b_map(type, items)) == _JS_INT_KINDS
        if ints and min(items) >= 0 and max(items) < len(keys):
            if not any(_js_b_map(_js_math.isnan, _js_b_map(keys.__getitem__, items))):
                items.sort()
                items.sort(key=keys.__getitem__, reverse=descending)
                return items
    return _js_m_sort(items, compare)


# `_proxy` puts its classes here, so a program without a proxy pays one test of an empty set.
_JS_PROXY_KINDS: set = set()


def _js_instanceof(value, cls) -> bool:
    """J90-P7: `value instanceof C` for a compiled or adapter class: the builtin `isinstance`, called
    here so that mypyc compiles it as the builtin, which sees an interpreted subclass of a class
    the generated module defines (an inline `isinstance` of such a class tests the exact type).
    The `-> bool` is load-bearing: compiled, an unannotated function returning the builtin's
    answer hands back the int 1 or 0 (mypy 2.4.1), where `instanceof` is `true` or `false`.
    J105-PMX (PMR B3): an object whose chain reaches `C.prototype` (`Object.create`, `__proto__`)."""
    if isinstance(value, cls):
        return True
    if type(value) is _JsObj and value._js_proto is not _JS_OBJECT_PROTOTYPE and value._js_proto is not None:
        _js_submodule("_object")
        return bool(_js_ob_chain_instance(value, cls))
    if _JS_PROXY_KINDS and type(value) in _JS_PROXY_KINDS:
        test = _js_functools.partial(_js_instanceof, cls=cls)
        return bool(value._px_instance(test, cls))
    return False


# ---------------------------------------------------------------- J90-P7: `fromJs`, from the adapters

_JS_LIFT_SAFE_INT: _Final = 2**53 - 1
# Values `fromJs` keeps as they are, and a list or a dict of nothing else is handed over as it is.
_JS_LIFT_SAME: _Final = frozenset({str, bool, type(None)})


_JS_LIFT_INT: _Final = frozenset({int})


def _js_lift_ints_safe(ints):
    """J90-P: Python ints only, each a safe integer: each is its own `_js_lifted` (an int kept as it
    is), so the container is too."""
    return -_JS_LIFT_SAFE_INT <= min(ints) and max(ints) <= _JS_LIFT_SAFE_INT


_JS_LIFT_LIST: _Final = frozenset({list})
_JS_LIFT_DICT: _Final = frozenset({dict})
_JS_LIFT_STR: _Final = frozenset({str})
# J90-P5: the kinds a value may have and still be its own `_js_lifted` (see `_js_lift_values_same`).
_JS_LIFT_FLAT: _Final = _JS_LIFT_SAME | {int, list, dict}


def _js_lift_values_same(values):
    """J90-P5: the per-call shape guard of `_js_lifted`. True only when EVERY value of `values` (a
    list) is equal to its own `_js_lifted`, so the container holding them may be handed to
    `json.dumps` unconverted: a string, boolean or null; a safe int; a list whose items all are; a
    plain dict whose keys are all strings, none of them all digits (so `_js_own_keys` is its own
    order), and whose values all are. Checked a level at a time over all the values at once
    (`map(type, ...)`, one `min` and `max` of the ints, the lists' items and the dicts' keys and
    values chained), at C speed. Anything else (a float, a Map, undefined, a BigInt, an unsafe int,
    a key `_js_own_keys` would move) answers False, and `_js_lifted` takes its general path, value
    by value, which is what Node's `fromJs` reads. False is always safe."""
    kinds = set(_js_b_map(type, values))
    if kinds <= _JS_LIFT_SAME:
        return True
    if not kinds <= _JS_LIFT_FLAT:
        return False
    if int in kinds and not _js_lift_ints_safe(
        values if kinds == _JS_LIFT_INT else [v for v in values if type(v) is int]
    ):
        return False
    if list in kinds:
        lists = values if kinds == _JS_LIFT_LIST else [v for v in values if type(v) is list]
        if not _js_lift_values_same(list(_js_itertools.chain.from_iterable(lists))):
            return False
    if dict in kinds:
        dicts = values if kinds == _JS_LIFT_DICT else [v for v in values if type(v) is dict]
        keys = list(_js_itertools.chain.from_iterable(dicts))
        if not set(_js_b_map(type, keys)) <= _JS_LIFT_STR or any(_js_b_map(str.isdigit, keys)):
            return False
        values = list(_js_itertools.chain.from_iterable(_js_b_map(dict.values, dicts)))
        if not _js_lift_values_same(values):
            return False
    return True


def _js_py_round_float9(x, *_):
    """`pyRoundFloat9` (a host's TypeScript port of it): CPython's `round(x, 9)`. The host
    adapters' `py_round_float9`, moved here (#316 G4, J90-P7B) with `pyRoundFloat9`'s own fast
    path (J68-5): for a float `0 < x` with `y = x * 1e9 < 2**40` whose fraction is more than 1e-3
    from one half, the nearer whole `y` over 1e9 IS what `round` answers (`y` is within 2**-13 of
    the exact `x * 10**9`, and one IEEE division of that whole number by 1e9 is the double its
    decimal parses to), without CPython's decimal string. Every other value is `round`'s."""
    if type(x) is float and x > 0.0:
        y = x * 1e9
        if y < 1099511627776.0:
            whole = _js_math.floor(y)
            frac = y - whole
            if abs(frac - 0.5) > 1e-3:
                return (whole if frac < 0.5 else whole + 1) / 1e9
    return _js_b_round(x if type(x) is float else _js_num(x), 9)


def _js_lifted(value):
    """`value` as a host's `fromJs` reads it (its JS lift), as the Python value `json.dumps`
    is handed: a number that is a safe integer (`Number.isSafeInteger`) and not -0 is an int, any
    other a float; a Map or a plain object a dict keyed by
    `String(key)` in `Object.entries` order; an array a list; null and undefined None; a BigInt an
    int. A list or a dict holding only strings, booleans and nulls is the same object."""
    kind = type(value)
    if kind in _JS_LIFT_SAME:
        return value
    if kind is int:
        return value if -_JS_LIFT_SAFE_INT <= value <= _JS_LIFT_SAFE_INT else float(value)
    if kind is float:
        # `Number.isSafeInteger(v) && !Object.is(v, -0)`: 2**53 itself is not safe (a float).
        if value.is_integer() and -_JS_LIFT_SAFE_INT <= value <= _JS_LIFT_SAFE_INT and not (
            value == 0 and _js_math.copysign(1.0, value) < 0
        ):
            return int(value)
        return value
    if kind is list:
        if _js_lift_values_same(value):
            return value
        return [_js_lifted(item) for item in value]
    if kind is dict:
        keys = _js_own_keys(value)
        if keys == list(value) and _js_lift_values_same(list(value.values())):
            return value
        return {key: _js_lifted(value[key]) for key in keys}
    if kind is _JsObj:
        # J105-RF1: a promoted object crosses as the plain dict of its enumerable own string keys.
        return {key: _js_lifted(_js_get(value, key)) for key in _js_own_property_names(value)}
    if value is _JS_UNDEFINED:
        return None
    # J90-P5: a plain Map (not a subclass) whose every key is its own tag (`_keys is None`: a str
    # or a safe int), all of them strings, in insertion order (not waiting to be settled), whose
    # values pass the shape guard: the dict of its entries, which is what the general path below
    # builds (`String(key)` of a string is the string; each value its own `_js_lifted`).
    if kind is _JsMap and value._keys is None:
        entries = value._entries
        if set(_js_b_map(type, entries)) <= _JS_LIFT_STR and _js_lift_values_same(list(entries.values())):
            return dict(entries)
    if isinstance(value, _JsMap):
        return {_js_str(key): _js_lifted(item) for key, item in value}
    if kind is _JsBigInt:
        return value.value
    raise TypeError(f"crabpot: dumpJsValue of a {kind.__name__} is outside the subset")


def _js_then_of(value):
    """J105-FM3 (CMR M2): the `then` of a thenable (a plain object or a compiled class instance
    whose `then` is a function: an own property, a field, or a method), else `None`."""
    kind = type(value)
    if kind is dict or kind is _JsNullProto:
        then = value.get("then")
    elif isinstance(value, _JS_OBJECT_CLASS):
        if "then" in value.__dict__:
            then = value.__dict__["then"]
        elif "then" in _js_class_names(kind, "_js_own_methods"):
            then = getattr(value, "then")
        else:
            return None
    else:
        return None
    if then is None or then is _JS_UNDEFINED or isinstance(then, type) or not callable(then):
        return None
    return then


@_mypyc_attr(native_class=False)
class _JsAdoptFn:
    """J105-FMX (M2): a resolving function `_js_adopt` hands `then` (`length` 1, `name` "",
    one flag shared by the pair)."""

    __slots__ = ("_js_state", "_js_ok")

    def __init__(self, state, ok):
        self._js_state = state
        self._js_ok = ok

    def __call__(self, value=_JS_UNDEFINED, *_rest):
        if not self._js_state:
            self._js_state.append((self._js_ok, value))
        return _JS_UNDEFINED

    def _js_face(self, key):
        return "" if key == "name" else 1


# J105-HP3 (owner ruling Q1): the runtime is this core plus submodules imported on first use
# (docs/compiler/architecture.md, "The runtime's submodules"). The index: each submodule's name and
# the prefixes of the names it defines. A name the core lacks is looked up there, by its prefix.
_JS_SUBMODULES: _Final = {
    "_regex": ("_js_regexp_", "_js_re_", "_JsRe", "_JS_RE_", "_js_regex_", "_JS_REGEXP_"),
    "_unidata": ("_js_unidata_", "_JS_UNIDATA_"),
    "_binary": ("_js_bin_", "_JsBin", "_JS_BIN_"),
    "_date": (
        "_js_dt_",
        "_JsDate",
        "_JS_DT_",
        "_js_m_getFull",
        "_js_m_getMonth",
        "_js_m_getDate",
        "_js_m_getDay",
        "_js_m_getHours",
        "_js_m_getMinutes",
        "_js_m_getSeconds",
        "_js_m_getMilliseconds",
        "_js_m_getUTC",
        "_js_m_getTimezone",
        "_js_m_setFull",
        "_js_m_setMonth",
        "_js_m_setDate",
        "_js_m_setHours",
        "_js_m_setMinutes",
        "_js_m_setSeconds",
        "_js_m_setMilliseconds",
        "_js_m_setUTC",
        "_js_m_setTime",
        "_js_m_toUTCString",
        "_js_m_toDateString",
        "_js_m_toTimeString",
        "_js_m_toLocale",
    ),
    "_inspect": ("_js_insp_", "_JsInsp", "_JS_INSP_"),
    "_console": ("_JS_CONSOLE_", "_JS_ENV_", "_JS_FORCE_", "_JS_PROGRAM_", "_js_console_", "_js_program_end"),
    "_node": ("_js_node_", "_JsNode", "_JS_NODE_"),
    "_url": ("_js_url_", "_JsURL", "_JS_URL"),
    "_class": ("_js_cls_", "_JsCls", "_JS_CLS_"),
    # J105-AS1: the promise model of package mode, and its public Python names (Q-AS0-3).
    "_async": (
        "_JsPromise",
        "_JsAsync",
        "_js_async",
        "_js_p_",
        "_JS_P_",
        "JsPromise",
        "JsRejected",
        "JsNeverSettles",
        "JsUnhandledRejection",
        "run_loop",
    ),
    "_object": ("_js_ob_", "_JsOb", "_JS_OB_", "_js_m_hasOwnProperty", "_js_m_propertyIsEnumerable"),
    "_proxy": ("_js_px_", "_JsPx", "_JS_PX_"),
    "_hostloop": (
        "_JS_CROSS_",
        "_JS_DONE",
        "_JS_ERASED_",
        "_JS_FOREIGN_",
        "_JS_HOST_LOOPS",
        "_JS_KEPT_",
        "_JS_LEFT_",
        "_JS_NO_",
        "_JS_RUN_",
        "_JS_UNOBSERVED",
        "_JsDriven",
        "_JsForAwait",
        "_JsHostLoop",
        "_JsLate",
        "_JsMacrotask",
        "_JsWake",
        "_js_aclose",
        "_js_adopt",
        "_js_anext",
        "_js_await",
        "_js_combine",
        "_js_cross",
        "_js_drive",
        "_js_eager_",
        "_js_erased",
        "_js_finally",
        "_js_future",
        "_js_host",
        "_js_invoke_",
        "_js_is_kept",
        "_js_jobs_",
        "_js_kept_",
        "_js_left_",
        "_js_promise",
        "_js_quiet",
        "_js_react",
        "_js_rejected_",
        "_js_resolve",
        "_js_retrieve",
        "_js_run_",
        "_js_seen",
        "_js_settle_",
        "_js_soon",
        "_js_start",
        "_js_task",
        "_js_then",
        "_js_unobserved",
    ),
    "_scope": (
        "_JS_CJS_",
        "_JS_TDZ",
        "_JsTdzMark",
        "_JsTdzRef",
        "_js_cell_",
        "_js_delete_",
        "_js_esm_",
        "_js_function_return_",
        "_js_private_accessor",
        "_js_private_get",
        "_js_private_in",
        "_js_private_method",
        "_js_private_receiver",
        "_js_private_set",
        "_js_private_static_",
        "_js_private_update",
        "_js_prop_update_",
        "_js_put_sloppy",
        "_js_set_sloppy",
        "_js_tdz_after",
        "_js_tdz_read",
        "_js_update_at_",
        "_js_write_",
    ),
    "_pattern": (
        "_JsPatternIter",
        "_JsPatternWalk",
        "_js_destructure_empty",
        "_js_destructure_nested",
        "_js_destructure_open",
        "_js_iterable_",
        "_js_nested_",
        "_js_null_",
        "_js_pattern_",
        "_js_read_",
    ),
    "_rare": (
        "_JS_BASE64_",
        "_JS_CODE_",
        "_JS_COLLECTION_",
        "_JS_FILE",
        "_JsInvalidCharacterError",
        "_js_arguments_at",
        "_js_atob",
        "_js_btoa",
        "_js_call_key",
        "_js_callback",
        "_js_clamp_index",
        "_js_clz32",
        "_js_code_ctor",
        "_js_code_fn",
        "_js_concat_",
        "_js_fdiv",
        "_js_error_",
        "_js_fn_apply",
        "_js_fn_bind",
        "_js_gen_",
        "_js_instanceof_",
        "_js_list_from_",
        "_js_logical_",
        "_js_m_clear",
        "_js_m_concat",
        "_js_m_fill",
        "_js_m_set1",
        "_js_m_shift",
        "_js_m_substr",
        "_js_ns_absent",
        "_js_m_toExponential",
        "_js_m_trimEnd",
        "_js_m_trimStart",
        "_js_m_unshift",
        "_js_m_valueOf",
        "_js_member_",
        "_js_module_ns",
        "_js_no_generator",
        "_js_random",
        "_js_sloppy_",
        "_js_ta_set",
        "_js_ta_update",
        "_js_typeof_",
        "_js_update_with",
        "_js_weak_set_",
        "_JS_XP_",
        "_JsXp",
        "_js_xp_",
    ),
    "_numeric": (
        "_js_band",
        "_js_big_and",
        "_js_big_eq_",
        "_js_big_not",
        "_js_big_or",
        "_js_big_shl",
        "_js_big_ushr",
        "_js_big_xor",
        "_js_bitwise_int32",
        "_js_bnot",
        "_js_bor",
        "_js_bxor",
        "_js_fround",
        "_js_loose_eq",
        "_js_loose_ne",
        "_js_pos",
        "_js_pow",
        "_js_shl",
        "_js_ushr",
    ),
    "_math": ("_js_mt_", "_JS_MT_"),
    "_modern": ("_js_md_", "_js_m_toSo", "_js_m_toSp", "_js_m_toR", "_js_m_toP", "_js_m_with", "_js_m_findL", "_js_m_reduceR", "_js_m_union", "_js_m_inters", "_js_m_diff", "_js_m_symm", "_js_m_isS", "_js_m_isD"),
}
_JS_LOADED: dict = {}


def _js_submodule(name):
    """Import the submodule `name` (`<this package>.<name>`, or a top-level `<name>` beside a core that
    is not in a package) once, and copy every name of its `__all__` into the core's globals: the
    core's own helpers then read them as they read any global, and a later import of one from the
    core finds it at once. Inlined (`crabpot::runtime_single`) the names are here already and the
    submodule is marked loaded. A top-level core whose submodule cannot import it (written without
    `--runtime-module <the core's name>`) is refused by name."""
    if name not in _JS_LOADED:
        try:
            module = _js_importlib.import_module(f"{__package__}.{name}" if __package__ else name)
        except ImportError as error:
            if __package__:
                raise
            raise ImportError(f"crabpot: the top-level runtime {__name__} cannot load {name}.py beside it ({error}); write it with --emit-runtime <dir>/{__name__}.py --runtime-module {__name__}") from error
        names = _js_b_globals()
        for key in module.__all__:
            names.setdefault(key, getattr(module, key))
        _JS_LOADED[name] = module


def _js_program_loop():
    """J105-ASX: the end of a compiled program that uses no promise itself: when a module it
    imported loaded the promise model (an awaiting module's evaluation, a timer), the JS loop runs
    to its end as Node's would (`_js_p_main`); otherwise there is nothing to run."""
    if "_async" in _JS_LOADED:
        _js_b_globals()["_js_p_main"]()


def _js_module_getattr(name):
    """The core's module `__getattr__` (PEP 562): a submodule's name, from its submodule."""
    for submodule, prefixes in _JS_SUBMODULES.items():
        if name.startswith(prefixes):
            _js_submodule(submodule)
            names = _js_b_globals()
            if name in names:
                return names[name]
            break
    raise AttributeError(f"module {__name__!r} has no attribute {name!r}")


# Bound through `globals()`: mypyc 2.4.1 crashes importing a compiled module that defines
# `def __getattr__`. mypy sees the submodules' names through the import below, which never runs.
globals()["__getattr__"] = _js_module_getattr
if _JS_TYPE_CHECKING:
    from ._regex import *  # noqa: F403
    from ._unidata import *  # noqa: F403
    from ._binary import *  # noqa: F403
    from ._date import *  # noqa: F403
    from ._inspect import *  # noqa: F403
    from ._console import *  # noqa: F403
    from ._node import *  # noqa: F403
    from ._url import *  # noqa: F403
    from ._class import *  # noqa: F403
    from ._async import *  # noqa: F403
    from ._object import *  # noqa: F403
    from ._proxy import *  # noqa: F403
    from ._hostloop import *  # noqa: F403
    from ._scope import *  # noqa: F403
    from ._pattern import *  # noqa: F403
    from ._rare import *  # noqa: F403
    from ._numeric import *  # noqa: F403
    from ._math import *  # noqa: F403
    from ._modern import *  # noqa: F403

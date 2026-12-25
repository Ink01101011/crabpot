# crabpot runtime submodule `_modern` (J105-OC2): the ES2023 to ES2025 methods, `toPrecision`, `JSON.parse`'s reviver.
from .runtime import (  # noqa: F401
    _JS_EXACT,
    _JS_UNDEFINED,
    _JsBound,
    _JsMap,
    _JsNullProto,
    _JsRangeError,
    _JsSet,
    _JsTypeError,
    _js_array,
    _js_b_hasattr,
    _js_decimal,
    _js_helper,
    _js_is_number,
    _js_iterable,
    _js_json_parse,
    _js_key,
    _js_loosen,
    _js_m_keys,
    _js_m_sort,
    _js_math,
    _js_num,
    _js_own_keys,
    _js_own_method_call,
    _js_property_key,
    _js_slice_bound,
    _js_str,
    _js_takes_this,
    _js_to_integer,
    _js_truthy,
    _js_typeof,
)

__all__ = [
    "_js_md_of",
    "_js_m_toSorted",
    "_js_m_toReversed",
    "_js_m_toSpliced",
    "_js_m_with",
    "_js_md_last",
    "_js_m_findLast",
    "_js_m_findLastIndex",
    "_js_m_reduceRight",
    "_js_md_groups",
    "_js_md_object_group_by",
    "_js_md_map_group_by",
    "_js_md_sets",
    "_js_m_union",
    "_js_m_intersection",
    "_js_m_difference",
    "_js_m_symmetricDifference",
    "_js_m_isSubsetOf",
    "_js_m_isSupersetOf",
    "_js_m_isDisjointFrom",
    "_js_m_toPrecision",
    "_js_md_sees",
    "_js_md_json_revive",
]


def _js_md_of(name):
    """A method of an Array, given its elements; another receiver's own method of that name answers for it."""

    def made(method):
        def call(receiver, *args):
            if not isinstance(receiver, list):
                return _js_own_method_call(receiver, name, args)
            return method(_js_array(name, receiver), *args)

        return call

    return made


@_js_md_of("toSorted")
def _js_m_toSorted(items, compare=_JS_UNDEFINED):
    """`xs.toSorted(compare?)`: `.sort` of a copy."""
    return _js_m_sort(list(items), compare, _short=0)


@_js_md_of("toReversed")
def _js_m_toReversed(items):
    return items[::-1]


@_js_md_of("toSpliced")
def _js_m_toSpliced(items, *args):
    """`xs.toSpliced(start, skip?, ...items)`: a copy as `.splice` leaves it."""
    size = len(items)
    lo = _js_slice_bound(args[0], size, 0) if args else 0
    skip = size if len(args) == 1 else _js_to_integer(args[1]) if args else 0
    hi = lo + min(max(skip, 0), size - lo)
    return [*items[0:lo], *args[2:], *items[hi:size]]


@_js_md_of("with")
def _js_m_with(items, index, value):
    """`xs.with(index, value)`: a copy with one element replaced; out of range is V8's RangeError."""
    size = len(items)
    at = _js_to_integer(index)
    if not -size <= at < size:
        raise _JsRangeError(f"Invalid index : {_js_helper('_js_ob_text')(index)}")
    if type(items) is list:
        items = items.copy()
        items[at] = value
        return items
    at %= size
    return [*items[0:at], value, *items[at + 1 : size]]


def _js_md_last(items, callback):
    callback = _js_loosen(callback, 3)
    for index in range(len(items) - 1, -1, -1):
        item = items[index] if index < len(items) else _JS_UNDEFINED
        if _js_truthy(callback(item, index, items)):
            return index, item
    return -1, _JS_UNDEFINED


@_js_md_of("findLast")
def _js_m_findLast(items, callback):
    """`xs.findLast(cb)`: from the end, the length read once, every index visited."""
    return _js_md_last(items, callback)[1]


@_js_md_of("findLastIndex")
def _js_m_findLastIndex(items, callback):
    return _js_md_last(items, callback)[0]


@_js_md_of("reduceRight")
def _js_m_reduceRight(items, callback, *first):
    """`xs.reduceRight(cb, initial?)`: `.reduce` from the end; an index the callback removed is skipped."""
    callback = _js_loosen(callback, 4)
    index = len(items) - 1
    if first:
        held = first[0]
    elif index < 0:
        raise _JsTypeError("Reduce of empty array with no initial value")
    else:
        held = items[index]
        index -= 1
    while index >= 0:
        if index < len(items):
            held = callback(held, items[index], index, items)
        index -= 1
    return held


def _js_md_groups(name, items, callback):
    if items is None or items is _JS_UNDEFINED:
        raise _JsTypeError(f"{name}.groupBy called on null or undefined")
    callback = _js_loosen(callback, 2)
    for index, item in enumerate(_js_iterable(items)):
        yield callback(item, index), item


def _js_md_object_group_by(items, callback):
    """`Object.groupBy(items, cb)`: an object with no prototype, its keys in Node's order."""
    out: dict = {}
    for key, item in _js_md_groups("Object", items, callback):
        out.setdefault(_js_property_key(key), []).append(item)
    return _JsNullProto((key, out[key]) for key in _js_own_keys(out))


def _js_md_map_group_by(items, callback):
    out = _JsMap()
    for key, item in _js_md_groups("Map", items, callback):
        if not out.has(key):
            out.set(key, [])
        out.get(key).append(item)
    return out


def _js_md_sets(name):
    """A method of two Sets, given their items by tag; it answers the new Set's items, or a boolean. An argument that is
    not a Set or a Map (a set-like object) is refused."""

    def made(method):
        def call(receiver, other):
            if type(receiver) is not _JsSet:
                return _js_own_method_call(receiver, name, (other,))
            if isinstance(other, _JsMap):
                other = _JsSet(list(_js_m_keys(other)))
            elif not isinstance(other, _JsSet):
                raise TypeError(f"crabpot: .{name}() of anything but a Set or a Map is outside the subset")
            items = method(receiver._items, other._items)
            if type(items) is bool:
                return items
            out = _JsSet()
            out._items = items
            return out

        return call

    return made


@_js_md_sets("union")
def _js_m_union(a, b):
    return {**a, **{tag: b[tag] for tag in b if tag not in a}}


@_js_md_sets("intersection")
def _js_m_intersection(a, b):
    """In the order of the smaller of the two, of the Set itself where they are equal."""
    if len(a) > len(b):
        a, b = b, a
    return {tag: a[tag] for tag in a if tag in b}


@_js_md_sets("difference")
def _js_m_difference(a, b):
    return {tag: a[tag] for tag in a if tag not in b}


@_js_md_sets("symmetricDifference")
def _js_m_symmetricDifference(a, b):
    return {tag: held[tag] for held, other in ((a, b), (b, a)) for tag in held if tag not in other}


@_js_md_sets("isSubsetOf")
def _js_m_isSubsetOf(a, b):
    return a.keys() <= b.keys()


@_js_md_sets("isSupersetOf")
def _js_m_isSupersetOf(a, b):
    return a.keys() >= b.keys()


@_js_md_sets("isDisjointFrom")
def _js_m_isDisjointFrom(a, b):
    return a.keys().isdisjoint(b.keys())


def _js_m_toPrecision(receiver, *args):
    """`x.toPrecision(p)`: the `p` digits nearest to the exact binary value, the larger of two on a tie."""
    if not _js_is_number(receiver):
        return _js_own_method_call(receiver, "toPrecision", args)
    x = _js_num(receiver)
    if not args or args[0] is _JS_UNDEFINED:
        return _js_str(x)
    p = _js_to_integer(args[0])
    if x - x != 0:
        return _js_str(x)
    if not 1 <= p <= 100:
        raise _JsRangeError("toPrecision() argument must be between 1 and 100")
    sign = "-" if x < 0 else ""
    digits, e = "0" * p, 0
    if x:
        exact = _js_decimal.Decimal(abs(x))
        e = exact.adjusted()
        n = int(exact.scaleb(p - 1 - e, _JS_EXACT).to_integral_value(_js_decimal.ROUND_HALF_UP, _JS_EXACT))
        digits = str(n)
        if len(digits) > p:
            digits, e = digits[:p], e + 1
    if e < -6 or e >= p:
        return f"{sign}{digits[0]}{'.' * (p > 1)}{digits[1:]}e{'-' if e < 0 else '+'}{abs(e)}"
    if e < 0:
        return f"{sign}0.{'0' * (-e - 1)}{digits}"
    return sign + digits[: e + 1] + "." * (p > e + 1) + digits[e + 1 :]


def _js_md_sees(fn, count):
    """J105-GF6: whether `fn` can tell that it is handed more than `count` arguments: by a parameter, a rest parameter or
    `arguments` (`*_js_extra` is what a lowered function never reads), a builtin by the most it takes, a bound function by
    its target. A callable of any other kind is taken to."""
    if type(fn) is _JsBound:
        return _js_md_sees(fn._js_target, count + len(fn._js_partials))
    own = _js_b_hasattr(fn, "__func__")
    code = getattr(fn.__func__ if own else fn, "__code__", None)
    if code is None:
        return getattr(fn, "_js_hi", count + 1) > count
    size = code.co_argcount
    return size - own > count or code.co_flags & 4 and code.co_varnames[size + code.co_kwonlyargcount] != "_js_extra"


def _js_md_json_revive(text, reviver):
    """`JSON.parse(text, reviver)`: each value after its members, in Node's key order; an `undefined` answer
    removes an object's member. A reviver that can see its third argument (the context: a primitive's source text) or
    reads `this`, or removes an array's element is refused."""
    value = _js_json_parse(text)
    if _js_typeof(reviver) != "function":
        return value
    if _js_md_sees(reviver, 2) or _js_takes_this(reviver):
        raise TypeError("crabpot: a JSON.parse reviver that can see its third argument (the context) or its own `this` is outside the subset")
    call = _js_loosen(reviver, 2)

    def walk(key, held):
        if type(held) is list:
            for index in range(len(held)):
                made = walk(str(index), held[index])
                if made is _JS_UNDEFINED:
                    raise TypeError("crabpot: a JSON.parse reviver that removes an array element is outside the subset")
                held[index] = made
        elif isinstance(held, dict):
            for name in _js_own_keys(held):
                made = walk(name, held[name])
                if made is _JS_UNDEFINED:
                    del held[name]
                else:
                    held[name] = made
        return call(key, held)

    return walk("", value)

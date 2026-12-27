# crabpot runtime submodule `_modern`: the ES2023 to ES2025 methods, `toPrecision`, `JSON.parse`'s reviver.
from .runtime import (  # noqa: F401
    _JS_EXACT, _JS_UNDEFINED, _JsBound, _JsMap, _JsNullProto, _JsRangeError, _JsSet, _JsTypeError, _js_array,
    _JS_CODES, _js_b_hasattr, _js_b_next, _js_code, _js_decimal, _js_helper, _js_is_number, _js_iterable,
    _js_json_parse, _js_loosen, _js_m_keys, _js_m_sort, _js_num, _js_own_keys, _js_own_method_call,
    _js_property_key, _js_slice_bound, _js_importlib, _js_re, _js_str, _js_sys, _js_takes_this, _js_to_integer,
    _js_truthy, _js_typeof,
)

__all__ = [
    "_js_md_of", "_js_m_toSorted", "_js_m_toReversed", "_js_m_toSpliced", "_js_m_with", "_js_md_last",
    "_js_m_findLast", "_js_m_findLastIndex", "_js_m_reduceRight", "_js_md_groups", "_js_md_object_group_by",
    "_js_md_map_group_by", "_js_md_sets", "_js_m_union", "_js_m_intersection", "_js_m_difference",
    "_js_m_symmetricDifference", "_js_m_isSubsetOf", "_js_m_isSupersetOf", "_js_m_isDisjointFrom",
    "_js_m_toPrecision", "_js_md_sees", "_js_md_json_revive", "_js_md_tables", "_js_md_source", "_js_md_table",
    "_js_md_code", "_js_md_facts", "_js_md_refusal", "_js_md_pick", "_js_md_required", "_js_md_put",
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
    # Whether `fn` can tell that it is handed more than `count` arguments: by a parameter, a rest parameter or
    # `arguments` (`*_js_extra` is what a lowered function never reads), a builtin by the most it takes, a bound function by
    # its target. A callable of any other kind is taken to.
    if type(fn) is _JsBound:
        return _js_md_sees(fn._js_target, count + len(fn._js_partials))
    own = _js_b_hasattr(fn, "__func__")
    code = _js_code(fn)
    if code is None:
        return getattr(fn, "_js_hi", count + 1) > count
    size = code.co_argcount
    return size - own > count or code.co_flags & 4 and code.co_varnames[size + code.co_kwonlyargcount] != "_js_extra"


def _js_md_json_revive(text, reviver):
    # `JSON.parse(text, reviver)`: each value after its members, in Node's key order; an `undefined` answer
    # removes an object's member. A reviver that can see its third argument (the context: a primitive's source text) or
    # reads `this`, or removes an array's element is refused.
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


# ---- Functions compiled with mypyc
#
# A function of a module compiled with mypyc has no code object (an `async def` one that says it takes no
# parameter), and what it takes is not to be asked: a method or a nested function has no signature either. The
# wheel holds the module's `.py` beside the extension, as `import` compiles it (`__pycache__`): its code objects
# are what the interpreted module's functions would hold. mypyc names the class it writes for a method or a
# nested function after it and what it is written in: `<name>[_<class>][_<outer>...]_obj[_<n>]`.
_js_md_tables: dict = {}


def _js_md_source(module):
    # The path of the `.py` beside the extension `module`; `""` for any other module.
    path = getattr(module, "__file__", None) or ".py"
    return "" if path[-3:] == ".py" else _js_re.match(r"(.*[/\\])?[^.]*", path)[0] + ".py"


def _js_md_table(module):
    # The code objects of the compiled module `module` by the name mypyc gives each function; empty for a module
    # that is not compiled or has no `.py` beside it.
    table = _js_md_tables.get(module)
    if table is not None:
        return table
    # Build privately: source loading and the walk can yield to another caller.
    # Publishing {} here would make that caller report a missing source file.
    table = {}
    path = _js_md_source(_js_sys.modules.get(module))
    try:
        top = _js_importlib.import_module("importlib.machinery").SourceFileLoader(module, path).get_code(module)
    except OSError:
        _js_md_tables[module] = table
        return table

    def walk(code, outer, owner):
        for c in code.co_consts:
            if type(c) is not type(code):
                continue
            name = c.co_name
            # A comprehension
            if name[0] == "<" and name != "<lambda>":
                walk(c, outer, owner)
            elif not c.co_flags & 2:
                # A class body
                walk(c, outer, "_" + name)
            else:
                if not outer and not owner:
                    table.setdefault(name, []).append(c)
                table.setdefault(f"{name}{owner}{outer}_obj", []).append(c)
                walk(c, f"{outer}_{name}{owner}", "")

    walk(top, "", "")
    _js_md_tables[module] = table
    return table


def _js_md_code(fn, key):
    # The code object of `fn`, a function compiled with mypyc (`None`: a builtin of Python's), kept under `key`.
    kind = type(fn)
    if key is kind:
        module, name = kind.__module__, kind.__name__
    else:
        module, name = fn.__module__, fn.__name__
        # A module's `async def`, which mypyc gives no module
        if kind.__name__[0] == "F":
            path = fn.__code__.co_filename.replace("\\", "/")
            for at in list(_js_sys.modules.values()):
                if getattr(at, "__dict__", {}).get(name) is fn and _js_md_source(at).replace("\\", "/").endswith(path):
                    module = fn.__module__ = at.__name__
        elif type(fn.__self__) is not type(_js_sys):
            # A method of a builtin object
            return None
    table = _js_md_table(module)
    name = _js_re.sub(r"__mypyc_lambda__\d+", "<lambda>", _js_re.sub(r"___comprehension_\d+__", "", name))
    codes = table.get(name) or table.get(_js_re.sub(r"_\d+$", "", name))
    if not codes:
        if key is kind and "__internal_mypyc_setup" in kind.__dict__:
            raise TypeError(f"crabpot: a function of {module}, compiled with mypyc without its .py beside it, is outside the subset")
        code = None
    else:
        code = codes[0] if len(codes) == 1 else _js_md_pick(fn, codes)
    _JS_CODES[key] = code
    return code


def _js_md_facts(code):
    # What the runtime asks of a code object, its text aside.
    size = code.co_argcount + code.co_kwonlyargcount
    marks = {"_js_async", "_js_async_sync", "_js_p_agen", "_js_gen_obj", "_js_run_sync"} & {*code.co_names}
    return code.co_argcount, code.co_flags & 0x2AC, code.co_flags & 4 and code.co_varnames[size] == "_js_extra", marks


def _js_md_refusal(fn, count, *names):
    # What `fn` says to `count` arguments, those `names` and one no function has: its body never runs.
    try:
        fn(*[None] * count, **dict.fromkeys((*names, "?")))
    except TypeError as error:
        return str(error)


def _js_md_pick(fn, codes):
    # One of `codes`, the functions mypyc names alike (the lambdas of one function, a name defined twice): when they do
    # not take the same, `fn` is asked how many it takes, or, with a rest parameter, which names. What still
    # differs is a loud stop. The answer has no line, so no source text is taken for `fn`'s.

    def differ():
        return not codes or any(_js_md_facts(c) != _js_md_facts(codes[0]) for c in codes)

    def takes(c):
        return c.co_varnames[: c.co_argcount + c.co_kwonlyargcount]

    if differ() and not any(c.co_flags & 8 for c in codes):
        top = max(len(takes(c)) for c in codes) + 1
        size = _js_re.search(r"at most (\d+)", _js_md_refusal(fn, top))
        if size:
            codes = [c for c in codes if not c.co_flags & 4 and len(takes(c)) == int(size[1])]
        else:
            count = _js_md_required(fn, top)
            names = {n for c in codes for n in takes(c) if f"'{n}' is an invalid" not in _js_md_refusal(fn, count, n)}
            codes = [c for c in codes if c.co_flags & 4 and {*takes(c)} == names]
    if differ():
        raise TypeError("crabpot: one of several functions mypyc gives one name is outside the subset")
    return codes[0].replace(co_firstlineno=0)


def _js_md_required(fn, top=99):
    # How many parameters of `fn` come before the first default or rest, as its own refusals say.
    return _js_b_next(count for count in range(top + 1) if "missing" not in _js_md_refusal(fn, count))


def _js_md_put(tb, name):
    # Whether the line a compiled function's `tb` ends in writes `self.<name>` (`True`) or reads it (`False`); `None` when
    # it does neither, does both, or has that name of another object.
    path = _js_md_source(_js_sys.modules.get(tb.tb_frame.f_globals.get("__name__")))
    line = _js_importlib.import_module("linecache").getline(path, tb.tb_lineno)
    found = {*_js_re.findall(rf"([\w)\]]+)\.{name}\b( = )?", line)}
    return found.pop()[1] != "" if len(found) == 1 and "self." + name in line else None

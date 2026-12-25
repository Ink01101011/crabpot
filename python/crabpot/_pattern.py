# crabpot runtime submodule `_pattern` (J105-RTS): the guards and walks of destructuring patterns (nested, open, empty, a rest), as V8

# reads them, with V8's TypeError texts.
# Moved out of the core unchanged (owner ruling 2026-12-22 "core limit": core <= 455,000 B source); a program loads
# this file only when one of these helpers runs. Every name here is also a name of the core (`__all__`).
from .runtime import (  # noqa: F401
    _JS_GENERATOR_TYPE,
    _JS_ITER_TYPES,
    _JS_UNDEFINED,
    _JsMap,
    _JsSet,
    _JsTypeError,
    _js_b_StopIteration,
    _js_b_next,
    _js_destructure,
    _js_destructure_param,
    _js_destructure_rest,
    _js_get,
    _js_iterable,
    _js_not_iterable,
    _js_rf_iterable,
    _js_str,
    _mypyc_attr,
)

__all__ = [
    "_js_read_guard",
    "_JsPatternWalk",
    "_js_iterable_guard",
    "_js_null_guard",
    "_js_iterable_named",
    "_js_pattern_walk",
    "_js_pattern_next",
    "_js_pattern_rest",
    "_JsPatternIter",
    "_js_destructure_nested",
    "_js_destructure_empty",
    "_js_nested_not_iterable",
    "_js_destructure_open",
]


def _js_read_guard(value, key):
    """J105-EX1: an object pattern (nested, or whose first property has a default) given `null` /
    `undefined`: V8's TypeError, worded as the read of its first `key` (`_js_get`'s sentence), before
    any key or target of the pattern is evaluated."""
    if value is None or value is _JS_UNDEFINED:
        _js_get(value, key)


class _JsPatternWalk:
    """J105-EX1: the iterator an array assignment pattern steps one element at a time
    (`_js_pattern_next`, `_js_pattern_rest`): an array read live by index (a write of an earlier
    element is seen; once past its end it stays done), a string by code point, a Map, Set or
    iterator lazily; once done, every step reads `undefined` without another call."""

    __slots__ = ("items", "at", "walk")

    def __init__(self, items, walk):
        self.items = items
        self.at = 0
        self.walk = walk


def _js_iterable_guard(value, text):
    """J105-EX1: an array pattern that is a property of an assignment's own object pattern
    (`({ a: [b] } = s)`), given what does not iterate: V8's TypeError worded with the object
    pattern's source text (`text`; None when the subset does not model how V8 prints it, which
    raises the subset's refusal), not by the value's kind."""
    if isinstance(value, (list, str, _JsMap, _JsSet, _JS_ITER_TYPES)) or _js_rf_iterable(value):
        return
    try:
        _js_not_iterable(value)
    except _JsTypeError:
        # A kind V8 does not iterate: its sentence names the source instead.
        if text is None:
            raise TypeError(
                "crabpot: destructuring a value that does not iterate, from this expression, is outside the subset"
            ) from None
        if value is None or value is _JS_UNDEFINED:
            raise _JsTypeError(
                f"Cannot destructure property 'Symbol(Symbol.iterator)' of '{text}' as it is {_js_str(value)}."
            ) from None
        raise _JsTypeError(
            f"{text} is not iterable (cannot read property Symbol(Symbol.iterator))"
        ) from None


def _js_null_guard(value):
    """J105-EXX: a nested object pattern V8 words without a key (deeper than the assignment's own
    pattern, or a rest only) given `null` / `undefined`: `Cannot read properties of null`."""
    if value is None or value is _JS_UNDEFINED:
        raise _JsTypeError(f"Cannot read properties of {_js_str(value)}")


def _js_iterable_named(value, text):
    """J105-EXX: an array pattern with a default that is a binding or a member chain, given what
    does not iterate: V8 names the default (`n is not iterable`), applied or not; `text` None (a
    default whose text the subset does not model) raises the subset's refusal."""
    if isinstance(value, (list, str, _JsMap, _JsSet, _JS_ITER_TYPES)) or _js_rf_iterable(value):
        return
    try:
        _js_not_iterable(value)
    except _JsTypeError:
        if text is None:
            raise TypeError(
                "crabpot: destructuring a value that does not iterate, from this default, is outside the subset"
            ) from None
        raise _JsTypeError(f"{text} is not iterable") from None


def _js_pattern_walk(value):
    """J105-EX1: `_JsPatternWalk` over `value`; what does not iterate raises V8's TypeError as
    `_js_destructure` does."""
    if isinstance(value, list):
        return _JsPatternWalk(value, None)
    if isinstance(value, (str, _JsMap, _JsSet, _JS_ITER_TYPES)):
        return _JsPatternWalk(None, iter(value))
    if _js_rf_iterable(value):
        return _JsPatternWalk(None, iter(_js_iterable(value)))
    _js_not_iterable(value)
    raise TypeError("crabpot: destructuring this value is outside the subset")


def _js_pattern_next(walk):
    """J105-EX1: one IteratorStep of an array pattern: the next item, or `undefined` once done."""
    items = walk.items
    if items is not None:
        at = walk.at
        if at < len(items):
            walk.at = at + 1
            return items[at]
        walk.items = None
        return _JS_UNDEFINED
    if walk.walk is None:
        return _JS_UNDEFINED
    try:
        return _js_b_next(walk.walk)
    except _js_b_StopIteration:
        walk.walk = None
        return _JS_UNDEFINED


def _js_pattern_rest(walk):
    """J105-EX1: `...rest` of an array pattern: a new array of every item left, stepped as JS
    steps them (an array read live by index)."""
    out = []
    items = walk.items
    if items is not None:
        while walk.at < len(items):
            out.append(items[walk.at])
            walk.at += 1
        walk.items = None
        return out
    if walk.walk is not None:
        out.extend(walk.walk)
        walk.walk = None
    return out


@_mypyc_attr(native_class=False)
class _JsPatternIter:
    """J105-SC1: an array pattern with a default or a nested pattern, stepped as V8 steps it: one
    `next` per element, each element's default or nested pattern done before the next `next` (a
    default may change the array, a generator may change what a default reads). An array is read
    by index against its live length, as V8's array iterator reads it. `close` is V8's
    IteratorClose: a generator left before its end is closed (its `finally` runs)."""

    __slots__ = ("_js_list", "_js_at", "_js_walk", "_js_done")

    def __init__(self, value):
        self._js_list = value if isinstance(value, list) else None
        self._js_at = 0
        self._js_walk = None if self._js_list is not None else iter(value)
        self._js_done = False

    def step(self):
        if self._js_done:
            return _JS_UNDEFINED
        items = self._js_list
        if items is not None:
            if self._js_at < len(items):
                self._js_at += 1
                return items[self._js_at - 1]
            self._js_done = True
            return _JS_UNDEFINED
        try:
            return _js_b_next(self._js_walk)
        except _js_b_StopIteration:
            self._js_done = True
            return _JS_UNDEFINED

    def rest(self):
        out = []
        while True:
            item = self.step()
            if self._js_done:
                return out
            out.append(item)

    def close(self):
        if not self._js_done and type(self._js_walk) is _JS_GENERATOR_TYPE:
            self._js_walk.close()
        self._js_done = True


def _js_destructure_nested(value, count, rest=False, text=None, how=None):
    """J105-SC1: `_js_destructure` for an array pattern nested in an object pattern, where V8
    words a value that does not iterate as `_js_nested_not_iterable` says (J105-SCX)."""
    if isinstance(value, (list, str, _JsMap, _JsSet, _JS_ITER_TYPES)) or _js_rf_iterable(value):
        if rest:
            return _js_destructure_rest(value, count)
        return _js_destructure(value, count)
    _js_nested_not_iterable(value, text, how)


def _js_destructure_empty(value):
    """J105-SCX (SCR m1): an empty object pattern nested in a nested object pattern (or in an
    array pattern's object element), given `null` / `undefined`: V8 words it as a property read
    with no property."""
    if value is None or value is _JS_UNDEFINED:
        raise _JsTypeError(f"Cannot read properties of {_js_str(value)}")


def _js_nested_not_iterable(value, text, how):
    """J105-SCX (SCR m1, m3): V8's TypeError for a nested array pattern's value that does not
    iterate. Directly in a declaration's object pattern it is worded with the initializer's
    source `text`; in a parameter's (`how == "param"`), `null` / `undefined` by its kind; deeper
    (`how == "deep"`) and in a parameter, any other value by its kind (`_js_destructure`). The
    rest (`how` None, or `null` / `undefined` deeper) is a run-time refusal."""
    nullish = value is None or value is _JS_UNDEFINED
    if how == "forof":
        raise _JsTypeError(".for is not iterable")
    if text is not None:
        if nullish:
            raise _JsTypeError(
                f"Cannot destructure property 'Symbol(Symbol.iterator)' of '{text}' as it is"
                f" {_js_str(value)}."
            )
        raise _JsTypeError(f"{text} is not iterable (cannot read property Symbol(Symbol.iterator))")
    if nullish and how == "param":
        what = "undefined" if value is _JS_UNDEFINED else "object null"
        raise _JsTypeError(
            f"Cannot destructure property 'Symbol(Symbol.iterator)' of '{what}' as it is"
            f" {_js_str(value)}."
        )
    if not nullish and how is not None:
        _js_destructure(value, 0)
    raise TypeError(
        "crabpot: an array pattern nested in an object pattern, given a value that does not"
        " iterate, is outside the subset"
    )


def _js_destructure_open(value, text=None, call=False, param=None, nested=False, how=None):
    """J105-SC1: the iteration an array pattern with a default or a nested pattern steps
    (`_JsPatternIter`), or V8's TypeError for a value that does not iterate, worded as
    `_js_destructure` words a declaration's (`text`, `call`) or, for a parameter (`param` is
    whether an object pattern parameter comes before it), as `_js_destructure_param` does."""
    if isinstance(value, (list, str, _JsMap, _JsSet, _JS_ITER_TYPES)):
        return _JsPatternIter(value)
    if _js_rf_iterable(value):
        return _JsPatternIter(iter(_js_iterable(value)))
    if nested:
        _js_nested_not_iterable(value, text, how)
    if param is not None:
        _js_destructure_param(value, 0, param)
    _js_destructure(value, 0, text, call)
    raise TypeError("crabpot: destructuring this value is outside the subset")

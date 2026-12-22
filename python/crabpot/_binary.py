# crabpot runtime submodule `_binary` (J105-VR3, C12a core): binary data as Node 26.13 answers it. An `ArrayBuffer`
# is a fixed-length `bytearray`; a `Uint8Array` or `Uint32Array` is a view over one (a byte offset and an element
# count, read and written through a `memoryview`, native byte order as V8's); every element write converts the value
# as JS does (ToNumber, then ToUint8 or ToUint32). The core reaches these values only through `_JsViewBase`'s
# methods (docs/compiler/architecture.md, "`_binary`"), and a program loads this file only when a row's helper
# here makes one. Every name here is also a name of the core (`__all__`).
from .runtime import (  # noqa: F401
    _JS_BYTES,
    _JS_UNDEFINED,
    _Final,
    _js_array_from,
    _js_b_bytearray,
    _js_b_map,
    _js_b_memoryview,
    _js_get,
    _js_importlib,
    _js_len,
    _js_loosen,
    _js_num_str,
    _js_outside,
    _js_slice_bound,
    _js_str,
    _js_to_integer,
    _js_to_number,
    _js_to_primitive,
    _js_truthy,
    _JsBigInt,
    _JsError,
    _JsRangeError,
    _JsSet,
    _JsTypedBase,
    _JsTypeError,
    _JsViewBase,
    _mypyc_attr,
)

__all__ = [
    "_JS_BIN_LIMIT",
    "_JS_BIN_INDEX_MAX",
    "_js_bin_number",
    "_js_bin_index",
    "_js_bin_key",
    "_JsBinArrayBuffer",
    "_js_bin_buffer",
    "_JsBinTyped",
    "_JsBinUint8Array",
    "_JsBinUint32Array",
    "_js_bin_array_like",
    "_js_bin_typed_items",
    "_js_bin_length_error",
    "_js_bin_typed_new",
    "_js_bin_typed_view",
    "_js_bin_uint8array_new",
    "_js_bin_uint32array_new",
    "_js_bin_typed_from",
    "_js_bin_uint8array_from",
    "_js_bin_uint32array_from",
    "_js_bin_typed_of",
    "_js_bin_uint8array_of",
    "_js_bin_uint32array_of",
    "_js_bin_arraybuffer_error",
    "_js_bin_arraybuffer_new",
    "_js_bin_is_view",
    "_JS_BIN_DATAVIEW_TYPES",
    "_js_bin_dataview_offset_error",
    "_JsBinDataView",
    "_js_bin_dataview_new",
    "_JS_BIN_RANDOM_LIMIT",
    "_JsBinQuotaExceededError",
    "_JsBinTypeMismatchError",
    "_js_bin_get_random_values",
    "_JsBinCrypto",
    "_JS_BIN_CRYPTO",
]

# The most bytes one buffer may hold in the subset (Node allocates more; past this the subset stops loudly rather
# than exhaust the host).
_JS_BIN_LIMIT: _Final = 2**28
_JS_BIN_INDEX_MAX: _Final = 2**53 - 1


def _js_bin_number(value):
    """ToNumber after ToPrimitive (a BigInt is Node's TypeError, an object its `valueOf` / `toString`)."""
    if type(value) is int:
        return value
    return _js_to_number(_js_to_primitive(value))


def _js_bin_index(value, error):
    """ToIndex: `undefined` is 0, else ToIntegerOrInfinity, which must lie in [0, 2**53 - 1], else `error(n)` (the
    RangeError to raise, given that integer) is raised. A value that is not a primitive is refused: V8 prints the
    argument itself in some of these messages, which the subset does not model for an object."""
    if value is _JS_UNDEFINED:
        return 0
    if isinstance(value, (list, dict)) or isinstance(value, _JsViewBase):
        raise TypeError("crabpot: an object as a length or an offset of binary data is outside the subset")
    n = _js_to_integer(value)
    if n < 0 or n > _JS_BIN_INDEX_MAX:
        raise error(n)
    return int(n)


def _js_bin_key(key):
    """A typed array's property key: the element index (an int >= 0) for a canonical numeric key that is an
    integer, -1 for any other canonical numeric key (`'1.5'`, `'-0'`, `'NaN'`, a negative number: no element, so a
    read is `undefined` and a write is dropped), None for an ordinary key (`'length'`, `'foo'`)."""
    kind = type(key)
    if kind is int:
        return key if key >= 0 else -1
    if kind is float:
        if key == key and key.is_integer():
            return int(key) if key >= 0 else -1
        return -1
    if kind is not str:
        return None
    if key.isdigit() and key.isascii() and (key == "0" or key[0] != "0"):
        return int(key)
    if key == "-0":
        return -1
    n = _js_to_number(key)
    if _js_num_str(n) != key:
        return None
    if n == n and float(n).is_integer() and n >= 0:
        return int(n)
    return -1


@_mypyc_attr(native_class=False)
class _JsBinArrayBuffer(_JsViewBase):
    """An `ArrayBuffer`: `_js_data`, a `bytearray` of fixed length that views share."""

    __slots__ = ("_js_data",)
    _js_kind = "ArrayBuffer"

    def __init__(self, size):
        self._js_data = _js_b_bytearray(size)

    def _js_read(self, key):
        if key == "byteLength":
            return len(self._js_data)
        raise TypeError(f"crabpot: reading {_js_str(key)!r} of an ArrayBuffer is outside the subset")

    def _js_write(self, key, value):
        raise TypeError(f"crabpot: assigning {_js_str(key)!r} of an ArrayBuffer is outside the subset")

    def _js_method(self, key):
        raise TypeError(f"crabpot: calling {_js_str(key)!r} of an ArrayBuffer is outside the subset")

    def _js_text(self):
        return "[object ArrayBuffer]"

    def _js_keys(self):
        return []

    def _js_json_text(self):
        return "{}"

    def _js_slice(self, start, end):
        """`.slice(start, end)`: a new ArrayBuffer holding a copy of those bytes (bounds as Array's slice)."""
        total = len(self._js_data)
        lo = _js_slice_bound(start, total, 0)
        hi = max(lo, _js_slice_bound(end, total, total))
        out = _js_bin_buffer(hi - lo)
        out._js_data[:] = self._js_data[lo:hi]
        return out


def _js_bin_buffer(size):
    """A new zero-filled ArrayBuffer of `size` bytes; past `_JS_BIN_LIMIT` the subset stops loudly."""
    if size > _JS_BIN_LIMIT:
        raise TypeError(f"crabpot: a buffer of more than {_JS_BIN_LIMIT} bytes is outside the subset")
    return _JsBinArrayBuffer(size)


@_mypyc_attr(native_class=False)
class _JsBinTyped(_JsTypedBase):
    """A typed array: `_js_buffer` (an ArrayBuffer), `_js_offset` (bytes), `_js_length` (elements) and `_js_view`,
    a `memoryview` of exactly its bytes, cast to its element format, through which every element is read and
    written. Its class says the element: `_js_kind` (the JS name), `_js_size` (bytes), `_js_format` (`B` or `I`)
    and `_js_modulo` (2**8 or 2**32)."""

    __slots__ = ("_js_buffer", "_js_offset", "_js_length", "_js_view")
    _js_kind = "TypedArray"
    _js_size = 1
    _js_format = "B"
    _js_modulo = 256

    def __init__(self, buffer, offset, length):
        self._js_buffer = buffer
        self._js_offset = offset
        self._js_length = length
        view = _js_b_memoryview(buffer._js_data)[offset : offset + length * self._js_size]
        self._js_view = view if self._js_format == "B" else view.cast(self._js_format)

    def _js_convert(self, value):
        """ToUint8 / ToUint32 of ToNumber(value): NaN and the infinities are 0, a fraction truncates toward
        zero, the rest is taken modulo 2**8 or 2**32 (Python's `%` is never negative for a positive modulus)."""
        if type(value) is int and 0 <= value < self._js_modulo:
            return value
        n = _js_bin_number(value)
        if n != n or n - n != 0:
            return 0
        return int(n) % self._js_modulo

    def __iter__(self):
        # `for ... of` reads each element when it reaches it (the length is fixed).
        view = self._js_view
        for index in range(self._js_length):
            yield view[index]

    def _js_read(self, key):
        index = _js_bin_key(key)
        if index is not None:
            return self._js_view[index] if 0 <= index < self._js_length else _JS_UNDEFINED
        if key == "length":
            return self._js_length
        if key == "byteLength":
            return self._js_length * self._js_size
        if key == "byteOffset":
            return self._js_offset
        if key == "buffer":
            return self._js_buffer
        if key == "BYTES_PER_ELEMENT":
            return self._js_size
        raise TypeError(f"crabpot: reading {_js_str(key)!r} of a {self._js_kind} is outside the subset")

    def _js_write(self, key, value):
        index = _js_bin_key(key)
        if index is None:
            raise TypeError(f"crabpot: assigning {_js_str(key)!r} of a {self._js_kind} is outside the subset")
        # The value is converted first, as V8 does, even when the index is outside the array (then dropped).
        number = self._js_convert(value)
        if 0 <= index < self._js_length:
            self._js_view[index] = number

    def _js_method(self, key):
        raise TypeError(f"crabpot: calling {_js_str(key)!r} of a {self._js_kind} is outside the subset")

    def _js_text(self):
        return ",".join(_js_b_map(str, self._js_view))

    def _js_keys(self):
        return [str(index) for index in range(self._js_length)]

    def _js_json_text(self):
        return "{" + ",".join(f'"{index}":{value}' for index, value in enumerate(self._js_view)) + "}"

    def _js_slice(self, start, end):
        """`.slice(start, end)`: a new typed array of the same kind holding a copy (bounds as Array's slice)."""
        lo = _js_slice_bound(start, self._js_length, 0)
        hi = _js_slice_bound(end, self._js_length, self._js_length)
        count = max(hi - lo, 0)
        out = type(self)(_js_bin_buffer(count * self._js_size), 0, count)
        out._js_view[:] = self._js_view[lo : lo + count]
        return out

    def _js_subarray(self, start, end):
        """`.subarray(begin, end)`: a view of the same kind over the same buffer (bounds as Array's slice)."""
        lo = _js_slice_bound(start, self._js_length, 0)
        hi = _js_slice_bound(end, self._js_length, self._js_length)
        return type(self)(self._js_buffer, self._js_offset + lo * self._js_size, max(hi - lo, 0))

    def _js_set_from(self, source, offset):
        """`.set(source, offset)`: the offset is ToIntegerOrInfinity (negative or past the room left is Node's
        RangeError), then the source's elements are converted into this array; a typed array source is read
        whole first (so an overlapping view copies as JS does), any other is array-like (ToObject: `null` and
        `undefined` throw). Answers `undefined`."""
        at = _js_to_integer(offset) if offset is not _JS_UNDEFINED else 0
        if at < 0 or at - at != 0:
            raise _JsRangeError("offset is out of bounds")
        if isinstance(source, _JsBinTyped):
            items = list(source._js_view)
        else:
            items = _js_bin_array_like(source)
        if len(items) + at > self._js_length:
            raise _JsRangeError("offset is out of bounds")
        view = self._js_view
        for index, value in enumerate(items):
            view[at + index] = self._js_convert(value)
        return _JS_UNDEFINED

    def _js_fill(self, value, start, end):
        """`.fill(value, start, end)`: the value converted once, then written from `start` to `end` (bounds as
        Array's slice); the array itself is the answer."""
        number = self._js_convert(value)
        lo = _js_slice_bound(start, self._js_length, 0)
        hi = _js_slice_bound(end, self._js_length, self._js_length)
        view = self._js_view
        for index in range(lo, hi):
            view[index] = number
        return self


@_mypyc_attr(native_class=False)
class _JsBinUint8Array(_JsBinTyped):
    __slots__ = ()
    _js_kind = "Uint8Array"
    _js_size = 1
    _js_format = "B"
    _js_modulo = 256


@_mypyc_attr(native_class=False)
class _JsBinUint32Array(_JsBinTyped):
    __slots__ = ()
    _js_kind = "Uint32Array"
    _js_size = 4
    _js_format = "I"
    _js_modulo = 2**32


def _js_bin_array_like(source):
    """The elements `.set` reads from a source that is not a typed array: ToObject (`null` / `undefined` throw),
    then LengthOfArrayLike and each index: a list's items (a hole is `undefined`), a string's code units, a plain
    object's `length` and index keys; a number or boolean has none. Anything else is outside the subset."""
    if source is None or source is _JS_UNDEFINED:
        raise _JsTypeError("Cannot convert undefined or null to object")
    if isinstance(source, list):
        return list(source)
    if isinstance(source, str):
        return [_js_get(source, index) for index in range(_js_len(source))]
    if isinstance(source, (bool, int, float)):
        return []
    if type(source) is dict:
        count = _js_to_integer(_js_get(source, "length"))
        count = int(min(max(count, 0), _JS_BIN_INDEX_MAX))
        if count > _JS_BIN_LIMIT:
            raise TypeError("crabpot: a source this long for .set is outside the subset")
        return [_js_get(source, str(index)) for index in range(count)]
    raise TypeError(f"crabpot: .set from a {type(source).__name__} is outside the subset")


def _js_bin_typed_items(source):
    """The elements a typed array is made from when its constructor's first argument is an object that is neither
    an ArrayBuffer nor a typed array: an array's items, a Set's, or a plain object's as an array-like (`length`,
    then each index)."""
    if isinstance(source, list):
        return list(source)
    if isinstance(source, _JsSet):
        return list(source)
    if type(source) is dict:
        return _js_array_from(source)
    raise TypeError(f"crabpot: a typed array made from a {type(source).__name__} is outside the subset")


def _js_bin_length_error(value):
    """V8's RangeError for a bad typed array length: it prints the argument as it was given."""

    def error(_n):
        return _JsRangeError(f"Invalid typed array length: {_js_str(value)}")

    return error


def _js_bin_typed_new(cls, args):
    """`new Uint8Array(...)` / `new Uint32Array(...)`: no argument or a primitive is a length (ToIndex: `'3'` is 3,
    `'x'` and `null` are 0, a negative one or one past 2**53 - 1 is V8's RangeError); an ArrayBuffer is viewed
    (an offset that is a multiple of the element size, an optional length, both checked as V8 checks them); a
    typed array is copied with each element converted; an array, a Set or an array-like object gives the
    elements, converted."""
    first = args[0] if args else _JS_UNDEFINED
    if isinstance(first, _JsBinArrayBuffer):
        offset = args[1] if len(args) > 1 else _JS_UNDEFINED
        return _js_bin_typed_view(cls, first, offset, args[2] if len(args) > 2 else _JS_UNDEFINED)
    if isinstance(first, _JsBinTyped):
        items = list(first._js_view)
    elif isinstance(first, (list, dict, _JsSet)):
        items = _js_bin_typed_items(first)
    elif first is None or first is _JS_UNDEFINED or isinstance(first, (bool, int, float, str, _JsBigInt)):
        # A length (ToIndex; a BigInt is its TypeError).
        count = _js_bin_index(first, _js_bin_length_error(first))
        return cls(_js_bin_buffer(count * cls._js_size), 0, count)
    else:
        raise TypeError(f"crabpot: a typed array made from a {type(first).__name__} is outside the subset")
    out = cls(_js_bin_buffer(len(items) * cls._js_size), 0, len(items))
    view = out._js_view
    for index, value in enumerate(items):
        view[index] = out._js_convert(value)
    return out


def _js_bin_typed_view(cls, buffer, offset, length):
    """`new Uint32Array(buffer, offset, length)`, in V8's order and words."""
    size = cls._js_size
    kind = cls._js_kind

    def start_error(_n):
        return _JsRangeError(f"Start offset {_js_str(offset)} is outside the bounds of the buffer")

    start = _js_bin_index(offset, start_error)
    if start % size:
        raise _JsRangeError(f"start offset of {kind} should be a multiple of {size}")
    total = len(buffer._js_data)
    if length is _JS_UNDEFINED:
        if total % size:
            raise _JsRangeError(f"byte length of {kind} should be a multiple of {size}")
        if start > total:
            raise start_error(start)
        return cls(buffer, start, (total - start) // size)
    count = _js_bin_index(length, _js_bin_length_error(length))
    if start + count * size > total:
        raise _js_bin_length_error(length)(count)
    return cls(buffer, start, count)


def _js_bin_uint8array_new(*args):
    """`new Uint8Array(...)` (`_js_bin_typed_new`)."""
    return _js_bin_typed_new(_JsBinUint8Array, args)


def _js_bin_uint32array_new(*args):
    """`new Uint32Array(...)` (`_js_bin_typed_new`)."""
    return _js_bin_typed_new(_JsBinUint32Array, args)


def _js_bin_typed_from(cls, source, map_fn):
    """`Uint8Array.from(source, mapFn)`: the source's values as `Array.from` reads them (an iterable by its
    iterator, a string by code point, an array-like by index; `null` / `undefined` throw), then `mapFn(value,
    index)` of each when given, each converted into the new array."""
    if map_fn is not _JS_UNDEFINED and not callable(map_fn):
        raise TypeError("crabpot: a typed array's from() with a mapFn that is not a function is outside the subset")
    items = _js_array_from(source)
    out = cls(_js_bin_buffer(len(items) * cls._js_size), 0, len(items))
    view = out._js_view
    call = None if map_fn is _JS_UNDEFINED else _js_loosen(map_fn, 2)
    for index, value in enumerate(items):
        view[index] = out._js_convert(value if call is None else call(value, index))
    return out


def _js_bin_uint8array_from(source, map_fn=_JS_UNDEFINED):
    """`Uint8Array.from(source, mapFn)` (`_js_bin_typed_from`)."""
    return _js_bin_typed_from(_JsBinUint8Array, source, map_fn)


def _js_bin_uint32array_from(source, map_fn=_JS_UNDEFINED):
    """`Uint32Array.from(source, mapFn)` (`_js_bin_typed_from`)."""
    return _js_bin_typed_from(_JsBinUint32Array, source, map_fn)


def _js_bin_typed_of(cls, items):
    out = cls(_js_bin_buffer(len(items) * cls._js_size), 0, len(items))
    view = out._js_view
    for index, value in enumerate(items):
        view[index] = out._js_convert(value)
    return out


def _js_bin_uint8array_of(*items):
    """`Uint8Array.of(...items)`: each item converted, in order."""
    return _js_bin_typed_of(_JsBinUint8Array, items)


def _js_bin_uint32array_of(*items):
    """`Uint32Array.of(...items)`: each item converted, in order."""
    return _js_bin_typed_of(_JsBinUint32Array, items)


def _js_bin_arraybuffer_error(_n):
    return _JsRangeError("Invalid array buffer length")


def _js_bin_arraybuffer_new(length=_JS_UNDEFINED):
    """`new ArrayBuffer(length)`: ToIndex of the length (`'3'` is 3, 1.5 is 1, a negative one or one past
    2**53 - 1 is V8's RangeError), zero-filled; past `_JS_BIN_LIMIT` bytes it is refused."""
    return _js_bin_buffer(_js_bin_index(length, _js_bin_arraybuffer_error))


def _js_bin_is_view(value=_JS_UNDEFINED):
    """`ArrayBuffer.isView(value)`: true for a typed array, a DataView and a Buffer (a Uint8Array in Node)."""
    return isinstance(value, (_JsBinTyped, _JsBinDataView)) or isinstance(value, _JS_BYTES)


# A DataView's element types: the name after `get` / `set`, its size in bytes and whether it is signed. The
# float and BigInt ones are outside the subset (refused by name).
_JS_BIN_DATAVIEW_TYPES: _Final = {
    "Int8": (1, True),
    "Uint8": (1, False),
    "Int16": (2, True),
    "Uint16": (2, False),
    "Int32": (4, True),
    "Uint32": (4, False),
    # J105-BI1: the BigInt element types (a getter answers a BigInt, a setter takes ToBigInt).
    "BigInt64": (8, True),
    "BigUint64": (8, False),
}


def _js_bin_dataview_offset_error(_n):
    return _JsRangeError("Offset is outside the bounds of the DataView")


@_mypyc_attr(native_class=False)
class _JsBinDataView(_JsViewBase):
    """A `DataView`: `_js_buffer` (an ArrayBuffer), `_js_offset` and `_js_length` (bytes). Its integer getters and
    setters (`_JS_BIN_DATAVIEW_TYPES`) read and write the buffer's bytes big-endian unless the last argument is
    truthy, in the spec's order: ToIndex of the offset, then (a setter) ToNumber of the value, then ToBoolean of
    the endianness, then the bounds."""

    __slots__ = ("_js_buffer", "_js_offset", "_js_length")
    _js_kind = "DataView"

    def __init__(self, buffer, offset, length):
        self._js_buffer = buffer
        self._js_offset = offset
        self._js_length = length

    def _js_read(self, key):
        if key == "byteLength":
            return self._js_length
        if key == "byteOffset":
            return self._js_offset
        if key == "buffer":
            return self._js_buffer
        raise TypeError(f"crabpot: reading {_js_str(key)!r} of a DataView is outside the subset")

    def _js_write(self, key, value):
        raise TypeError(f"crabpot: assigning {_js_str(key)!r} of a DataView is outside the subset")

    def _js_method(self, key):
        spec = _JS_BIN_DATAVIEW_TYPES.get(key[3:]) if isinstance(key, str) and key[:3] in ("get", "set") else None
        if spec is None:
            raise TypeError(f"crabpot: calling {_js_str(key)!r} of a DataView is outside the subset")
        size, signed = spec
        data = self._js_buffer._js_data
        base = self._js_offset
        length = self._js_length

        if key[0] == "g":

            def get(offset=_JS_UNDEFINED, little=_JS_UNDEFINED, *_rest):
                index = _js_bin_index(offset, _js_bin_dataview_offset_error)
                order = "little" if _js_truthy(little) else "big"
                if index + size > length:
                    raise _js_bin_dataview_offset_error(index)
                start = base + index
                number = int.from_bytes(data[start : start + size], order, signed=signed)
                return _JsBigInt(number) if size == 8 else number

            return get

        def put(offset=_JS_UNDEFINED, value=_JS_UNDEFINED, little=_JS_UNDEFINED, *_rest):
            index = _js_bin_index(offset, _js_bin_dataview_offset_error)
            if size == 8:
                # J105-BI1: ToBigInt of the value (a number is V8's TypeError), modulo 2**64.
                number = _JsBigInt._js_of(value).value % (1 << 64)
            else:
                n = _js_bin_number(value)
                number = 0 if n != n or n - n != 0 else int(n) % (1 << (8 * size))
            order = "little" if _js_truthy(little) else "big"
            if index + size > length:
                raise _js_bin_dataview_offset_error(index)
            start = base + index
            data[start : start + size] = number.to_bytes(size, order)
            return _JS_UNDEFINED

        return put

    def _js_text(self):
        return "[object DataView]"

    def _js_keys(self):
        return []

    def _js_json_text(self):
        return "{}"


def _js_bin_dataview_new(buffer=_JS_UNDEFINED, offset=_JS_UNDEFINED, length=_JS_UNDEFINED):
    """`new DataView(buffer, offset, length)` in V8's order and words: the buffer must be an ArrayBuffer (a
    TypeError), the offset ToIndex and within the buffer, the length ToIndex (or the rest of the buffer) and
    within it (RangeErrors that print the integer)."""
    if not isinstance(buffer, _JsBinArrayBuffer):
        raise _JsTypeError("First argument to DataView constructor must be an ArrayBuffer")

    def start_error(n):
        return _JsRangeError(f"Start offset {_js_num_str(n)} is outside the bounds of the buffer")

    def length_error(n):
        return _JsRangeError(f"Invalid DataView length {_js_num_str(n)}")

    start = _js_bin_index(offset, start_error)
    total = len(buffer._js_data)
    if start > total:
        raise start_error(start)
    if length is _JS_UNDEFINED:
        return _JsBinDataView(buffer, start, total - start)
    count = _js_bin_index(length, length_error)
    if start + count > total:
        raise length_error(count)
    return _JsBinDataView(buffer, start, count)


# `crypto.getRandomValues` fills at most this many bytes in one call (WebCrypto's limit, Node's QuotaExceededError).
_JS_BIN_RANDOM_LIMIT: _Final = 65536


@_mypyc_attr(native_class=False)
class _JsBinQuotaExceededError(_JsError):
    """The error `crypto.getRandomValues` throws for more than 65,536 bytes: in Node 26 its constructor and `name`
    are `QuotaExceededError` (a DOMException subclass), `code` 22, `quota` and `requested` null."""

    _js_name = "QuotaExceededError"
    _js_own = frozenset({"code", "quota", "requested"})
    name = "QuotaExceededError"
    code = 22
    quota = None
    requested = None


@_mypyc_attr(native_class=False)
class _JsBinTypeMismatchError(_JsError):
    """The `DOMException` `crypto.getRandomValues` throws for a view that is not an integer typed array (a
    DataView): `name` `TypeMismatchError`, `code` 17."""

    _js_name = "DOMException"
    _js_own = frozenset({"code"})
    name = "TypeMismatchError"
    code = 17


def _js_bin_get_random_values(view):
    """`crypto.getRandomValues(view)`: fills a Uint8Array, a Uint32Array or a Buffer with random bytes (the host's
    `os.urandom`) and answers the same view. More than 65,536 bytes is Node's QuotaExceededError, a DataView its
    TypeMismatchError; anything else that is not a view (Node's ERR_INVALID_ARG_TYPE TypeError) and a read-only
    Buffer are refused."""
    if isinstance(view, _JsBinDataView):
        raise _JsBinTypeMismatchError("The data argument must be an integer-type TypedArray")
    if isinstance(view, _JsBinTyped):
        count = view._js_length * view._js_size
        if count > _JS_BIN_RANDOM_LIMIT:
            raise _JsBinQuotaExceededError("The requested length exceeds 65,536 bytes")
        start = view._js_offset
        view._js_buffer._js_data[start : start + count] = _js_importlib.import_module("os").urandom(count)
        return view
    if isinstance(view, _js_b_bytearray) or isinstance(view, _js_b_memoryview) and not view.readonly and view.format == "B":
        count = len(view)
        if count > _JS_BIN_RANDOM_LIMIT:
            raise _JsBinQuotaExceededError("The requested length exceeds 65,536 bytes")
        view[:] = _js_importlib.import_module("os").urandom(count)
        return view
    raise TypeError("crabpot: crypto.getRandomValues of anything but a typed array or a writable Buffer is outside the subset")


@_mypyc_attr(native_class=False)
class _JsBinCrypto(_JsViewBase):
    """`crypto` (and `globalThis.crypto`): one object whose `getRandomValues` is called where it is read; every
    other property, and reading that one as a value, is refused."""

    __slots__ = ()
    _js_kind = "Crypto"

    def _js_read(self, key):
        raise TypeError(f"crabpot: reading {_js_str(key)!r} of crypto is outside the subset")

    def _js_write(self, key, value):
        raise TypeError(f"crabpot: assigning {_js_str(key)!r} of crypto is outside the subset")

    def _js_method(self, key):
        if key != "getRandomValues":
            raise TypeError(f"crabpot: calling {_js_str(key)!r} of crypto is outside the subset")

        def get_random_values(*args):
            if len(args) != 1:
                raise TypeError("crabpot: crypto.getRandomValues with other than one argument is outside the subset")
            return _js_bin_get_random_values(args[0])

        return get_random_values

    def _js_text(self):
        return "[object Crypto]"

    def _js_keys(self):
        return []

    def _js_json_text(self):
        return "{}"


_JS_BIN_CRYPTO: _Final = _JsBinCrypto()

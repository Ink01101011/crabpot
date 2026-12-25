# crabpot runtime submodule `_binary`: its base64 decoder is ported from simdutf 7.7.0, MIT:
# Copyright 2021 The simdutf authors
# Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated
# documentation files (the "Software"), to deal in the Software without restriction, including without limitation the
# rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to
# permit persons to whom the Software is furnished to do so, subject to the following conditions: The above copyright
# notice and this permission notice shall be included in all copies or substantial portions of the Software. THE
# SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE
# WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR
# COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR
# OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.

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
    _js_b_bytes,
    _js_base64,
    _js_code_units,
    _js_from_units,
    _JsMap,
    _js_b_map,
    _js_b_memoryview,
    _js_get,
    _js_importlib,
    _js_is_primitive,
    _js_len,
    _js_loosen,
    _js_num_str,
    _js_re,
    _js_slice_bound,
    _js_str,
    _js_to_integer,
    _js_to_number,
    _js_to_primitive,
    _js_truthy,
    _JsBigInt,
    _JsError,
    _JsRangeError,
    _JsSyntaxError,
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
    "_JS_BIN_POOL_SIZE",
    "_JS_BIN_POOL_BYTES",
    "_JS_BIN_POOL",
    "_JS_BIN_SIZE_MAX",
    "_JS_BIN_ENCODINGS",
    "_JS_BIN_HEX",
    "_JS_BIN_B64_ALPHABET",
    "_JS_BIN_B64_VALUES",
    "_JS_BIN_B64_ASCII",
    "_JsBinNodeTypeError",
    "_JsBinNodeRangeError",
    "_JsBinCodedTypeError",
    "_js_bin_node_error",
    "_js_bin_inspect_string",
    "_js_bin_received",
    "_js_bin_invalid_arg_type",
    "_js_bin_unknown_encoding",
    "_js_bin_separated",
    "_js_bin_encoding",
    "_js_bin_utf8",
    "_js_bin_low_bytes",
    "_js_bin_hex_bytes",
    "_js_bin_base64_bytes",
    "_js_bin_encode",
    "_js_bin_decode",
    "_js_bin_estimate",
    "_js_bin_pooled",
    "_js_bin_own_buffer",
    "_js_bin_empty_buffer",
    "_js_bin_from_string",
    "_js_bin_from_items",
    "_js_bin_out_of_bounds",
    "_js_bin_from_arraybuffer",
    "_js_bin_buffer_from",
    "_js_bin_size",
    "_js_bin_buffer_alloc_unsafe",
    "_js_bin_buffer_alloc_unsafe_slow",
    "_js_bin_fill",
    "_js_bin_offset",
    "_js_bin_buffer_alloc",
    "_js_bin_buffer_is_buffer",
    "_js_bin_range_to_string",
    "_JsBinBuffer",
    "_JS_BIN_BUFFER",
    "_JS_BIN_UINT8ARRAY",
    "_JS_BIN_B64_SPACE",
    "_JS_BIN_B64_ERR_CHAR",
    "_JS_BIN_B64_ERR_SINGLE",
    "_JS_BIN_B64_ERR_BITS",
    "_JS_BIN_B64_CODES",
    "_JS_BIN_B64_RUN",
    "_JS_BIN_B64_OK",
    "_JS_BIN_B64_CHAR",
    "_JS_BIN_B64_REMAINDER",
    "_JS_BIN_B64_BITS",
    "_JS_BIN_B64_SMALL",
    "_JS_BIN_B64_WORDS",
    "_js_bin_base64_options",
    "_js_bin_base64_maximal",
    "_js_bin_base64_find_end",
    "_js_bin_base64_tail",
    "_js_bin_base64_details",
    "_js_bin_base64_one_pass",
    "_js_bin_base64_decode",
    "_js_bin_base64_two_pass",
    "_js_bin_uint8array_from_base64",
    "_js_bin_unbound",
    "_JS_BIN_STATIC_READS",
    "_js_bin_static_read",
    "_JsBinTextEncoder",
    "_js_bin_textencoder_new",
    "_JS_BIN_UTF8_LABELS",
    "_JS_BIN_UTF16_LABELS",
    "_JsBinTextDecoder",
    "_JS_BIN_WHATWG_LABELS",
    "_js_bin_textdecoder_new",
    # J105-G1B (row 5): `node:crypto` `createHash`.
    "_JS_BIN_HASHES",
    "_JS_BIN_NODE_HASHES",
    "_JS_BIN_HASH_DATA",
    "_js_bin_finalized",
    "_JsBinCodedError",
    "_JsBinHash",
    "_js_bin_view_bytes",
    "_js_bin_create_hash",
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
        if key == "toBase64":
            # J105-BY1: only a Uint8Array (and a Buffer) has it
            return _JS_UNDEFINED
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
        elif isinstance(source, _JS_BYTES):
            items = list(source)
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

    def _js_read(self, key):
        # J105-BY1: `typeof bytes.toBase64 === 'function'` (a Uint8Array and a Buffer have it; a Uint32Array has not).
        if key == "toBase64":
            return self._js_method(key)
        return _JsBinTyped._js_read(self, key)

    def _js_method(self, key):
        if key == "toBase64":
            return self._js_to_base64
        return _JsBinTyped._js_method(self, key)

    def _js_to_base64(self, options=_JS_UNDEFINED, *_rest):
        """`bytes.toBase64(options)`: `alphabet` (`base64`, `base64url`) and `omitPadding`."""
        alphabet, _handling, omit = _js_bin_base64_options(options, True)
        text = _js_base64.b64encode(_js_b_bytes(self._js_view)).decode("ascii")
        if alphabet == "base64url":
            text = text.replace("+", "-").replace("/", "_")
        return text.rstrip("=") if omit else text

    def _js_bytes(self):
        return _js_b_bytes(self._js_view)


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
    if isinstance(source, _JsBinTyped):
        return list(source._js_view)
    if isinstance(source, _JS_BYTES):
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
    elif isinstance(first, _JS_BYTES):
        # J105-BY1: a Buffer a host handed over (`bytes`, `bytearray`, `memoryview`)
        items = list(first)
    elif isinstance(first, (list, dict, _JsSet)):
        items = _js_bin_typed_items(first)
    elif first is None or first is _JS_UNDEFINED or isinstance(first, (bool, int, float, str, _JsBigInt)):
        # A length (ToIndex; a BigInt is its TypeError).
        count = _js_bin_index(first, _js_bin_length_error(first))
        return cls(_js_bin_buffer(count * cls._js_size), 0, count)
    else:
        raise TypeError(f"crabpot: a typed array made from a {type(first).__name__} is outside the subset")
    return _js_bin_typed_of(cls, items)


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


def _js_bin_uint8array_from(source=_JS_UNDEFINED, map_fn=_JS_UNDEFINED, *_this):
    """`Uint8Array.from(source, mapFn)` (`_js_bin_typed_from`)."""
    return _js_bin_typed_from(_JsBinUint8Array, source, map_fn)


def _js_bin_uint32array_from(source=_JS_UNDEFINED, map_fn=_JS_UNDEFINED, *_this):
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


# ---------------------------------------------------------------- J105-BY1 (C12a): Buffer, TextEncoder,
# TextDecoder, Uint8Array.fromBase64 / toBase64. A `Buffer` is a Uint8Array whose class says so (Node's is a
# subclass), its bytes in an ArrayBuffer that other views share. Node cuts small buffers out of one shared pool
# (`Buffer.poolSize` 65,536; its ArrayBuffer is 65,600 bytes on v26.13.0, MEASURED), so `buf.buffer` of a small
# `Buffer.from` / `allocUnsafe` is that pool and `byteOffset` is a position in it; where in the pool is whatever
# earlier allocations of the process left (Node's own startup uses it too), so only its shape is reproduced:
# 8-byte aligned, increasing, a new pool when one does not fit.
_JS_BIN_POOL_SIZE: _Final = 65536
_JS_BIN_POOL_BYTES: _Final = 65600
_JS_BIN_POOL: _Final = [None, 0]
_JS_BIN_SIZE_MAX: _Final = 2**53 - 1

_JS_BIN_ENCODINGS: _Final = {
    "": "utf8",
    "utf8": "utf8",
    "utf-8": "utf8",
    "ucs2": "ucs2",
    "ucs-2": "ucs2",
    "utf16le": "ucs2",
    "utf-16le": "ucs2",
    "latin1": "latin1",
    "binary": "latin1",
    "base64": "base64",
    "base64url": "base64url",
    "hex": "hex",
    "ascii": "ascii",
}
_JS_BIN_HEX: _Final = frozenset("0123456789abcdefABCDEF")
_JS_BIN_B64_ALPHABET: _Final = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/"
_JS_BIN_B64_VALUES: _Final = {char: index for index, char in enumerate(_JS_BIN_B64_ALPHABET)}
# Node's decoder reads both alphabets whichever one is asked for.
_JS_BIN_B64_VALUES["-"] = 62
_JS_BIN_B64_VALUES["_"] = 63
_JS_BIN_B64_ASCII: _Final = {
    code: ("+" if chr(code) == "-" else "/" if chr(code) == "_" else chr(code))
    if chr(code) in _JS_BIN_B64_VALUES
    else None
    for code in range(128)
}


@_mypyc_attr(native_class=False)
class _JsBinNodeTypeError(_JsTypeError):
    """A `TypeError` Node throws with a `code` (`TypeError [ERR_X]: message` as a string)."""

    _js_own = frozenset({"code"})
    code = ""

    def toString(self):
        return f"TypeError [{self.code}]: {self.message}"


@_mypyc_attr(native_class=False)
class _JsBinNodeRangeError(_JsRangeError):
    """A `RangeError` Node throws with a `code`."""

    _js_own = frozenset({"code"})
    code = ""

    def toString(self):
        return f"RangeError [{self.code}]: {self.message}"


@_mypyc_attr(native_class=False)
class _JsBinCodedTypeError(_JsTypeError):
    """A `TypeError` with a `code` whose string form has none (what Node's C++-made errors look like)."""

    _js_own = frozenset({"code"})
    code = ""


def _js_bin_node_error(cls, code, message):
    error = cls(message)
    error.code = code
    return error


def _js_bin_inspect_string(text):
    """Node's `inspect` of a string, for the simple case (printable, no quote clash): single quotes; a string it
    would escape is outside the subset."""
    for char in text:
        if char < " " or char == "\x7f" or char == "\\" or "\ud800" <= char <= "\udfff":
            raise TypeError("crabpot: an argument error naming a string that Node escapes is outside the subset")
    if "'" not in text:
        return "'" + text + "'"
    if '"' not in text:
        return '"' + text + '"'
    if "`" not in text:
        return "`" + text + "`"
    raise TypeError("crabpot: an argument error naming a string with all three quotes is outside the subset")


def _js_bin_received(value):
    """The end of Node's ERR_INVALID_ARG_TYPE message: what was received (`type number (1)`, `an instance of
    Object`, `null`)."""
    if value is None:
        return "null"
    if value is _JS_UNDEFINED:
        return "undefined"
    if isinstance(value, bool):
        return f"type boolean ({'true' if value else 'false'})"
    if isinstance(value, (int, float)):
        text = "-0" if value == 0 and repr(value).startswith("-") else _js_num_str(value)
        return f"type number ({text})"
    if isinstance(value, _JsBigInt):
        return f"type bigint ({value.value}n)"
    if isinstance(value, str):
        text = _js_bin_inspect_string(value)
        if _js_len(text) > 28:
            text = _js_from_units(_js_code_units(text)[:25]) + "..."
        return f"type string ({text})"
    if isinstance(value, list):
        return "an instance of Array"
    if type(value) is dict:
        return "an instance of Object"
    if isinstance(value, _JsMap):
        return "an instance of Map"
    if isinstance(value, _JsSet):
        return "an instance of Set"
    if isinstance(value, (_JsBinTyped, _JsBinArrayBuffer, _JsBinDataView)):
        return f"an instance of {value._js_kind}"
    raise TypeError("crabpot: an argument error naming this kind of value is outside the subset")


def _js_bin_invalid_arg_type(what, value):
    return _js_bin_node_error(_JsBinNodeTypeError, "ERR_INVALID_ARG_TYPE", f"{what}. Received {_js_bin_received(value)}")


def _js_bin_unknown_encoding(encoding):
    return _js_bin_node_error(_JsBinNodeTypeError, "ERR_UNKNOWN_ENCODING", f"Unknown encoding: {_js_str(encoding)}")


def _js_bin_separated(value):
    """Node's `addNumericalSeparator` of an integer above 2**32 (`9_007_199_254_740_992`)."""
    text = _js_num_str(value)
    start = 1 if text[0] == "-" else 0
    out = ""
    at = len(text)
    while at >= start + 4:
        out = "_" + text[at - 3 : at] + out
        at -= 3
    return text[:at] + out


def _js_bin_encoding(encoding):
    """Node's `getEncodingOps` name of an encoding (case does not matter), or None when it is none."""
    return _JS_BIN_ENCODINGS.get(_js_str(encoding).lower())


def _js_bin_utf8(text):
    """UTF-8 as Node writes it: a lone surrogate is U+FFFD (EF BF BD)."""
    try:
        return text.encode("utf-8")
    except UnicodeEncodeError:
        units = _js_code_units(text)
        out = _js_b_bytearray()
        at = 0
        count = len(units)
        while at < count:
            unit = ord(units[at])
            if 0xD800 <= unit < 0xDC00 and at + 1 < count and 0xDC00 <= ord(units[at + 1]) < 0xE000:
                unit = 0x10000 + ((unit - 0xD800) << 10) + (ord(units[at + 1]) - 0xDC00)
                at += 1
            elif 0xD800 <= unit < 0xE000:
                unit = 0xFFFD
            out += chr(unit).encode("utf-8")
            at += 1
        return _js_b_bytes(out)


def _js_bin_low_bytes(text):
    """`latin1` / `ascii` as Node writes them: each UTF-16 code unit's low byte."""
    if text.isascii():
        return text.encode("ascii")
    return _js_b_bytes(ord(char) & 255 for char in _js_code_units(text))


def _js_bin_hex_bytes(text):
    """`hex` as Node reads it: pairs of hex digits until the first pair that is not one (an odd last digit is
    dropped)."""
    pairs = len(text) // 2
    if text.isascii() and text.isalnum():
        try:
            return _js_b_bytes.fromhex(text[: pairs * 2])
        except ValueError:
            pass
    out = _js_b_bytearray()
    for index in range(pairs):
        high = text[2 * index]
        low = text[2 * index + 1]
        if high not in _JS_BIN_HEX or low not in _JS_BIN_HEX:
            break
        out.append(int(high + low, 16))
    return _js_b_bytes(out)


def _js_bin_base64_bytes(text):
    """`base64` / `base64url` as Node reads them: either alphabet, anything else skipped, the first `=` the end,
    whitespace and a last single character dropped."""
    text = text.split("=", 1)[0]
    if text.isascii():
        text = text.translate(_JS_BIN_B64_ASCII)
    else:
        text = "".join(_JS_BIN_B64_ASCII[ord(char)] or "" if ord(char) < 128 else "" for char in text)
    rest = len(text) % 4
    if rest == 1:
        text = text[:-1]
        rest = 0
    text += "=" * ((4 - len(text) % 4) % 4)
    return _js_base64.b64decode(text)


def _js_bin_encode(text, encoding):
    """The bytes of a string in a Node encoding (`_JS_BIN_ENCODINGS`'s canonical name)."""
    if encoding == "utf8":
        return _js_bin_utf8(text)
    if encoding == "ucs2":
        return text.encode("utf-16-le", "surrogatepass")
    if encoding == "latin1" or encoding == "ascii":
        return _js_bin_low_bytes(text)
    if encoding == "hex":
        return _js_bin_hex_bytes(text)
    return _js_bin_base64_bytes(text)


def _js_bin_decode(data, encoding):
    """The string a Node encoding reads from bytes."""
    if encoding == "utf8":
        return data.decode("utf-8", "replace")
    if encoding == "latin1":
        return data.decode("latin-1")
    if encoding == "ascii":
        return _js_b_bytes(byte & 127 for byte in data).decode("ascii")
    if encoding == "hex":
        return data.hex()
    if encoding == "base64":
        return _js_base64.b64encode(data).decode("ascii")
    if encoding == "base64url":
        return _js_base64.urlsafe_b64encode(data).decode("ascii").rstrip("=")
    return data[: len(data) // 2 * 2].decode("utf-16-le", "surrogatepass")


def _js_bin_estimate(text, encoding, units, data):
    """Node's `byteLength` of a string, the size it asks the pool for (`data` the bytes actually written)."""
    if encoding == "utf8":
        return len(data)
    if encoding == "ucs2":
        return units * 2
    if encoding == "hex":
        return units >> 1
    if encoding == "latin1" or encoding == "ascii":
        return units
    count = units
    if count and text[-1] == "=":
        count -= 1
        if count > 1 and text[-2] == "=":
            count -= 1
    return (count * 3) >> 2


def _js_bin_pooled(estimate, size):
    """A Buffer of `size` bytes cut from the pool (a new pool when `estimate` bytes do not fit)."""
    pool = _JS_BIN_POOL
    if pool[0] is None or estimate > _JS_BIN_POOL_SIZE - pool[1]:
        pool[0] = _JsBinArrayBuffer(_JS_BIN_POOL_BYTES)
        pool[1] = 0
    at = pool[1]
    pool[1] = (at + size + 7) & ~7
    return _JsBinBuffer(pool[0], at, size)


def _js_bin_own_buffer(data):
    """A Buffer with an ArrayBuffer of its own holding `data`."""
    buffer = _js_bin_buffer(len(data))
    buffer._js_data[:] = data
    return _JsBinBuffer(buffer, 0, len(data))


def _js_bin_empty_buffer():
    return _JsBinBuffer(_js_bin_buffer(0), 0, 0)


def _js_bin_from_string(text, encoding):
    """`Buffer.from(string, encoding)`: a name that is not an encoding is Node's TypeError (even for an empty
    string), a value that is no string means UTF-8; a string of 32,768 or more characters or bytes gets an
    ArrayBuffer of its own, a smaller one a place in the pool."""
    if isinstance(encoding, str) and encoding != "":
        name = _js_bin_encoding(encoding)
        if name is None:
            raise _js_bin_unknown_encoding(encoding)
    else:
        name = "utf8"
    if text == "":
        return _js_bin_empty_buffer()
    data = _js_bin_encode(text, name)
    units = _js_len(text)
    half = _JS_BIN_POOL_SIZE >> 1
    if units >= half:
        return _js_bin_own_buffer(data)
    estimate = _js_bin_estimate(text, name, units, data)
    if estimate >= half:
        return _js_bin_own_buffer(data)
    out = _js_bin_pooled(estimate, len(data))
    out._js_view[:] = data
    return out


def _js_bin_from_items(source):
    """`Buffer.from(array | typed array | array-like)`: a copy, each element converted by ToUint8."""
    items = _js_bin_array_like(source)
    count = len(items)
    if count <= 0:
        return _js_bin_empty_buffer()
    if count < _JS_BIN_POOL_SIZE >> 1:
        out = _js_bin_pooled(count, count)
    else:
        out = _JsBinBuffer(_js_bin_buffer(count), 0, count)
    try:
        out._js_view[:] = _js_b_bytes(items)
    except (TypeError, ValueError):
        view = out._js_view
        for index, value in enumerate(items):
            view[index] = out._js_convert(value)
    return out


def _js_bin_out_of_bounds(name):
    return _js_bin_node_error(_JsBinNodeRangeError, "ERR_BUFFER_OUT_OF_BOUNDS", f'"{name}" is outside of buffer bounds')


def _js_bin_from_arraybuffer(buffer, offset, length):
    """`Buffer.from(arrayBuffer, byteOffset, length)`: a view sharing the bytes, bounds checked as Node does."""
    if offset is _JS_UNDEFINED:
        start = 0
    else:
        start = _js_bin_number(offset)
        if start != start:
            start = 0
    room = len(buffer._js_data) - start
    if room < 0:
        raise _js_bin_out_of_bounds("offset")
    if length is _JS_UNDEFINED:
        count = room
    else:
        count = _js_bin_number(length)
        if count > 0:
            if count > room:
                raise _js_bin_out_of_bounds("length")
        else:
            count = 0
    return _js_bin_typed_view(_JsBinBuffer, buffer, start, count)


def _js_bin_buffer_from(value=_JS_UNDEFINED, encoding=_JS_UNDEFINED, length=_JS_UNDEFINED, *_extra):
    """`Buffer.from(value, encodingOrOffset, length)`: a string (with an encoding), an ArrayBuffer (shared), an
    array, typed array or array-like (copied), `{type: 'Buffer', data}`; anything else is Node's TypeError."""
    if isinstance(value, str):
        return _js_bin_from_string(value, encoding)
    if isinstance(value, _JsBinArrayBuffer):
        return _js_bin_from_arraybuffer(value, encoding, length)
    if isinstance(value, (list, _JsBinTyped)) or isinstance(value, _JS_BYTES):
        return _js_bin_from_items(value)
    if type(value) is dict:
        if "valueOf" in value:
            raise TypeError("crabpot: Buffer.from of an object with its own valueOf is outside the subset")
        size = value.get("length", _JS_UNDEFINED)
        if size is not _JS_UNDEFINED or isinstance(value.get("buffer"), _JsBinArrayBuffer):
            if not isinstance(size, (int, float)) or isinstance(size, bool):
                return _js_bin_empty_buffer()
            return _js_bin_from_items(value)
        data = value.get("data")
        if value.get("type") == "Buffer" and isinstance(data, list):
            return _js_bin_from_items(data)
    elif isinstance(value, _JsBinDataView):
        return _js_bin_empty_buffer()
    elif not (value is None or value is _JS_UNDEFINED or isinstance(value, (bool, int, float, _JsBigInt, _JsMap, _JsSet))):
        raise TypeError(f"crabpot: Buffer.from of a {type(value).__name__} is outside the subset")
    raise _js_bin_invalid_arg_type(
        "The first argument must be of type string or an instance of Buffer, ArrayBuffer, or Array or an "
        "Array-like Object",
        value,
    )


def _js_bin_size(size):
    """Node's `validateNumber(size, 'size', 0, kMaxLength)`; answers the integer the length is. A size past what
    the subset allocates (`_JS_BIN_LIMIT` bytes) is refused."""
    if isinstance(size, bool) or not isinstance(size, (int, float)):
        raise _js_bin_invalid_arg_type('The "size" argument must be of type number', size)
    if size != size or size < 0 or size > _JS_BIN_SIZE_MAX:
        shown = _js_bin_separated(size) if size == size and size - size == 0 and int(size) == size and abs(size) > 2**32 else (
            "-0" if size == 0 and repr(size).startswith("-") else _js_num_str(size)
        )
        raise _js_bin_node_error(
            _JsBinNodeRangeError,
            "ERR_OUT_OF_RANGE",
            f'The value of "size" is out of range. It must be >= 0 && <= {_JS_BIN_SIZE_MAX}. Received {shown}',
        )
    count = int(size)
    if count > _JS_BIN_LIMIT:
        raise TypeError(f"crabpot: a buffer of more than {_JS_BIN_LIMIT} bytes is outside the subset")
    return count


def _js_bin_buffer_alloc_unsafe(size=_JS_UNDEFINED, *rest):
    """`Buffer.allocUnsafe(size)`: `size` bytes of unspecified content (zeros here); under 32,768 bytes a place
    in the pool. An alignment argument is outside the subset."""
    if rest:
        raise TypeError("crabpot: Buffer.allocUnsafe with an alignment is outside the subset")
    count = _js_bin_size(size)
    if count <= 0:
        return _js_bin_empty_buffer()
    if isinstance(size, float) and size != count:
        raise TypeError("crabpot: Buffer.allocUnsafe of a fractional size is outside the subset")
    if count < _JS_BIN_POOL_SIZE >> 1:
        return _js_bin_pooled(count, count)
    return _JsBinBuffer(_js_bin_buffer(count), 0, count)


def _js_bin_buffer_alloc_unsafe_slow(size=_JS_UNDEFINED, *_extra):
    """`Buffer.allocUnsafeSlow(size)`: as `allocUnsafe`, never from the pool."""
    count = _js_bin_size(size)
    return _JsBinBuffer(_js_bin_buffer(count), 0, count)


def _js_bin_fill(buffer, value, encoding, lo=0, hi=None):
    """Node's `bindingFill` over bytes `lo` to `hi` (the whole buffer by default), after `_fill`'s fast path: a
    number or other non-string, non-view value is ToUint8 (a boolean 1 or 0), a string is written in its encoding and
    repeated (`''` is 0; one that writes no bytes is Node's ERR_INVALID_ARG_VALUE), an ArrayBufferView's bytes
    repeated (an empty one is ERR_INVALID_ARG_VALUE). Shared by `Buffer.alloc(size, fill)` and `buf.fill(...)`."""
    if hi is None:
        hi = buffer._js_length
    view = buffer._js_view
    if type(value) is int and 0 <= value < 256:
        # The common case (`Buffer.alloc(n, 1)`, `buf.fill(0)`) ahead of every test below: the byte itself.
        view[lo:hi] = _js_b_bytes((value,)) * (hi - lo)
        return
    count = hi - lo
    if isinstance(value, str):
        if encoding is _JS_UNDEFINED or encoding is None:
            name = "utf8"
        elif isinstance(encoding, str):
            name = _js_bin_encoding(encoding)
            if name is None:
                raise _js_bin_unknown_encoding(encoding)
        else:
            raise _js_bin_invalid_arg_type('The "encoding" argument must be of type string', encoding)
        if value == "":
            view[lo:hi] = _js_b_bytes(count)
            return
        # `value.length === 1` counts UTF-16 units: an astral character is two, so not this path.
        if len(value) == 1 and ord(value) < 0x10000 and (
            name in ("utf8", "ascii") and ord(value) < 128 or name == "latin1"
        ):
            view[lo:hi] = _js_b_bytes([ord(value) & 255]) * count
            return
        pattern = _js_bin_encode(value, name)
        if not pattern:
            raise _js_bin_node_error(
                _JsBinNodeTypeError,
                "ERR_INVALID_ARG_VALUE",
                f"The argument 'value' is invalid. Received {_js_bin_inspect_string(value)}",
            )
    elif isinstance(value, _JsBinTyped) or isinstance(value, _JS_BYTES):
        pattern = _js_b_bytes(value._js_view if isinstance(value, _JsBinTyped) else value)
        if not pattern:
            if isinstance(value, _JsBinBuffer) or isinstance(value, _JS_BYTES):
                shown = "<Buffer >"
            elif isinstance(value, _JsBinUint8Array):
                shown = "Uint8Array(0) []"
            else:
                shown = f"{value._js_kind}(0) []"
            raise _js_bin_node_error(
                _JsBinNodeTypeError, "ERR_INVALID_ARG_VALUE", f"The argument 'value' is invalid. Received {shown}"
            )
    elif isinstance(value, (_JsBinDataView, _JsBinArrayBuffer, dict, _JsMap, _JsSet)):
        raise TypeError("crabpot: a Buffer filled with this kind of value is outside the subset")
    else:
        view[lo:hi] = _js_b_bytes([buffer._js_convert(value)]) * count
        return
    view[lo:hi] = (pattern * (count // len(pattern) + 1))[:count]


def _js_bin_offset(value, name, high):
    """Node's `validateOffset(value, name, 0, high)` (`validateInteger`): the integer, else its TypeError or
    RangeError with Node's text."""
    if isinstance(value, bool) or not isinstance(value, (int, float)):
        raise _js_bin_invalid_arg_type(f'The "{name}" argument must be of type number', value)
    if value != value or value - value != 0 or int(value) != value:
        reason = "an integer"
    elif value < 0 or value > high:
        reason = f">= 0 && <= {high}"
    else:
        return int(value)
    if value == value and value - value == 0 and int(value) == value and abs(value) > 2**32:
        shown = _js_bin_separated(int(value))
    elif value == 0 and repr(value).startswith("-"):
        shown = "-0"
    else:
        shown = _js_num_str(value)
    raise _js_bin_node_error(
        _JsBinNodeRangeError, "ERR_OUT_OF_RANGE", f'The value of "{name}" is out of range. It must be {reason}. Received {shown}'
    )


def _js_bin_buffer_alloc(size=_JS_UNDEFINED, fill=_JS_UNDEFINED, encoding=_JS_UNDEFINED, *_extra):
    """`Buffer.alloc(size, fill, encoding)`: zeroed (or filled) bytes in an ArrayBuffer of their own."""
    count = _js_bin_size(size)
    out = _JsBinBuffer(_js_bin_buffer(count), 0, count)
    if fill is not _JS_UNDEFINED and not (type(fill) is int and fill == 0) and count > 0:
        _js_bin_fill(out, fill, encoding)
    return out


def _js_bin_buffer_is_buffer(value=_JS_UNDEFINED, *_extra):
    """`Buffer.isBuffer(value)`: a Buffer (one a host handed over included)."""
    return isinstance(value, _JsBinBuffer) or isinstance(value, _JS_BYTES)


def _js_bin_range_to_string(source, encoding, rest):
    """`buf.toString(encoding, start, end)` of `source` (a `_JsBinBuffer`, whose method this is, or a host's `bytes` /
    `bytearray` / `memoryview`) as lib/buffer.js reads its arguments. J105-BYX (BYR B4): one helper for every Buffer
    source, bound as the method itself so a Buffer pays no extra call."""
    try:
        data = source._js_view
    # a host's bytes: the core's host branch, with a range only
    except AttributeError:
        data = source
    size = len(data)
    start = rest[0] if len(rest) > 0 else _JS_UNDEFINED
    end = rest[1] if len(rest) > 1 else _JS_UNDEFINED
    first = _js_bin_number(start) if start is not _JS_UNDEFINED else float("nan")
    if first <= 0:
        first = 0
    elif first >= size:
        return ""
    else:
        first = int(first) if first == first else 0
    if end is _JS_UNDEFINED or _js_bin_number(end) > size:
        last = size
    else:
        last = _js_bin_number(end)
        last = int(last) if last == last and last - last == 0 else 0
    if last <= first:
        return ""
    if encoding is _JS_UNDEFINED:
        name = "utf8"
    else:
        name = _js_bin_encoding(encoding)
        if name is None:
            raise _js_bin_unknown_encoding(encoding)
    return _js_bin_decode(_js_b_bytes(data[first:last]), name)


@_mypyc_attr(native_class=False)
class _JsBinBuffer(_JsBinUint8Array):
    """A Node `Buffer`: a Uint8Array with Node's methods (`toString(encoding, start, end)`, `equals`, a `slice` that
    is a view). It prints `Buffer[...]` in the harness as Node's constructor name does."""

    __slots__ = ()
    _js_kind = "Buffer"

    def _js_text(self):
        return _js_b_bytes(self._js_view).decode("utf-8", "replace")

    # `buf.toString(encoding, start, end)` as lib/buffer.js reads its arguments.
    _js_to_string = _js_bin_range_to_string

    def _js_json_text(self):
        return '{"type":"Buffer","data":[' + ",".join(_js_b_map(str, self._js_view)) + "]}"

    def _js_fill(self, value, offset, end):
        """J105-BYX (BYR B3): `buf.fill(value, offset, end)` as lib/buffer.js `_fill` reads it (Node v26.13.0): a
        string's encoding may stand in the offset's or the end's place; offset and end are `validateOffset`ed;
        `offset >= end` writes nothing; then `_js_bin_fill` over the range. The buffer itself is the answer."""
        size = self._js_length
        encoding = _JS_UNDEFINED
        if isinstance(value, str):
            if offset is _JS_UNDEFINED or isinstance(offset, str):
                encoding, offset, end = offset, 0, size
            elif isinstance(end, str):
                encoding, end = end, size
            if encoding is not _JS_UNDEFINED and encoding is not None and _js_bin_encoding(encoding) is None:
                if not isinstance(encoding, str):
                    raise _js_bin_invalid_arg_type('The "encoding" argument must be of type string', encoding)
                raise _js_bin_unknown_encoding(encoding)
        if offset is _JS_UNDEFINED:
            lo, hi = 0, size
        else:
            lo = _js_bin_offset(offset, "offset", _JS_BIN_SIZE_MAX)
            hi = size if end is _JS_UNDEFINED else _js_bin_offset(end, "end", size)
            if lo >= hi:
                return self
        _js_bin_fill(self, value, encoding, lo, hi)
        return self

    def _js_slice(self, start, end):
        """`buf.slice(start, end)`: a view over the same bytes (Node's, not a typed array's copy)."""
        return self._js_subarray(start, end)

    def _js_equals(self, other):
        if isinstance(other, _JsBinUint8Array):
            data = _js_b_bytes(other._js_view)
        elif isinstance(other, _JS_BYTES):
            data = _js_b_bytes(other)
        else:
            raise _js_bin_invalid_arg_type('The "otherBuffer" argument must be an instance of Buffer or Uint8Array', other)
        return _js_b_bytes(self._js_view) == data


_JS_BIN_BUFFER: _Final = _JsBinBuffer
_JS_BIN_UINT8ARRAY: _Final = _JsBinUint8Array


# --- base64 as TC39 `Uint8Array.fromBase64` / `toBase64` read it (V8's SyntaxError words).
_JS_BIN_B64_SPACE: _Final = " \t\n\f\r"
_JS_BIN_B64_ERR_CHAR: _Final = "Found a character that cannot be part of a valid base64 string."
_JS_BIN_B64_ERR_SINGLE: _Final = "The base64 input terminates with a single character, excluding padding (=)."
_JS_BIN_B64_ERR_BITS: _Final = "The base64 input terminates with non-zero padding bits."
# simdutf 7.7.0 (Node 26.13.0's `process.versions.simdutf`), src/tables/base64_tables.h:791 `to_base64_value` and
# `to_base64_url_value`: a data character is its sextet, the five ASCII spaces are 64, anything else (`=`, a
# character above U+00FF, the other alphabet's two) is 255.
_JS_BIN_B64_CODES: _Final = {
    alphabet: {
        **{char: index for index, char in enumerate(_JS_BIN_B64_ALPHABET.replace("+/", tail))},
        **{char: 64 for char in _JS_BIN_B64_SPACE},
    }
    for alphabet, tail in (("base64", "+/"), ("base64url", "-_"))
}
# The run of data characters `base64_tail_decode_impl`'s four-at-a-time loop takes in one go.
_JS_BIN_B64_RUN: _Final = {
    "base64": _js_re.compile(r"[A-Za-z0-9+/]*"),
    "base64url": _js_re.compile(r"[A-Za-z0-9_-]*"),
}
# simdutf's error_code values the decoder answers.
_JS_BIN_B64_OK: _Final = 0
_JS_BIN_B64_CHAR: _Final = 1
_JS_BIN_B64_REMAINDER: _Final = 2
_JS_BIN_B64_BITS: _Final = 3
_JS_BIN_B64_SMALL: _Final = 4
_JS_BIN_B64_WORDS: _Final = {
    _JS_BIN_B64_CHAR: _JS_BIN_B64_ERR_CHAR,
    _JS_BIN_B64_REMAINDER: _JS_BIN_B64_ERR_SINGLE,
    _JS_BIN_B64_BITS: _JS_BIN_B64_ERR_BITS,
}


def _js_bin_base64_options(options, writing):
    """The options of `fromBase64` / `toBase64`: an object or undefined (else V8's `invalid_argument`), `alphabet`
    (`base64` or `base64url`), `lastChunkHandling` (reading only: `loose`, `strict`, `stop-before-partial`) and
    `omitPadding` (writing only). A value of the wrong kind is outside the subset; a string that names no choice
    is V8's `invalid option`."""
    alphabet = "base64"
    handling = "loose"
    omit = False
    if options is _JS_UNDEFINED:
        return alphabet, handling, omit
    if not isinstance(options, (dict, list)):
        raise _JsTypeError("invalid_argument")
    value = _js_get(options, "alphabet")
    if value is not _JS_UNDEFINED:
        if not isinstance(value, str):
            raise TypeError("crabpot: a base64 option that is not a string is outside the subset")
        if value not in ("base64", "base64url"):
            raise _JsTypeError(f"invalid option {value}")
        alphabet = value
    if writing:
        omit = _js_truthy(_js_get(options, "omitPadding"))
    else:
        value = _js_get(options, "lastChunkHandling")
        if value is not _JS_UNDEFINED:
            if not isinstance(value, str):
                raise TypeError("crabpot: a base64 option that is not a string is outside the subset")
            if value not in ("loose", "strict", "stop-before-partial"):
                raise _JsTypeError(f"invalid option {value}")
            handling = value
    return alphabet, handling, omit


# --- `Uint8Array.fromBase64` ported from simdutf 7.7.0, the decoder V8 (Node 26.13.0) calls: the length of the
# output is `maximal_binary_length_from_base64`, and `base64_to_binary_safe` decodes the first `outlen / 3 * 4`
# characters as if they were the whole text (only whole chunks) before it decodes the rest. File:line references
# are to that release's source tree. V8 calls it with base64 or base64url (never `accept_garbage`), so the
# `ignore_garbage` branches are left out.
def _js_bin_base64_maximal(text):
    """src/scalar/base64.h:676 `maximal_binary_length_from_base64`."""
    length = len(text)
    padding = 0
    if length > 0 and text[length - 1] == "=":
        padding = 1
        if length > 1 and text[length - 2] == "=":
            padding = 2
    actual = length - padding
    if actual % 4 <= 1:
        return actual // 4 * 3
    return actual // 4 * 3 + actual % 4 - 1


def _js_bin_base64_find_end(text, start, stop, codes):
    """src/scalar/base64.h:98 `find_end` over `text[start:stop]`: (equalsigns, equallocation, srclen,
    full_input_length), the locations relative to `start`."""
    full = stop - start
    end = stop
    while end > start and codes.get(text[end - 1]) == 64:
        end -= 1
    equals = 0
    location = end - start
    if end > start and text[end - 1] == "=":
        location = end - 1 - start
        end -= 1
        equals = 1
        while end > start and codes.get(text[end - 1]) == 64:
            end -= 1
        if end > start and text[end - 1] == "=":
            location = end - 1 - start
            end -= 1
            equals = 2
    return equals, location, end - start, full


def _js_bin_base64_tail(text, start, stop, padding, alphabet, handling, room, out):
    """src/scalar/base64.h:159 `base64_tail_decode_impl` over `text[start:stop]` (padding removed), appending to
    `out`: (error, input_count, padding_error). `room` is None (no capacity check) or the output it may write."""
    codes = _JS_BIN_B64_CODES[alphabet]
    run = _JS_BIN_B64_RUN[alphabet]
    partial = handling == "stop-before-partial" or handling == "only-full-chunks"
    limit = None if room is None else len(out) + room
    altchars = b"-_" if alphabet == "base64url" else None
    src = start
    while True:
        # :208, the four-at-a-time loop: a run of whole chunks of data characters.
        quads = (min(run.match(text, src, stop).end(), stop) - src) // 4
        if limit is not None and quads > (limit - len(out)) // 3:
            fit = (limit - len(out)) // 3
            out += _js_base64.b64decode(text[src : src + fit * 4], altchars=altchars)
            return _JS_BIN_B64_SMALL, src + fit * 4 - start, False
        if quads:
            out += _js_base64.b64decode(text[src : src + quads * 4], altchars=altchars)
            src += quads * 4
        current = src
        sextets = []
        # :252
        while len(sextets) < 4 and src < stop:
            code = codes.get(text[src], 255)
            if code <= 63:
                sextets.append(code)
            elif code > 64:
                return _JS_BIN_B64_CHAR, src - start, False
            src += 1
        idx = len(sextets)
        if idx != 4:
            # :265
            if idx + padding > 4:
                return _JS_BIN_B64_CHAR, src - start, True
            if handling == "loose" and idx >= 2 and padding > 0 and (idx + padding) & 3:
                return _JS_BIN_B64_CHAR, src - start, True
            if handling == "strict" and idx >= 2 and (idx + padding) & 3:
                return _JS_BIN_B64_REMAINDER, src - start, True
            if (
                handling == "stop-before-partial" and padding + idx < 4 and idx != 0 and (idx >= 2 or padding == 0)
            ) or (handling == "only-full-chunks" and (idx >= 2 or padding == 0)):
                return _JS_BIN_B64_OK, current - start, False
            if idx == 2:
                triple = (sextets[0] << 18) + (sextets[1] << 12)
                if handling == "strict" and triple & 0xFFFF:
                    return _JS_BIN_B64_BITS, src - start, False
                if limit is not None and limit - len(out) < 1:
                    return _JS_BIN_B64_SMALL, current - start, False
                out.append(triple >> 16)
            elif idx == 3:
                triple = (sextets[0] << 18) + (sextets[1] << 12) + (sextets[2] << 6)
                if handling == "strict" and triple & 0xFF:
                    return _JS_BIN_B64_BITS, src - start, False
                if limit is not None and limit - len(out) < 2:
                    return _JS_BIN_B64_SMALL, current - start, False
                out.extend(((triple >> 16) & 255, (triple >> 8) & 255))
            elif idx == 1 and (not partial or padding > 0):
                return _JS_BIN_B64_REMAINDER, src - start, False
            elif idx == 0 and padding > 0:
                return _JS_BIN_B64_CHAR, src - start, True
            return _JS_BIN_B64_OK, src - start, False
        # :365
        if limit is not None and limit - len(out) < 3:
            return _JS_BIN_B64_SMALL, current - start, False
        triple = (sextets[0] << 18) + (sextets[1] << 12) + (sextets[2] << 6) + sextets[3]
        out.extend((triple >> 16, (triple >> 8) & 255, triple & 255))


def _js_bin_base64_details(text, start, stop, alphabet, handling, room, out):
    """src/scalar/base64.h:698 `base64_to_binary_details_impl` (`room` None) and :752 `..._safe_impl` over
    `text[start:stop]`, appending to `out`: (error, input_count)."""
    codes = _JS_BIN_B64_CODES[alphabet]
    equals, location, length, full = _js_bin_base64_find_end(text, start, stop, codes)
    if length == 0:
        if equals > 0:
            return _JS_BIN_B64_CHAR, location
        return _JS_BIN_B64_OK, full
    before = len(out)
    end = start + length
    error, count, padding_error = _js_bin_base64_tail(text, start, end, equals, alphabet, handling, room, out)
    written = len(out) - before
    partial = handling == "stop-before-partial" or handling == "only-full-chunks"
    # :415 `patch_tail_result`
    if padding_error:
        count = location
    if error == _JS_BIN_B64_OK and (not partial or written % 3 != 0):
        count = full
    if not partial and error == _JS_BIN_B64_OK and equals > 0:
        if written % 3 == 0 or written % 3 + 1 + equals != 4:
            return _JS_BIN_B64_CHAR, location
    if partial and error == _JS_BIN_B64_OK and count < full:
        while count < full and codes.get(text[start + count]) == 64:
            count += 1
        if count < full:
            while count > 0 and codes.get(text[start + count - 1]) == 64:
                count -= 1
    return error, count


def _js_bin_base64_one_pass(data, pad, alphabet, handling):
    """The one-pass reading of a text as its data characters `data` (all in the alphabet) and the `pad` `=` after
    them; `_js_bin_base64_decode` says when it is the ported order's answer. There simdutf's two passes add up to
    one pass (the first ends on a whole chunk, the second takes the rest): more than two `=` is the "character"
    error, a last chunk of one the "single character" error, `strict` wants the padding that fills the chunk and
    zero spare bits, `loose` takes a chunk of 2 or 3 without or with its padding, `stop-before-partial` drops a
    chunk that is not whole. Equal to the ported order on 1,272,882 cases, and to Node 26.13.0 (J105-BYX)."""
    if pad > 2:
        raise _JsSyntaxError(_JS_BIN_B64_ERR_CHAR)
    rest = len(data) & 3
    whole = len(data) - rest
    out = (
        _js_b_bytearray(_js_base64.b64decode(data[:whole], altchars=b"-_" if alphabet == "base64url" else None))
        if whole
        else _js_b_bytearray()
    )
    if rest == 0:
        if pad:
            raise _JsSyntaxError(_JS_BIN_B64_ERR_CHAR)
        return out
    if rest == 1:
        if pad or handling != "stop-before-partial":
            raise _JsSyntaxError(_JS_BIN_B64_ERR_SINGLE)
        return out
    # the padding that fills the chunk
    full = 2 if rest == 2 else 1
    if pad != full:
        if pad and (handling == "loose" or pad > full):
            raise _JsSyntaxError(_JS_BIN_B64_ERR_CHAR)
        if handling == "strict":
            raise _JsSyntaxError(_JS_BIN_B64_ERR_SINGLE)
        if handling != "loose":
            return out
    codes = _JS_BIN_B64_CODES[alphabet]
    held = 0
    for char in data[whole:]:
        held = (held << 6) | codes[char]
    strict = handling == "strict" and pad == full
    if rest == 2:
        if strict and held & 15:
            raise _JsSyntaxError(_JS_BIN_B64_ERR_BITS)
        out.append(held >> 4)
    else:
        if strict and held & 3:
            raise _JsSyntaxError(_JS_BIN_B64_ERR_BITS)
        out.extend((held >> 10, (held >> 2) & 255))
    return out


def _js_bin_base64_decode(text, alphabet, handling):
    """What V8's `Uint8Array.fromBase64` decodes `text` to, through `_js_bin_base64_one_pass` (fast) wherever it gives
    the answer of the ported order `_js_bin_base64_two_pass`: a text with no ASCII space or no `=`, and the value
    (not an error) of one with both. Every other text, and every error of one with both, takes the ported order."""
    run = _JS_BIN_B64_RUN[alphabet]
    # The five ASCII spaces out, the two usual ones first.
    body = text.replace(" ", "").replace("\n", "")
    data = body.rstrip("=")
    valid = run.fullmatch(data) is not None
    if not valid:
        body = body.replace("\r", "").replace("\t", "").replace("\f", "")
        data = body.rstrip("=")
        valid = run.fullmatch(data) is not None
    if len(body) == len(text) or "=" not in text:
        # J105-BYX: no space, or no `=`: the two passes give the one-pass answer.
        if not valid:
            raise _JsSyntaxError(_JS_BIN_B64_ERR_CHAR)
        return _js_bin_base64_one_pass(data, len(body) - len(data), alphabet, handling)
    if valid:
        # Spaces and `=`: where the one pass has a value it is the two passes' value; an error's words can differ.
        try:
            return _js_bin_base64_one_pass(data, len(body) - len(data), alphabet, handling)
        except _JsSyntaxError:
            pass
    return _js_bin_base64_two_pass(text, alphabet, handling)


def _js_bin_base64_two_pass(text, alphabet, handling):
    """src/implementation.cpp:2368 `base64_to_binary_safe_impl` with `outlen` = `maximal_binary_length_from_base64`
    (what V8's `Uint8Array.fromBase64` passes): the first `outlen / 3 * 4` characters decode alone, as only whole
    chunks, then the rest; an error is V8's SyntaxError with simdutf's error's words."""
    length = len(text)
    outlen = _js_bin_base64_maximal(text)
    # :2383, `base64_length_from_binary(outlen / 3 * 3)` is `outlen / 3 * 4` with or without padding.
    safe = min(length, outlen // 3 * 4)
    done = safe == length
    out = _js_b_bytearray()
    error, count = _js_bin_base64_details(text, 0, safe, alphabet, handling if done else "only-full-chunks", None, out)
    if error == _JS_BIN_B64_OK and not done:
        # :2420
        error, _count = _js_bin_base64_details(text, count, length, alphabet, handling, outlen - len(out), out)
    if error == _JS_BIN_B64_SMALL:
        raise TypeError("crabpot: a base64 text whose output outgrows simdutf's estimate is outside the subset")
    if error != _JS_BIN_B64_OK:
        raise _JsSyntaxError(_JS_BIN_B64_WORDS[error])
    return out


def _js_bin_uint8array_from_base64(text=_JS_UNDEFINED, options=_JS_UNDEFINED, *_extra):
    """`Uint8Array.fromBase64(string, options)`: a Uint8Array (never a Buffer, even called on Buffer)."""
    if not isinstance(text, str):
        raise _JsTypeError("input argument must be a string")
    alphabet, handling, _omit = _js_bin_base64_options(options, False)
    data = _js_bin_base64_decode(text, alphabet, handling)
    out = _JsBinUint8Array(_js_bin_buffer(len(data)), 0, len(data))
    out._js_view[:] = data
    return out


# --- J105-BYX (BYR B2): the binary classes read as values (`const B = Buffer; B.from(x)`, `Buffer.poolSize`).
def _js_bin_unbound(owner, name, bound):
    """A typed array's `from` / `of` read as a value: a class (so `_js_call_member`'s existing class test finds it at
    no cost to any other call) whose call without a receiver throws V8's TypeError, as Node's unbound one does;
    `owner.name(...)` calls `bound` with this = owner."""

    def unbound(_cls, *_args):
        raise _JsTypeError("undefined is not a constructor")

    return type(name, (), {"__new__": unbound, "_js_static_owner": owner, "_js_static_bound": bound})


_JS_BIN_STATIC_READS: _Final = {
    # The values Node answers (v26.13.0): data properties, and the functions that read no `this` (the same
    # function every read). `name` / `length` are the constructor's.
    _JsBinUint8Array: {
        "BYTES_PER_ELEMENT": 1,
        "name": "Uint8Array",
        "length": 3,
        "from": _js_bin_unbound(_JsBinUint8Array, "from", _js_bin_uint8array_from),
        "of": _js_bin_unbound(_JsBinUint8Array, "of", _js_bin_uint8array_of),
        "fromBase64": _js_bin_uint8array_from_base64,
    },
    _JsBinUint32Array: {
        "BYTES_PER_ELEMENT": 4,
        "name": "Uint32Array",
        "length": 3,
        "from": _js_bin_unbound(_JsBinUint32Array, "from", _js_bin_uint32array_from),
        "of": _js_bin_unbound(_JsBinUint32Array, "of", _js_bin_uint32array_of),
    },
    _JsBinBuffer: {
        "BYTES_PER_ELEMENT": 1,
        "name": "Buffer",
        "length": 3,
        "poolSize": _JS_BIN_POOL_SIZE,
        "from": _js_bin_buffer_from,
        "alloc": _js_bin_buffer_alloc,
        "allocUnsafe": _js_bin_buffer_alloc_unsafe,
        "allocUnsafeSlow": _js_bin_buffer_alloc_unsafe_slow,
        "isBuffer": _js_bin_buffer_is_buffer,
        "fromBase64": _js_bin_uint8array_from_base64,
    },
}


def _js_bin_static_read(cls, key):
    """`C.key` for a binary class `C` read as a value: a static Node answers (`_JS_BIN_STATIC_READS`); any other key
    (`prototype`, `concat`, `Buffer.of`, ...) stops loudly, never `undefined`."""
    table = _JS_BIN_STATIC_READS.get(cls)
    if table is not None and type(key) is str and key in table:
        return table[key]
    raise TypeError(f"crabpot: reading {_js_str(key)!r} of {cls._js_kind} is outside the subset")


_JsBinTyped._js_static_read = classmethod(_js_bin_static_read)  # type: ignore[assignment]


# --- TextEncoder / TextDecoder (UTF-8 and UTF-16LE).
@_mypyc_attr(native_class=False)
class _JsBinTextEncoder(_JsViewBase):
    """A `TextEncoder`: `encoding` is `utf-8`; `encode(string)` is a Uint8Array of UTF-8 (a lone surrogate is
    U+FFFD) and `encodeInto(string, uint8array)` writes whole characters while they fit."""

    __slots__ = ()
    _js_kind = "TextEncoder"

    def _js_read(self, key):
        if key == "encoding":
            return "utf-8"
        raise TypeError(f"crabpot: reading {_js_str(key)!r} of a TextEncoder is outside the subset")

    def _js_write(self, key, value):
        raise TypeError(f"crabpot: assigning {_js_str(key)!r} of a TextEncoder is outside the subset")

    def _js_method(self, key):
        if key == "encode":

            def encode(text=_JS_UNDEFINED, *_rest):
                data = _js_bin_utf8("" if text is _JS_UNDEFINED else _js_str(text))
                out = _JsBinUint8Array(_js_bin_buffer(len(data)), 0, len(data))
                out._js_view[:] = data
                return out

            return encode
        if key == "encodeInto":

            def encode_into(text=_JS_UNDEFINED, target=_JS_UNDEFINED, *_rest):
                if not isinstance(text, str):
                    raise _js_bin_invalid_arg_type('The "src" argument must be of type string', text)
                if not isinstance(target, _JsBinUint8Array):
                    raise _js_bin_invalid_arg_type('The "dest" argument must be an instance of Uint8Array', target)
                room = target._js_length
                written = 0
                read = 0
                units = _js_code_units(text)
                at = 0
                while at < len(units):
                    width = 1
                    unit = ord(units[at])
                    if 0xD800 <= unit < 0xDC00 and at + 1 < len(units) and 0xDC00 <= ord(units[at + 1]) < 0xE000:
                        width = 2
                    piece = _js_bin_utf8(_js_from_units(units[at : at + width]))
                    if written + len(piece) > room:
                        break
                    target._js_view[written : written + len(piece)] = piece
                    written += len(piece)
                    read += width
                    at += width
                return {"read": read, "written": written}

            return encode_into
        raise TypeError(f"crabpot: calling {_js_str(key)!r} of a TextEncoder is outside the subset")

    def _js_text(self):
        return "[object TextEncoder]"

    def _js_keys(self):
        return []

    def _js_json_text(self):
        return "{}"


def _js_bin_textencoder_new(*args):
    """`new TextEncoder()` (an argument is ignored, as Node ignores it)."""
    return _JsBinTextEncoder()


_JS_BIN_UTF8_LABELS: _Final = frozenset({"utf-8", "utf8", "unicode-1-1-utf-8"})
_JS_BIN_UTF16_LABELS: _Final = frozenset({"utf-16le", "utf-16", "ucs-2", "unicode", "csunicode", "iso-10646-ucs-2", "unicodefeff"})


@_mypyc_attr(native_class=False)
class _JsBinTextDecoder(_JsViewBase):
    """A `TextDecoder` for UTF-8 and UTF-16LE: `encoding`, `fatal`, `ignoreBOM`, and `decode(input)` (a leading
    byte order mark is dropped unless `ignoreBOM`; `fatal` makes invalid data Node's TypeError). A streaming
    `decode` and any other label are outside the subset."""

    __slots__ = ("_js_label", "_js_fatal", "_js_ignore_bom")
    _js_kind = "TextDecoder"

    def __init__(self, label, fatal, ignore_bom):
        self._js_label = label
        self._js_fatal = fatal
        self._js_ignore_bom = ignore_bom

    def _js_read(self, key):
        if key == "encoding":
            return self._js_label
        if key == "fatal":
            return self._js_fatal
        if key == "ignoreBOM":
            return self._js_ignore_bom
        raise TypeError(f"crabpot: reading {_js_str(key)!r} of a TextDecoder is outside the subset")

    def _js_write(self, key, value):
        raise TypeError(f"crabpot: assigning {_js_str(key)!r} of a TextDecoder is outside the subset")

    def _js_method(self, key):
        if key != "decode":
            raise TypeError(f"crabpot: calling {_js_str(key)!r} of a TextDecoder is outside the subset")

        def decode(data=_JS_UNDEFINED, options=_JS_UNDEFINED, *_rest):
            if options is not _JS_UNDEFINED:
                if not isinstance(options, dict):
                    raise TypeError("crabpot: TextDecoder.decode with these options is outside the subset")
                if _js_truthy(options.get("stream", _JS_UNDEFINED)):
                    raise TypeError("crabpot: a streaming TextDecoder.decode is outside the subset")
            if data is _JS_UNDEFINED:
                return ""
            if isinstance(data, _JsBinTyped):
                raw = _js_b_bytes(data._js_view)
            elif isinstance(data, _JsBinArrayBuffer):
                raw = _js_b_bytes(data._js_data)
            elif isinstance(data, _JsBinDataView):
                start = data._js_buffer._js_data
                raw = _js_b_bytes(start[data._js_offset : data._js_offset + data._js_length])
            elif isinstance(data, _JS_BYTES):
                raw = _js_b_bytes(data)
            else:
                raise _js_bin_node_error(
                    _JsBinCodedTypeError,
                    "ERR_INVALID_ARG_TYPE",
                    'The "list" argument must be an instance of SharedArrayBuffer, ArrayBuffer or ArrayBufferView.',
                )
            return self._js_decode(raw)

        return decode

    def _js_decode(self, raw):
        if self._js_label == "utf-8":
            if self._js_fatal:
                try:
                    text = raw.decode("utf-8")
                except UnicodeDecodeError:
                    raise _js_bin_node_error(
                        _JsBinCodedTypeError,
                        "ERR_ENCODING_INVALID_ENCODED_DATA",
                        "The encoded data was not valid for encoding utf-8",
                    ) from None
            else:
                text = raw.decode("utf-8", "replace")
            if not self._js_ignore_bom and text[:1] == "\ufeff":
                text = text[1:]
            return text
        if self._js_fatal:
            raise TypeError("crabpot: a fatal UTF-16LE TextDecoder is outside the subset")
        text = raw.decode("utf-16-le", "replace")
        if not self._js_ignore_bom and text[:1] == "\ufeff":
            text = text[1:]
        return text

    def _js_text(self):
        return "[object TextDecoder]"

    def _js_keys(self):
        return []

    def _js_json_text(self):
        return "{}"


_JS_BIN_WHATWG_LABELS: _Final = frozenset(
    # J105-BYX (BYR m1): every label of Node v26.13.0's `internal/encoding` table (WHATWG Encoding), as Node
    # holds it; a label outside it is Node's ERR_ENCODING_NOT_SUPPORTED, one inside it this port lacks is refused.
    (
        "unicode-1-1-utf-8 unicode11utf8 unicode20utf8 utf8 utf-8 x-unicode20utf8 866 cp866 csibm866 ibm866 "
        "csisolatin2 iso-8859-2 iso-ir-101 iso8859-2 iso88592 iso_8859-2 iso_8859-2:1987 l2 latin2 csisolatin3 "
        "iso-8859-3 iso-ir-109 iso8859-3 iso88593 iso_8859-3 iso_8859-3:1988 l3 latin3 csisolatin4 iso-8859-4 iso- "
        "ir-110 iso8859-4 iso88594 iso_8859-4 iso_8859-4:1988 l4 latin4 csisolatincyrillic cyrillic iso-8859-5 iso- "
        "ir-144 iso8859-5 iso88595 iso_8859-5 iso_8859-5:1988 arabic asmo-708 csiso88596e csiso88596i "
        "csisolatinarabic ecma-114 iso-8859-6 iso-8859-6-e iso-8859-6-i iso-ir-127 iso8859-6 iso88596 iso_8859-6 "
        "iso_8859-6:1987 csisolatingreek ecma-118 elot_928 greek greek8 iso-8859-7 iso-ir-126 iso8859-7 iso88597 "
        "iso_8859-7 iso_8859-7:1987 sun_eu_greek csiso88598e csisolatinhebrew hebrew iso-8859-8 iso-8859-8-e iso- "
        "ir-138 iso8859-8 iso88598 iso_8859-8 iso_8859-8:1988 visual csiso88598i iso-8859-8-i logical csisolatin6 "
        "iso-8859-10 iso-ir-157 iso8859-10 iso885910 l6 latin6 iso-8859-13 iso8859-13 iso885913 iso-8859-14 "
        "iso8859-14 iso885914 csisolatin9 iso-8859-15 iso8859-15 iso885915 iso_8859-15 l9 iso-8859-16 cskoi8r koi "
        "koi8 koi8-r koi8_r koi8-ru koi8-u csmacintosh mac macintosh x-mac-roman dos-874 iso-8859-11 iso8859-11 "
        "iso885911 tis-620 windows-874 cp1250 windows-1250 x-cp1250 cp1251 windows-1251 x-cp1251 ansi_x3.4-1968 ascii "
        "cp1252 cp819 csisolatin1 ibm819 iso-8859-1 iso-ir-100 iso8859-1 iso88591 iso_8859-1 iso_8859-1:1987 l1 "
        "latin1 us-ascii windows-1252 x-cp1252 cp1253 windows-1253 x-cp1253 cp1254 csisolatin5 iso-8859-9 iso-ir-148 "
        "iso8859-9 iso88599 iso_8859-9 iso_8859-9:1989 l5 latin5 windows-1254 x-cp1254 cp1255 windows-1255 x-cp1255 "
        "cp1256 windows-1256 x-cp1256 cp1257 windows-1257 x-cp1257 cp1258 windows-1258 x-cp1258 x-mac-cyrillic x-mac- "
        "ukrainian chinese csgb2312 csiso58gb231280 gb2312 gb_2312 gb_2312-80 gbk iso-ir-58 x-gbk gb18030 big5 "
        "big5-hkscs cn-big5 csbig5 x-x-big5 cseucpkdfmtjapanese euc-jp x-euc-jp csiso2022jp iso-2022-jp csshiftjis "
        "ms932 ms_kanji shift-jis shift_jis sjis windows-31j x-sjis cseuckr csksc56011987 euc-kr iso-ir-149 korean "
        "ks_c_5601-1987 ks_c_5601-1989 ksc5601 ksc_5601 windows-949 csiso2022kr hz-gb-2312 iso-2022-cn iso-2022-cn- "
        "ext iso-2022-kr replacement unicodefffe utf-16be csunicode iso-10646-ucs-2 ucs-2 unicode unicodefeff "
        "utf-16le utf-16 x-user-defined"
    ).split()
)


def _js_bin_textdecoder_new(label=_JS_UNDEFINED, options=_JS_UNDEFINED, *_rest):
    """`new TextDecoder(label, {fatal, ignoreBOM})` in lib/internal/encoding.js's order: the label made a string,
    the options checked (an object or null, else ERR_INVALID_ARG_TYPE), then the label looked up (one outside
    WHATWG's table is ERR_ENCODING_NOT_SUPPORTED). The UTF-8 and UTF-16LE decoders are ported; another real label is
    outside the subset."""
    name = "utf-8"
    if label is not _JS_UNDEFINED and not isinstance(label, str):
        if not _js_is_primitive(label):
            raise TypeError("crabpot: a TextDecoder label that is not a primitive is outside the subset")
        label = _js_str(label)
    if options is not _JS_UNDEFINED and options is not None and not isinstance(options, dict):
        if _js_is_primitive(options):
            raise _js_bin_invalid_arg_type('The "options" argument must be of type object', options)
        raise TypeError("crabpot: TextDecoder options that are no plain object are outside the subset")
    if label is not _JS_UNDEFINED:
        key = label.strip(" \t\n\f\r").lower()
        if key in _JS_BIN_UTF8_LABELS:
            name = "utf-8"
        elif key in _JS_BIN_UTF16_LABELS:
            name = "utf-16le"
        elif label not in _JS_BIN_WHATWG_LABELS and key not in _JS_BIN_WHATWG_LABELS:
            raise _js_bin_node_error(
                _JsBinNodeRangeError, "ERR_ENCODING_NOT_SUPPORTED", f'The "{label}" encoding is not supported'
            )
        else:
            raise TypeError(f"crabpot: a TextDecoder for the label {label!r} is outside the subset")
    fatal = ignore = False
    if isinstance(options, dict):
        fatal = _js_truthy(options.get("fatal", _JS_UNDEFINED))
        ignore = _js_truthy(options.get("ignoreBOM", _JS_UNDEFINED))
    return _JsBinTextDecoder(name, fatal, ignore)


# ---------------------------------------------------------------- J105-G1B (row 5): `node:crypto` `createHash`
# (lib/internal/crypto/hash.js of Node v26.13.0, on Python's `hashlib`). The algorithms modelled are the six hashlib
# always has; OpenSSL looks a name up without regard to case, so each name is the lower-cased one of Node's
# `crypto.getHashes()` (MEASURED on v26.13.0) that means the same digest. A name Node knows but this table does not
# (SHA-3, BLAKE2, SHAKE, RIPEMD, SM3, MD5-SHA1) is a loud stop; any other name is Node's `Digest method not supported`.
# `hashlib` is imported by the first `createHash` (its OpenSSL load is about 1 ms; `_binary` loads for every Buffer or
# typed array, most of which never hash).

_JS_BIN_HASHES: _Final = {
    "md5": "md5", "rsa-md5": "md5", "md5withrsaencryption": "md5", "ssl3-md5": "md5",
    "sha1": "sha1", "sha-1": "sha1", "rsa-sha1": "sha1", "rsa-sha1-2": "sha1", "sha1withrsaencryption": "sha1",
    "ssl3-sha1": "sha1",
    "sha224": "sha224", "sha-224": "sha224", "sha2-224": "sha224", "rsa-sha224": "sha224",
    "sha224withrsaencryption": "sha224",
    "sha256": "sha256", "sha-256": "sha256", "sha2-256": "sha256", "rsa-sha256": "sha256",
    "sha256withrsaencryption": "sha256",
    "sha384": "sha384", "sha-384": "sha384", "sha2-384": "sha384", "rsa-sha384": "sha384",
    "sha384withrsaencryption": "sha384",
    "sha512": "sha512", "sha-512": "sha512", "sha2-512": "sha512", "rsa-sha512": "sha512",
    "sha512withrsaencryption": "sha512",
}
# Node v26.13.0's `crypto.getHashes()` lower-cased (MEASURED): a name in it is a digest Node computes.
_JS_BIN_NODE_HASHES: _Final = frozenset(
    "rsa-md5 rsa-ripemd160 rsa-sha1 rsa-sha1-2 rsa-sha224 rsa-sha256 rsa-sha3-224 rsa-sha3-256 rsa-sha3-384 "
    "rsa-sha3-512 rsa-sha384 rsa-sha512 rsa-sha512/224 rsa-sha512/256 rsa-sm3 blake2b-512 blake2b512 blake2s-256 "
    "blake2s256 id-rsassa-pkcs1-v1_5-with-sha3-224 id-rsassa-pkcs1-v1_5-with-sha3-256 "
    "id-rsassa-pkcs1-v1_5-with-sha3-384 id-rsassa-pkcs1-v1_5-with-sha3-512 keccak-224 keccak-256 keccak-384 "
    "keccak-512 keccak-kmac-128 keccak-kmac-256 keccak-kmac128 keccak-kmac256 md5 md5-sha1 md5withrsaencryption "
    "ripemd ripemd-160 ripemd160 ripemd160withrsa rmd160 sha-1 sha-224 sha-256 sha-256/192 sha-384 sha-512 "
    "sha-512/224 sha-512/256 sha1 sha1withrsaencryption sha2-224 sha2-256 sha2-256/192 sha2-384 sha2-512 "
    "sha2-512/224 sha2-512/256 sha224 sha224withrsaencryption sha256 sha256-192 sha256withrsaencryption sha3-224 "
    "sha3-256 sha3-384 sha3-512 sha384 sha384withrsaencryption sha512 sha512-224 sha512-224withrsaencryption "
    "sha512-256 sha512-256withrsaencryption sha512withrsaencryption shake-128 shake-256 shake128 shake256 sm3 "
    "sm3withrsaencryption ssl3-md5 ssl3-sha1".split()
)
_JS_BIN_HASH_DATA: _Final = (
    'The "data" argument must be of type string or an instance of Buffer, TypedArray, or DataView'
)


def _js_bin_finalized():
    return _js_bin_node_error(_JsBinCodedError, "ERR_CRYPTO_HASH_FINALIZED", "Digest already called")


@_mypyc_attr(native_class=False)
class _JsBinCodedError(_JsError):
    """An `Error` Node throws with a `code` (`Error [ERR_X]: message` as a string)."""

    _js_own = frozenset({"code"})
    code = ""

    def toString(self):
        return f"Error [{self.code}]: {self.message}"


@_mypyc_attr(native_class=False)
class _JsBinHash(_JsViewBase):
    """A `Hash` of `createHash(algorithm)`: `update(data, inputEncoding)` and `digest(outputEncoding)` as
    lib/internal/crypto/hash.js runs them; every other member, and a method read as a value, is a loud stop."""

    __slots__ = ("_js_hash", "_js_done")
    _js_kind = "Hash"

    def __init__(self, name):
        import hashlib as _js_bin_hashlib

        self._js_hash = _js_bin_hashlib.new(name)
        self._js_done = False

    def _js_update(self, data=_JS_UNDEFINED, encoding=_JS_UNDEFINED, *_extra):
        # `encoding || getDefaultEncoding()`, then the finalized check, then the data's type.
        if self._js_done:
            raise _js_bin_finalized()
        if isinstance(data, str):
            name = _js_bin_encoding(encoding) if isinstance(encoding, str) else None
            if name == "hex" and len(_js_code_units(data)) % 2:
                raise _js_bin_node_error(
                    _JsBinNodeTypeError,
                    "ERR_INVALID_ARG_VALUE",
                    f"The argument 'encoding' is invalid for data of length {len(_js_code_units(data))}. Received "
                    f"{_js_bin_inspect_string(encoding)}",
                )
            # An encoding Node does not name (or none, or 'buffer') reads the string as UTF-8.
            self._js_hash.update(_js_bin_encode(data, "utf8" if name is None else name))
        elif isinstance(data, (_JsTypedBase, _JsBinDataView)):
            self._js_hash.update(_js_bin_view_bytes(data))
        elif isinstance(data, _JS_BYTES):
            self._js_hash.update(data)
        elif _js_is_primitive(data) or data is None or data is _JS_UNDEFINED or type(data) is dict:
            raise _js_bin_invalid_arg_type(_JS_BIN_HASH_DATA, data)
        else:
            raise TypeError("crabpot: hash.update of this value is outside the subset")
        return self

    def _js_digest(self, encoding=_JS_UNDEFINED, *_extra):
        if self._js_done:
            raise _js_bin_finalized()
        self._js_done = True
        data = self._js_hash.digest()
        name = None if not _js_truthy(encoding) else _js_bin_encoding(_js_str(encoding))
        if name is None:
            return _js_bin_own_buffer(data)
        return _js_bin_decode(data, name)

    def _js_read(self, key):
        raise TypeError(f"crabpot: reading {_js_str(key)!r} of a Hash is outside the subset")

    def _js_write(self, key, value):
        raise TypeError(f"crabpot: assigning {_js_str(key)!r} of a Hash is outside the subset")

    def _js_method(self, key):
        if key == "update":
            return self._js_update
        if key == "digest":
            return self._js_digest
        raise TypeError(f"crabpot: calling {_js_str(key)!r} of a Hash is outside the subset")

    def _js_text(self):
        return "[object Object]"

    def _js_keys(self):
        raise TypeError("crabpot: the keys of a Hash are outside the subset")

    def _js_json_text(self):
        raise TypeError("crabpot: JSON of a Hash is outside the subset")


def _js_bin_view_bytes(view):
    """The bytes an ArrayBufferView covers (a typed array's elements as stored, a DataView's range)."""
    if isinstance(view, _JsBinDataView):
        return _js_b_bytes(view._js_buffer._js_data[view._js_offset : view._js_offset + view._js_length])
    return _js_b_bytes(view._js_view.cast("B") if view._js_view.format != "B" else view._js_view)


def _js_bin_create_hash(algorithm=_JS_UNDEFINED, *_options):
    """`createHash(algorithm[, options])` of `node:crypto`: a string algorithm (else ERR_INVALID_ARG_TYPE) that
    OpenSSL knows (else Node's `Digest method not supported`); options are outside the subset."""
    if _options and _options[0] is not _JS_UNDEFINED:
        raise TypeError("crabpot: createHash options are outside the subset")
    if not isinstance(algorithm, str):
        raise _js_bin_invalid_arg_type('The "algorithm" argument must be of type string', algorithm)
    key = algorithm.lower()
    name = _JS_BIN_HASHES.get(key)
    if name is None:
        if key in _JS_BIN_NODE_HASHES:
            raise TypeError(f"crabpot: createHash({algorithm!r}) is outside the subset")
        raise _JsError("Digest method not supported")
    return _JsBinHash(name)

# crabpot runtime submodule `_numeric` (J105-RTS): number and BigInt operators few programs use: loose equality

# (`==`, `!=`), unary `+`, `**`, the bitwise and shift operators, and `Math.fround`. Moved out of the core unchanged
# (owner ruling 2026-12-22 "core limit": core <= 455,000 B source); a program loads this file only when one of these
# helpers runs. Every name here is also a name of the core (`__all__`).
from .runtime import (  # noqa: F401
    _JS_BIGINT_TEXT,
    _JS_BIG_MAX_BITS,
    _JS_BIT_PLAIN,
    _JS_SAFE_MAX,
    _JS_SAFE_MIN,
    _JS_UNDEFINED,
    _JS_WHITESPACE,
    _JsBigInt,
    _JsRangeError,
    _JsSymbol,
    _JsTypeError,
    _js_b_OverflowError,
    _js_big_shift,
    _js_bigint_operands,
    _js_bitwise_slow,
    _js_double_out,
    _js_float_pair,
    _js_is_primitive,
    _js_math,
    _js_num,
    _js_number_arg,
    _js_struct,
    _js_to_int32,
    _js_to_number,
    _js_to_numeric,
    _js_to_primitive,
)

__all__ = [
    "_js_big_eq_decimal",
    "_js_loose_eq",
    "_js_loose_ne",
    "_js_pos",
    "_js_pow",
    "_js_pow_double",
    "_js_shl",
    "_js_bitwise_int32",
    "_js_band",
    "_js_bor",
    "_js_bxor",
    "_js_ushr",
    "_js_bnot",
    "_js_big_and",
    "_js_big_or",
    "_js_big_xor",
    "_js_big_shl",
    "_js_big_ushr",
    "_js_big_not",
    "_js_fround",
]


def _js_big_eq_decimal(value, text):
    """J105-OPX: `value == StringToBigInt(text)` for a signed decimal `text`, the answer `int(text)`
    gives without its limit: Python refuses to convert more than 4,300 digits (`ValueError`), JS
    answers. A value whose bit length cannot match the digit count is not equal (no conversion); a
    long one that can is read in chunks."""
    negative = text[0] == "-"
    digits = text.lstrip("+-").lstrip("0")
    if not digits or not value:
        return not digits and not value
    if (value < 0) != negative:
        return False
    magnitude = abs(value)
    if len(digits) <= 4000:
        return magnitude == int(digits)
    # 10**(n-1) <= magnitude < 10**n: its bit length lies between those of the two powers.
    bits = magnitude.bit_length()
    if not (len(digits) - 1) * 3.3219280948873623 - 1 < bits < len(digits) * 3.3219280948873623 + 2:
        return False
    total = 0
    for start in range(0, len(digits), 4000):
        chunk = digits[start : start + 4000]
        total = total * 10 ** len(chunk) + int(chunk)
    return magnitude == total


def _js_loose_eq(left, right):
    """`left == right`, IsLooselyEqual: `null == undefined` and nothing else is; a number against
    a string or a boolean by ToNumber; a BigInt by its exact value (a string read as StringToBigInt,
    false where it is none); an object against a primitive through ToPrimitive (hint default); two
    objects by identity."""
    # J105-OP1: the exact types first, each the answer of the general path below.
    kind_l, kind_r = type(left), type(right)
    if kind_l is str and kind_r is str:
        return left == right
    if (kind_l is int or kind_l is float) and (kind_r is int or kind_r is float):
        return _js_num(left) == _js_num(right)
    nullish_l = left is None or left is _JS_UNDEFINED
    nullish_r = right is None or right is _JS_UNDEFINED
    if nullish_l or nullish_r:
        return nullish_l and nullish_r
    if kind_l is _JsSymbol or kind_r is _JsSymbol:
        # J105-TF1X (B3): a Symbol is a primitive equal only to itself; against an object, that
        # object's ToPrimitive (hint default), which may answer a Symbol.
        other = right if kind_l is _JsSymbol else left
        if type(other) is _JsSymbol or _js_is_primitive(other):
            return left is right
        other = _js_to_primitive(other, "default")
        return (left is other) if kind_l is _JsSymbol else (other is right)
    prim_l, prim_r = _js_is_primitive(left), _js_is_primitive(right)
    if not prim_l and not prim_r:
        return left is right
    if isinstance(left, bool):
        return _js_loose_eq(int(left), right)
    if isinstance(right, bool):
        return _js_loose_eq(left, int(right))
    if not prim_l:
        return _js_loose_eq(_js_to_primitive(left, "default"), right)
    if not prim_r:
        return _js_loose_eq(left, _js_to_primitive(right, "default"))
    big_l, big_r = isinstance(left, _JsBigInt), isinstance(right, _JsBigInt)
    if big_l and big_r:
        return left.value == right.value
    if big_l or big_r:
        big, other = (left, right) if big_l else (right, left)
        if isinstance(other, str):
            text = other.strip(_JS_WHITESPACE)
            if text == "":
                return big.value == 0
            if not _JS_BIGINT_TEXT.match(text):
                return False
            if text[:2].lower() in ("0x", "0o", "0b"):
                return big.value == int(text[2:], {"x": 16, "o": 8, "b": 2}[text[1].lower()])
            return _js_big_eq_decimal(big.value, text)
        other = _js_num(other)
        if other != other or other in (_js_math.inf, -_js_math.inf):
            return False
        return big.value == other
    if isinstance(left, str) and isinstance(right, str):
        return left == right
    return _js_num(_js_to_number(left)) == _js_num(_js_to_number(right))


def _js_loose_ne(left, right):
    """`left != right`: not IsLooselyEqual."""
    return not _js_loose_eq(left, right)


def _js_pos(value):
    """Unary `+`: ToNumber after ToPrimitive (hint number); a BigInt is JS's TypeError. An integral
    double within 2^53 is answered as an int (crabpot's spelling), -0 stays a float."""
    kind = type(value)
    if kind is int and _JS_SAFE_MIN <= value <= _JS_SAFE_MAX:
        return value
    if kind is not float:
        value = _js_to_number(_js_to_primitive(value))
    return _js_double_out(value) if isinstance(value, float) else value


def _js_pow(base, exponent):
    """`base ** exponent` (J105-OP2, `**=`): Number::exponentiate on doubles (a NaN exponent, `±1 **
    ±Infinity` and a negative base to a non-integer power are NaN; a zero base to a negative power
    and an overflow are a signed Infinity); two BigInts exactly (a negative exponent and an answer
    wider than V8's limit are its RangeErrors)."""
    # J105-BIX: two doubles (a float, or an int in the exact range) are their own ToNumeric: the
    # number answer straight away (`**` of any operands compiles to this helper since the owner
    # ruling of 2026-12-22).
    kind_b, kind_e = type(base), type(exponent)
    if (kind_b is float or kind_b is int and _JS_SAFE_MIN <= base <= _JS_SAFE_MAX) and (
        kind_e is float or kind_e is int and _JS_SAFE_MIN <= exponent <= _JS_SAFE_MAX
    ):
        return _js_pow_double(float(base), float(exponent))
    base, exponent = _js_to_numeric(base), _js_to_numeric(exponent)
    if isinstance(base, _JsBigInt) or isinstance(exponent, _JsBigInt):
        a, b = _js_bigint_operands(base, exponent)
        if b < 0:
            raise _JsRangeError("Exponent must be positive")
        if abs(a) > 1 and b > 0 and (
            (abs(a).bit_length() - 1) * b >= _JS_BIG_MAX_BITS
            # J105-BIX (M3): b * log2|a| is the answer's width to well within one bit (a double's
            # log2 of an int is exact to 1e-15), so past the limit plus one it is V8's RangeError
            # before any work; only a width within a bit or two of the limit is computed.
            or b * _js_math.log2(abs(a)) > _JS_BIG_MAX_BITS + 2
        ):
            raise _JsRangeError("Maximum BigInt size exceeded")
        power = a**b
        if power.bit_length() > _JS_BIG_MAX_BITS:
            raise _JsRangeError("Maximum BigInt size exceeded")
        return _JsBigInt(power)
    return _js_pow_double(*_js_float_pair(base, exponent))


def _js_pow_double(x, y):
    """Number::exponentiate of two floats, as V8's `math::pow` answers it (`_js_pow`)."""
    if y != y:
        return _js_math.nan
    if y == 0:
        return 1
    if x != x or (abs(x) == 1 and y in (_js_math.inf, -_js_math.inf)):
        return _js_math.nan
    # J105-BIX: V8's `math::pow` (src/numbers/ieee754.cc, Node v26.13.0 = V8 14.6.202.34, default
    # `--use-std-math-pow`) answers `x ** 2` as `x * x` and `x ** 0.5` as `sqrt(x + 0)` (`Infinity`
    # for -Infinity) before `std::pow`, which can differ from pow in the last bit (proof:
    # docs/compiler/bigint.md section 4, 1.8M pairs by bits).
    if y == 2:
        return _js_double_out(x * x)
    if y == 0.5:
        if x in (_js_math.inf, -_js_math.inf):
            return _js_math.inf
        return _js_double_out(_js_math.sqrt(x + 0)) if x >= 0 else _js_math.nan
    odd = y.is_integer() and abs(y) < 2**53 and int(y) % 2 == 1
    if x == 0:
        negative = odd and _js_math.copysign(1.0, x) < 0
        if y > 0:
            return -0.0 if negative else 0
        return -_js_math.inf if negative else _js_math.inf
    try:
        return _js_double_out(_js_math.pow(x, y))
    except _js_b_OverflowError:
        return -_js_math.inf if x < 0 and odd else _js_math.inf
    except ValueError:
        return _js_math.nan


def _js_shl(left, right):
    """`left << right`: ToInt32 of the left, the count mod 32, the result wrapped to Int32."""
    kind_l, kind_r = type(left), type(right)
    if (kind_l is not int and kind_l is not float or kind_r is not int and kind_r is not float) and (
        kind_l not in _JS_BIT_PLAIN or kind_r not in _JS_BIT_PLAIN
    ):
        return _js_bitwise_slow(left, right, _js_shl, _js_big_shl)
    n = (_js_to_int32(left) << (_js_to_int32(right) & 31)) & 0xFFFFFFFF
    return n - 0x100000000 if n >= 0x80000000 else n


# J103-U6 (B4): the bitwise operators on numbers, each operand ToInt32 (`>>>`'s left ToUint32) as
# `<<` and `>>` take them (J88-2, J89-4a); a BigInt operand is outside these (the compiler lowers
# an operator with a proven BigInt operand to the `_js_big_*` helpers below instead).
def _js_bitwise_int32(left, right):
    """The two operands as Int32, or `None` where one is a BigInt or an object (J105-OPX, J105-BI1:
    the caller answers through `_js_bitwise_slow`: ToNumeric once, then the `_js_big_*` operator
    for a BigInt, exact for two, JS's TypeError for a mix)."""
    kind_l, kind_r = type(left), type(right)
    if (kind_l is not int and kind_l is not float or kind_r is not int and kind_r is not float) and (
        kind_l not in _JS_BIT_PLAIN or kind_r not in _JS_BIT_PLAIN
    ):
        return None
    return _js_to_int32(left), _js_to_int32(right)


def _js_band(left, right):
    """`left & right`: ToInt32 of each, their AND (an int in Int32 range)."""
    pair = _js_bitwise_int32(left, right)
    if pair is None:
        return _js_bitwise_slow(left, right, _js_band, _js_big_and)
    return pair[0] & pair[1]


def _js_bor(left, right):
    """`left | right`: ToInt32 of each, their OR (an int in Int32 range)."""
    pair = _js_bitwise_int32(left, right)
    if pair is None:
        return _js_bitwise_slow(left, right, _js_bor, _js_big_or)
    return pair[0] | pair[1]


def _js_bxor(left, right):
    """`left ^ right`: ToInt32 of each, their XOR (an int in Int32 range)."""
    pair = _js_bitwise_int32(left, right)
    if pair is None:
        return _js_bitwise_slow(left, right, _js_bxor, _js_big_xor)
    return pair[0] ^ pair[1]


def _js_ushr(left, right):
    """`left >>> right`: ToUint32 of the left, the count mod 32, the zero-filling shift (an int in
    [0, 2**32))."""
    pair = _js_bitwise_int32(left, right)
    if pair is None:
        return _js_bitwise_slow(left, right, _js_ushr, _js_big_ushr)
    return (pair[0] & 0xFFFFFFFF) >> (pair[1] & 31)


def _js_bnot(value):
    """`~value`: ToInt32, its complement (an int in Int32 range); J105-BI1: ToNumeric first, so a
    BigInt (or an object whose `valueOf` answers one) is complemented exactly."""
    kind = type(value)
    if kind is not int and kind is not float and kind not in _JS_BIT_PLAIN:
        value = _js_to_numeric(value)
        if isinstance(value, _JsBigInt):
            return _JsBigInt(~value.value)
    return ~_js_to_int32(value)


def _js_big_and(left, right):
    a, b = _js_bigint_operands(left, right)
    return _JsBigInt(a & b)


def _js_big_or(left, right):
    a, b = _js_bigint_operands(left, right)
    return _JsBigInt(a | b)


def _js_big_xor(left, right):
    a, b = _js_bigint_operands(left, right)
    return _JsBigInt(a ^ b)


def _js_big_shl(left, right):
    a, b = _js_bigint_operands(left, right)
    return _js_big_shift(a, b)


def _js_big_ushr(left, right):
    _js_bigint_operands(left, right)
    raise _JsTypeError("BigInts have no unsigned right shift, use >> instead")


def _js_big_not(value):
    value = _js_to_numeric(value)
    if not isinstance(value, _JsBigInt):
        raise TypeError("crabpot: ~ of a value proven a BigInt that is not one is outside the subset")
    return _JsBigInt(~value.value)


def _js_fround(value):
    """`Math.fround`: the nearest float32 (ties to even), as a double; past the float32 range an
    infinity, NaN NaN, -0 -0."""
    number = float(_js_num(_js_number_arg(value)))
    try:
        rounded = _js_struct.unpack("<f", _js_struct.pack("<f", number))[0]
    except _js_b_OverflowError:
        rounded = _js_math.copysign(_js_math.inf, number)
    return _js_double_out(rounded)

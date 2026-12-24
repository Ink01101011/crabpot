# crabpot runtime submodule `_math` (J105-OC2). Adapted from src/base/ieee754.cc of
# Node v26.13.0's V8, itself adapted from fdlibm; both notices follow.
# Copyright (C) 1993 by Sun Microsystems, Inc. All rights reserved. Developed at SunSoft, a Sun Microsystems, Inc. business.
# Permission to use, copy, modify, and distribute this software is freely granted, provided that this notice is preserved.
# Copyright 2016 the V8 project authors. All rights reserved. Redistribution and use in source and binary forms, with or
# without modification, are permitted provided that the following conditions are met:
# * Redistributions of source code must retain the above copyright notice, this list of conditions and the following
# disclaimer.
# * Redistributions in binary form must reproduce the above copyright notice, this list of conditions and the following
# disclaimer in the documentation and/or other materials provided with the distribution.
# * Neither the name of Google Inc. nor the names of its contributors may be used to endorse or promote products derived from
# this software without specific prior written permission.
# THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES,
# INCLUDING, BUT NOT LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
# DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL,
# EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF
# USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT
# LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS SOFTWARE, EVEN IF ADVISED
# OF THE POSSIBILITY OF SUCH DAMAGE.
from .runtime import (  # noqa: F401
    _Final,
    _JS_BUILTIN_VALUES,
    _JsBuiltin,
    _js_double_out,
    _js_importlib,
    _js_math,
    _js_math_arg,
    _js_struct,
    _js_to_int32,
)

__all__ = [
    "_JS_MT_FUSE",
    "_js_mt_twice",
    "_js_mt_once",
    "_js_mt_fuse",
    "_js_mt_word",
    "_js_mt_from",
    "_js_mt_cut",
    "_js_mt_poly",
    "_js_mt_of",
    "_js_mt_log_edge",
    "_js_mt_log_split",
    "_js_mt_log_series",
    "_js_mt_log",
    "_js_mt_log2",
    "_js_mt_log10",
    "_js_mt_split",
    "_js_mt_exp",
    "_js_mt_cbrt",
    "_JS_MT_HALF_PI",
    "_JS_MT_HALF_PI_LOW",
    "_js_mt_arc_series",
    "_js_mt_acos",
    "_js_mt_asin",
    "_js_mt_atan",
    "_js_mt_reduce",
    "_js_mt_tan",
    "_js_mt_wave",
    "_js_mt_sin",
    "_js_mt_cos",
    "_js_mt_sqrt",
    "_js_mt_log1p",
    "_js_mt_expm1",
    "_js_mt_grow",
    "_js_mt_sinh",
    "_js_mt_cosh",
    "_js_mt_tanh",
    "_js_mt_asinh",
    "_js_mt_acosh",
    "_js_mt_atanh",
    "_js_mt_atan2",
    "_js_mt_hypot",
    "_js_mt_imul",
    "_js_mt_value",
]

# V8's arm64 build rounds `a * b + c` once, its x64 build twice, so Node's own answers differ by machine in the last bit of
# about one value in a thousand: `f(a, b, c)` below is what the Node of this machine does, chosen at the first use.
_JS_MT_FUSE: list = []


def _js_mt_twice(a, b, c):
    return a * b + c


def _js_mt_once(a, b, c):
    """`math.fma`, which Python has from 3.13 on."""
    near = a * b + c
    if near - near != 0:
        return near
    (p, q), (r, s), (t, u) = a.as_integer_ratio(), b.as_integer_ratio(), c.as_integer_ratio()
    exact = p * r * u + t * q * s
    return exact / (q * s * u) if exact else near


def _js_mt_fuse():
    if not _JS_MT_FUSE:
        arm = _js_importlib.import_module("platform").machine().lower() in ("arm64", "aarch64")
        _JS_MT_FUSE.append(getattr(_js_math, "fma", _js_mt_once) if arm else _js_mt_twice)
    return _JS_MT_FUSE[0]


def _js_mt_word(x):
    """The high 32 bits of `abs(x)`."""
    return _js_struct.unpack(">I", _js_struct.pack(">d", x)[:4])[0] & 0x7FFFFFFF


def _js_mt_from(word, low=0):
    return _js_struct.unpack(">d", _js_struct.pack(">II", word, low))[0]


def _js_mt_cut(x):
    """`x` with its low 32 bits cleared."""
    return _js_struct.unpack(">d", _js_struct.pack(">d", x)[:4] + bytes(4))[0]


def _js_mt_poly(x, total, *rest):
    f = _js_mt_fuse()
    for k in rest:
        total = f(x, total, k)
    return total


def _js_mt_of(raw):
    return lambda value: _js_double_out(raw(float(_js_math_arg(value))))


def _js_mt_log_edge(x):
    return x if x > 0 else -_js_math.inf if x == 0 else _js_math.nan


def _js_mt_log_split(x):
    """`x` as `m * 2**k`, `m` about sqrt(1/2) to sqrt(2)."""
    m, k = _js_math.frexp(x)
    return (m, k) if _js_mt_word(m * 2) >= 0x3FF6A09C else (m * 2, k - 1)


def _js_mt_log_series(s):
    z = s * s
    w = z * z
    even = w * _js_mt_poly(w, 0.15313837699209373, 0.22222198432149784, 0.3999999999940942)
    return z * _js_mt_poly(w, 0.14798198605116586, 0.1818357216161805, 0.2857142874366239, 0.6666666666666735) + even


@_js_mt_of
def _js_mt_log(x):
    if not 0 < x < _js_math.inf:
        return _js_mt_log_edge(x)
    f = _js_mt_fuse()
    m, k = _js_mt_log_split(x)
    hi, lo = 0.6931471803691238, 1.9082149292705877e-10
    d = m - 1.0
    word = _js_mt_word(_js_math.frexp(x)[0]) & 0xFFFFF
    if (2 + word) & 0xFFFFF < 3:
        if d == 0:
            return f(k, hi, k * lo) + 0.0
        r = d * d * f(-0.3333333333333333, d, 0.5)
        return f(k, hi, -(f(-k, lo, r) - d)) if k else d - r
    s = d / (2.0 + d)
    r = _js_mt_log_series(s)
    if (word - 0x6147A) | (0x6B851 - word) > 0:
        h = 0.5 * d * d
        return f(k, hi, -((h - f(s, h + r, k * lo)) - d)) if k else d - f(-s, h + r, h)
    return f(k, hi, -(f(s, d - r, -(k * lo)) - d)) if k else f(-s, d - r, d)


@_js_mt_of
def _js_mt_log2(x):
    if x == 1 or not 0 < x < _js_math.inf:
        return 0.0 if x == 1 else _js_mt_log_edge(x)
    f = _js_mt_fuse()
    m, k = _js_mt_log_split(x)
    d = m - 1.0
    h = 0.5 * d * d
    s = d / (2.0 + d)
    hi = _js_mt_cut(d - h)
    lo = (d - hi) - h + s * (h + _js_mt_log_series(s))
    a = hi * 1.4426950407214463
    w = k + a
    return f(lo + hi, 1.6751713164886512e-10, lo * 1.4426950407214463) + ((k - w) + a) + w


@_js_mt_of
def _js_mt_log10(x):
    if x == 1 or not 0 < x < _js_math.inf:
        return 0.0 if x == 1 else _js_mt_log_edge(x)
    f = _js_mt_fuse()
    m, k = _js_math.frexp(x)
    if k > 0:
        m, k = m * 2, k - 1
    return f(k, 0.30102999566361177, f(k, 3.694239077158931e-13, 0.4342944819032518 * _js_mt_log(m)))


def _js_mt_split(x):
    f = _js_mt_fuse()
    half = 0.5 if x > 0 else -0.5
    k = int(2 * half if _js_mt_word(x) < 0x3FF0A2B2 else f(1.4426950408889634, x, half))
    return k, f(-k, 0.6931471803691238, x), k * 1.9082149292705877e-10


@_js_mt_of
def _js_mt_exp(x):
    if not x <= 709.782712893384:
        return x * _js_math.inf
    if x < -745.1332191019411:
        return 0.0
    f = _js_mt_fuse()
    size = _js_mt_word(x)
    k = 0
    if size > 0x3FD62E42:
        if x == 1:
            return _js_math.e
        k, hi, lo = _js_mt_split(x)
        x = hi - lo
    elif size < 0x3E300000:
        return 1.0 + x
    t = x * x
    c = _js_mt_poly(t, 4.1381367970572385e-08, -1.6533902205465252e-06, 6.613756321437934e-05, -0.0027777777777015593, 0.16666666666666602)
    c = f(-t, c, x)
    if not k:
        return 1.0 - ((x * c) / (c - 2.0) - x)
    return _js_math.ldexp(1.0 - ((lo - (x * c) / (2.0 - c)) - hi), k)


@_js_mt_of
def _js_mt_cbrt(x):
    a = abs(x)
    if not 0 < a < _js_math.inf:
        return x
    f = _js_mt_fuse()
    t = _js_mt_from(_js_mt_word(a) // 3 + 715094163 if a >= 2.0**-1022 else _js_mt_word(a * 2.0**54) // 3 + 696219795)
    r = (t * t) * (t / a)
    low = f(r, f(r, 1.6214297201053545, -1.8849797954337717), 1.87595182427177)
    t *= f(r * r * r, f(r, 0.14599619288661245, -0.758397934778766), low)
    bits = int.from_bytes(_js_struct.pack(">d", t), "big") + 0x80000000
    t = _js_mt_from(bits >> 32, bits & 0xC0000000)
    r = a / (t * t)
    t = f(t, (r - t) / (t + t + r), t)
    return t if x > 0 else -t


_JS_MT_HALF_PI: _Final = 1.5707963267948966
_JS_MT_HALF_PI_LOW: _Final = 6.123233995736766e-17


def _js_mt_arc_series(t):
    p = _js_mt_poly(t, 3.479331075960212e-05, 0.0007915349942898145, -0.04005553450067941, 0.20121253213486293, -0.3255658186224009, 0.16666666666666666)
    return t * p / _js_mt_poly(t, 0.07703815055590194, -0.6882839716054533, 2.0209457602335057, -2.403394911734414, 1.0)


@_js_mt_of
def _js_mt_acos(x):
    a = abs(x)
    if not a < 1:
        return _js_math.nan if a != 1 else 0.0 if x > 0 else _js_math.pi
    f = _js_mt_fuse()
    low = _JS_MT_HALF_PI_LOW
    if a < 0.5:
        return _JS_MT_HALF_PI - (x - f(-x, _js_mt_arc_series(x * x), low))
    z = (1.0 - a) * 0.5
    s = _js_math.sqrt(z)
    r = _js_mt_arc_series(z)
    if x < 0:
        return f(-2.0, s + f(r, s, -low), _js_math.pi)
    d = _js_mt_cut(s)
    return 2.0 * (d + f(r, s, f(-d, d, z) / (s + d)))


@_js_mt_of
def _js_mt_asin(x):
    a = abs(x)
    if not a < 1:
        return x * _JS_MT_HALF_PI if a == 1 else _js_math.nan
    f = _js_mt_fuse()
    if a < 0.5:
        return x if a < 2**-27 else f(x, _js_mt_arc_series(x * x), x)
    t = (1.0 - a) * 0.5
    s = _js_math.sqrt(t)
    r = _js_mt_arc_series(t)
    if _js_mt_word(a) >= 0x3FEF3333:
        t = _JS_MT_HALF_PI - f(2.0, f(s, r, s), -_JS_MT_HALF_PI_LOW)
    else:
        w = _js_mt_cut(s)
        c = f(-w, w, t) / (s + w)
        q = _JS_MT_HALF_PI / 2
        t = q - (f(2.0 * s, r, -f(-2.0, c, _JS_MT_HALF_PI_LOW)) - f(-2.0, w, q))
    return t if x > 0 else -t


@_js_mt_of
def _js_mt_atan(x):
    a = abs(x)
    if a < 2**-27 or x != x:
        return x
    f = _js_mt_fuse()
    h = lo = 0
    if a >= 2.4375:
        h, lo, a = _JS_MT_HALF_PI, _JS_MT_HALF_PI_LOW, -1.0 / a if a < 2.0**66 else 0.0
    elif a >= 1.1875:
        h, lo, a = 0.982793723247329, 1.3903311031230998e-17, (a - 1.5) / f(1.5, a, 1.0)
    elif a >= 0.6875:
        h, lo, a = _JS_MT_HALF_PI / 2, _JS_MT_HALF_PI_LOW / 2, (a - 1.0) / (a + 1.0)
    elif a >= 0.4375:
        h, lo, a = 0.4636476090008061, 2.2698777452961687e-17, f(2.0, a, -1.0) / (2.0 + a)
    z = a * a
    w = z * z
    odd = _js_mt_poly(w, -0.036531572744216916, -0.058335701337905735, -0.0769187620504483, -0.11111110405462356, -0.19999999999876483)
    s = _js_mt_poly(w, 0.016285820115365782, 0.049768779946159324, 0.06661073137387531, 0.09090887133436507, 0.14285714272503466, 0.3333333333333293)
    s = z * s + w * odd
    z = h - (f(a, s, -lo) - a) if h else f(-a, s, a)
    return z if x > 0 else -z


def _js_mt_reduce(x):
    """`x` as `n * pi / 2 + y + z`, for V8's middle range; a larger one takes V8 another way, which is refused."""
    a = abs(x)
    if a >= 823550:
        raise TypeError("crabpot: Math.sin, cos and tan of a number of 823550 or more is outside the subset")
    m, d = a.as_integer_ratio()
    n = int(_js_mt_fuse()(a, 0.6366197723675814, 0.5))
    # pi * 2**200
    q = (m << 201) - n * d * 0x3243F6A8885A308D313198A2E03707344A4093822299F31D008
    d <<= 201
    y = q / d
    p, e = y.as_integer_ratio()
    z = (q * e - p * d) / (d * e)
    return (n, y, z) if x > 0 else (-n, -y, -z)


@_js_mt_of
def _js_mt_tan(x):
    if x - x != 0:
        return _js_math.nan
    f = _js_mt_fuse()
    y, i = 0.0, 1
    if _js_mt_word(x) > 0x3FE921FB:
        n, x, y = _js_mt_reduce(x)
        i = 1 - 2 * (n & 1)
    if abs(x) < 2**-28 and i == 1:
        return x
    far = _js_mt_word(x) >= 0x3FE59428
    sign = -1 if far and x < 0 else 1
    if far:
        x = (_JS_MT_HALF_PI / 2 - x * sign) + (_JS_MT_HALF_PI_LOW / 2 - y * sign)
        y = 0.0
    z = x * x
    w = z * z
    r = _js_mt_poly(w, -1.8558637485527546e-05, 7.817944429395571e-05, 0.0005880412408202641, 0.0035920791075913124, 0.021869488294859542, 0.13333333333320124)
    v = z * _js_mt_poly(w, 2.590730518636337e-05, 7.140724913826082e-05, 0.0002464631348184699, 0.0014562094543252903, 0.0088632398235993, 0.05396825397622605)
    s = z * x
    r = f(0.3333333333333341, s, f(z, f(s, r + v, y), y))
    w = x + r
    if far:
        return sign * f(-2.0, x - (w * w / (w + i) - r), i)
    if i == 1:
        return w
    z = _js_mt_cut(w)
    a = -1.0 / w
    t = _js_mt_cut(a)
    return f(a, f(t, r - (z - x), f(t, z, 1.0)), t)


def _js_mt_wave(x, n):
    """The sine of `x + n * pi / 2`."""
    if x - x != 0:
        return _js_math.nan
    f = _js_mt_fuse()
    y = 0.0
    far = _js_mt_word(x) > 0x3FE921FB
    if far:
        turns, x, y = _js_mt_reduce(x)
        n += turns
    size = _js_mt_word(x)
    z = x * x
    if size < 0x3E400000:
        r = 1.0 if n & 1 else x
    elif n & 1:
        r = _js_mt_poly(z, -1.1359647557788195e-11, 2.087572321298175e-09, -2.7557314351390663e-07, 2.480158728947673e-05, -0.001388888888887411, 0.0416666666666666)
        r = f(z, z * r, -(x * y))
        q = 0 if size < 0x3FD33333 else 0.28125 if size > 0x3FE90000 else _js_mt_from(size - 0x200000)
        r = (1.0 - q) - (f(0.5, z, -q) - r) if q else 1.0 - f(0.5, z, -r)
    else:
        v = z * x
        r = _js_mt_poly(z, 1.58969099521155e-10, -2.5050760253406863e-08, 2.7557313707070068e-06, -0.0001984126982985795, 0.00833333333332249)
        sixth = 0.16666666666666632
        r = x - f(v, sixth, f(z, f(0.5, y, -(v * r)), -y)) if far else f(v, f(z, r, -sixth), x)
    return -r if n & 2 else r


@_js_mt_of
def _js_mt_sin(x):
    return _js_mt_wave(x, 0)


@_js_mt_of
def _js_mt_cos(x):
    return _js_mt_wave(x, 1)


@_js_mt_of
def _js_mt_sqrt(x):
    return _js_math.sqrt(x) if x >= 0 else _js_math.nan


@_js_mt_of
def _js_mt_log1p(x):
    if not x or x == _js_math.inf or not x > -1:
        return _js_mt_log_edge(x + 1) if x <= -1 else x
    f = _js_mt_fuse()
    a = abs(x)
    k, c, d, word = 0, 0.0, x, 1
    if not -0.292893648147583 < x < 0.4142136573791504:
        u = 1.0 + x if x < 2**53 else x
        k = _js_math.frexp(u)[1] - 1
        c = (1.0 - (u - x) if k > 0 else x - (u - 1.0)) / u * (x < 2**53)
        m = _js_math.ldexp(u, -k)
        word = _js_mt_word(m) & 0xFFFFF
        if word >= 0x6A09E:
            m /= 2
            k += 1
            word = (0x100000 - word) >> 2
        d = m - 1.0
    elif a < 2**-29:
        return f(-(x * x), 0.5, x)
    hi, lo = 0.6931471803691238, 1.9082149292705877e-10
    q = 0.5 * d * d
    if not word:
        if d == 0:
            return f(k, hi, f(k, lo, c)) if k else 0.0
        r = q * f(-0.6666666666666666, d, 1.0)
        return f(k, hi, -((r - f(k, lo, c)) - d)) if k else d - r
    s = d / (2.0 + d)
    z = s * s
    r = z * _js_mt_poly(z, 0.14798198605116586, 0.15313837699209373, 0.1818357216161805, 0.22222198432149784, 0.2857142874366239, 0.3999999999940942, 0.6666666666666735)
    return f(k, hi, -((q - f(s, q + r, f(k, lo, c))) - d)) if k else d - f(-s, q + r, q)


@_js_mt_of
def _js_mt_expm1(x):
    if not x <= 709.782712893384:
        return x * _js_math.inf
    if x <= -38.81622314453125:
        return -1.0
    f = _js_mt_fuse()
    k = 0
    if _js_mt_word(x) > 0x3FD62E42:
        k, hi, lo = _js_mt_split(x)
        x = hi - lo
        c = (hi - x) - lo
    g = 0.5 * x
    q = x * g
    r = _js_mt_poly(q, -2.0109921818362437e-07, 4.008217827329362e-06, -7.93650757867488e-05, 0.0015873015872548146, -0.03333333333333313, 1.0)
    t = f(-r, g, 3.0)
    e = q * ((r - t) / f(-x, t, 6.0))
    if not k:
        return x - f(x, e, -q)
    e = f(x, e - c, -c) - q
    if k == -1:
        return f(0.5, x - e, -0.5)
    if k == 1:
        return -2.0 * (e - (x + 0.5)) if x < -0.25 else f(2.0, x - e, 1.0)
    if not -2 < k < 57:
        return _js_math.ldexp(1.0 - (e - x), k) - 1.0
    t = _js_math.ldexp(1.0, -k)
    return _js_math.ldexp((1.0 - t) - (e - x) if k < 20 else x - (e + t) + 1.0, k)


def _js_mt_grow(a, h):
    if a < 709.7822265625:
        return h * _js_mt_exp(a)
    w = _js_mt_exp(0.5 * a) if a <= 710.4758600739439 else a * 1e307
    return h * w * w


@_js_mt_of
def _js_mt_sinh(x):
    a = abs(x)
    h = -0.5 if x < 0 else 0.5
    if a < 22:
        if a < 2**-28:
            return x
        t = _js_mt_expm1(a)
        return h * (_js_mt_fuse()(2.0, t, -(t * t / (t + 1.0))) if a < 1 else t + t / (t + 1.0))
    return _js_mt_grow(a, h)


@_js_mt_of
def _js_mt_cosh(x):
    a = abs(x)
    if a < 0.3465735912322998:
        t = _js_mt_expm1(a)
        w = 1.0 + t
        return 1.0 + t * t / (w + w)
    if a < 22:
        t = _js_mt_exp(a)
        return _js_mt_fuse()(0.5, t, 0.5 / t)
    return _js_mt_grow(a, 0.5)


@_js_mt_of
def _js_mt_tanh(x):
    a = abs(x)
    if a < 2**-28:
        return x
    if a >= 1:
        z = 1.0 - 2.0 / (_js_mt_expm1(2.0 * a) + 2.0)
    else:
        t = _js_mt_expm1(-2.0 * a)
        z = -t / (t + 2.0)
    return z if x > 0 else -z


@_js_mt_of
def _js_mt_asinh(x):
    a = abs(x)
    if not 2**-28 <= a < _js_math.inf:
        return x
    f = _js_mt_fuse()
    if a >= 268435712.0:
        w = _js_mt_log(a) + 0.6931471805599453
    elif a >= 2.000001907348633:
        w = _js_mt_log(f(2.0, a, 1.0 / (_js_math.sqrt(f(x, x, 1.0)) + a)))
    else:
        t = x * x
        w = _js_mt_log1p(a + t / (1.0 + _js_math.sqrt(1.0 + t)))
    return w if x > 0 else -w


@_js_mt_of
def _js_mt_acosh(x):
    if not x >= 1:
        return _js_math.nan
    f = _js_mt_fuse()
    if x >= 2.0**28:
        return _js_mt_log(x) + 0.6931471805599453
    if x >= 2.000001907348633:
        return _js_mt_log(f(2.0, x, -(1.0 / (x + _js_math.sqrt(x * x - 1.0)))))
    t = x - 1.0
    return _js_mt_log1p(t + _js_math.sqrt(f(2.0, t, t * t)))


@_js_mt_of
def _js_mt_atanh(x):
    a = abs(x)
    if not a < 1:
        return x * _js_math.inf if a == 1 else _js_math.nan
    if a < 2**-28:
        return x
    t = a + a
    t = 0.5 * _js_mt_log1p(t + t * a / (1.0 - a) if a < 0.5 else t / (1.0 - a))
    return t if x > 0 else -t


def _js_mt_atan2(y, x):
    y, x = float(_js_math_arg(y)), float(_js_math_arg(x))
    if not (y and x and y - y == 0 == x - x):
        return _js_double_out(_js_math.atan2(y, x))
    gap = (_js_mt_word(y) - _js_mt_word(x)) >> 20
    if x == 1:
        return _js_double_out(_js_mt_atan(y))
    if gap > 60:
        z = _JS_MT_HALF_PI
    else:
        z = 0.0 if x < 0 and gap < -60 else float(_js_mt_atan(abs(y / x)))
        if x < 0:
            z = _js_math.pi - (z - 2 * _JS_MT_HALF_PI_LOW)
    return _js_double_out(-z if y < 0 else z)


def _js_mt_hypot(*values):
    """V8's sum: each over the largest, squared; two at once, more with a compensation."""
    sizes = [abs(float(_js_math_arg(value))) for value in values]
    top = max(sizes, default=0)
    if _js_math.inf in sizes:
        return _js_math.inf
    if any(size != size for size in sizes):
        return _js_math.nan
    if not top or len(sizes) == 1:
        return _js_double_out(top)
    total = lost = 0.0
    for size in sizes:
        part = (size / top) * (size / top) - lost
        whole = total + part
        lost = (whole - total) - part if len(sizes) > 2 else 0.0
        total = whole
    return _js_double_out(_js_math.sqrt(total) * top)


def _js_mt_imul(left, right):
    low = _js_to_int32(left) * _js_to_int32(right) & 0xFFFFFFFF
    return low - 0x100000000 if low >> 31 else low


def _js_mt_value(name, size=1, call="", most=0):
    """J105-OC4: the function `Math.<name>` read as a value: one object per function, as `_JS_V_MATH_MAX` is. Its
    row binds the `length`, the call row's helper and the most arguments it takes, where they are not the usual."""
    key = "Math." + name
    if key not in _JS_BUILTIN_VALUES:
        _JS_BUILTIN_VALUES[key] = _JsBuiltin(name, size, call or "_js_mt_" + name, 0 if most else size, most or size)
    return _JS_BUILTIN_VALUES[key]

# crabpot runtime submodule `_url`: its domain-to-ASCII, normalization and label checks are ported from Ada, MIT:
# Copyright 2023 Yagiz Nizipli and Daniel Lemire
# Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated
# documentation files (the "Software"), to deal in the Software without restriction, including without limitation the
# rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to
# permit persons to whom the Software is furnished to do so, subject to the following conditions: The above copyright
# notice and this permission notice shall be included in all copies or substantial portions of the Software. THE
# SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE
# WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR
# COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR
# OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.

# crabpot runtime submodule `_url` (J105-NG2, C12c `URL`): the WHATWG URL Standard as Node 26.13 implements it (Ada):

# `new URL(input, base)`, `URL.canParse`, `URL.parse`, the getters and setters, `searchParams` and `URLSearchParams`.
# Pure Python, NOT `urllib.parse` (its rules differ). A host is lowercased when it is ASCII (Ada validates no `xn--`
# label then); a non-ASCII host is Ada's `to_ascii` ported (`_js_url_idna`): each code point mapped by `_JS_URL_IDNA`,
# Node 26.13.0's answer for every code point, Ada's normalization, its bidi and joiner rules (`_JS_URL_BIDI`,
# `_JS_URL_VIRAMA`, ...), all recorded from Node by `scripts/gen-url-idna.py`; no host code point is refused (J105-NG2X).
# The core reaches these values only through `_JsViewBase`'s methods (docs/compiler/architecture.md, "`_url`").
# Every name here is also a name of the core.
from .runtime import (  # noqa: F401
    _JS_OBJECT_PROTO_NAMES,
    _JS_UNDEFINED,
    _Final,
    _js_get,
    _js_json_quote,
    _js_loosen,
    _js_method_value,
    _js_str,
    _js_b_bytearray,
    _js_b_bytes,
    _js_b_hasattr,
    _js_b_map,
    _js_b_next,
    _js_b_tuple,
    _js_b_zip,
    _js_bisect,
    _js_nfc_class,
    _js_nfc_tables,
    _js_unicodedata,
    _JsBigInt,
    _JsLiveIter,
    _JsMap,
    _JsSet,
    _JS_ITER_TYPES,
    _JS_OBJECT_CLASS,
    _js_object_keys,
    _js_spread_list,
    _JsTypedBase,
    _JsTypeError,
    _JsViewBase,
    _mypyc_attr,
)

__all__ = [
    "_JS_URL_SPECIAL",
    "_JS_URL_C0",
    "_JS_URL_FRAGMENT",
    "_JS_URL_QUERY",
    "_JS_URL_SPECIAL_QUERY",
    "_JS_URL_PATH",
    "_JS_URL_USERINFO",
    "_JS_URL_FORM",
    "_JS_URL_FORBIDDEN_HOST",
    "_JS_URL_FORBIDDEN_DOMAIN",
    "_JS_URL_TABLES",
    "_js_url_usv",
    "_js_url_text",
    "_js_url_pe",
    "_js_url_pct_decode",
    "_JS_URL_IDNA",
    "_JS_URL_BIDI",
    "_JS_URL_VIRAMA",
    "_JS_URL_JOIN_LD",
    "_JS_URL_JOIN_RD",
    "_JS_URL_ADA_CLASS0",
    "_JS_URL_ADA_UNPAIRED",
    "_JS_URL_HOST",
    "_JS_URL_LIMIT",
    "_js_url_host_tables",
    "_js_url_kind",
    "_js_url_group",
    "_js_url_class",
    "_js_url_decomposed",
    "_JS_URL_PAIR_SEEN",
    "_js_url_pair",
    "_js_url_is_nfc",
    "_js_url_nfc",
    "_JS_URL_PUNY",
    "_js_url_adapt",
    "_js_url_punycode",
    "_js_url_unpunycode",
    "_js_url_label_ok",
    "_js_url_idna",
    "_js_url_ipv4_number",
    "_js_url_ends_in_number",
    "_js_url_ipv4",
    "_js_url_ipv6",
    "_js_url_ipv6_text",
    "_js_url_host",
    "_js_url_drive",
    "_js_url_starts_drive",
    "_js_url_shorten",
    "_JsURLRecord",
    "_JS_URL_ALPHA",
    "_JS_URL_SCHEME_CHARS",
    "_JS_URL_DIGITS",
    "_JS_URL_SLASHES",
    "_JS_URL_DOTS",
    "_JS_URL_DOUBLE_DOTS",
    "_JS_URL_STRIP",
    "_JS_URL_TAB_NL",
    "_js_url_basic",
    "_js_url_form_parse",
    "_JS_URL_HEX",
    "_js_url_node_unescape",
    "_js_url_node_params",
    "_js_url_form_text",
    "_JsURLError",
    "_js_url_missing",
    "_js_url_record",
    "_JS_URL_GETTERS",
    "_JsURL",
    "_JsURLSearchParams",
    "_JS_URL_PARAM_METHODS",
    "_JsURLClass",
    "_JS_URL",
    "_JS_URL_SEARCH_PARAMS",
    "_js_url_new",
    "_js_url_call",
    "_js_url_can_parse",
    "_js_url_parse",
    "_JS_URL_TUPLE",
    "_js_url_iterates",
    "_js_url_params_new",
    "_js_url_params_call",
]

# The special schemes and their default ports (`file` has none).
_JS_URL_SPECIAL: _Final = {"ftp": 21, "file": None, "http": 80, "https": 443, "ws": 80, "wss": 443}
# The percent-encode sets, as the ASCII printable characters each adds to the C0 control set (every set encodes
# U+0000..U+001F and everything past U+007E, `_js_url_pe`).
_JS_URL_C0: _Final = frozenset()
_JS_URL_FRAGMENT: _Final = frozenset(' "<>`')
_JS_URL_QUERY: _Final = frozenset(' "#<>')
_JS_URL_SPECIAL_QUERY: _Final = _JS_URL_QUERY | {"'"}
_JS_URL_PATH: _Final = _JS_URL_QUERY | frozenset("?^`{}")
_JS_URL_USERINFO: _Final = _JS_URL_PATH | frozenset("/:;=@[\\]|")
_JS_URL_FORM: _Final = _JS_URL_USERINFO | frozenset("$%&+,!'()~")
_JS_URL_FORBIDDEN_HOST: _Final = frozenset("\x00\t\n\r #/:<>?@[\\]^|")
_JS_URL_FORBIDDEN_DOMAIN: _Final = _JS_URL_FORBIDDEN_HOST | frozenset(
    "".join(_js_b_map(chr, range(0x20))) + "%\x7f"
)
_JS_URL_TABLES: dict = {}


def _js_url_usv(text):
    """WebIDL's USVString: a lone surrogate is U+FFFD (a pair split over two code points is joined)."""
    if text.isascii() or not any("\ud800" <= c <= "\udfff" for c in text):
        return text
    return text.encode("utf-16-le", "surrogatepass").decode("utf-16-le", "replace")


def _js_url_text(value):
    """ToString then USVString, as Node converts every URL argument."""
    return _js_url_usv(value if type(value) is str else _js_str(value))


def _js_url_pe(text, keep):
    """UTF-8 percent-encode `text` with the percent-encode set that adds `keep`'s characters to the C0 controls."""
    table = _JS_URL_TABLES.get(keep)
    if table is None:
        table = {c: f"%{c:02X}" for c in range(0x20)}
        table.update({ord(c): f"%{ord(c):02X}" for c in keep})
        table[0x7F] = "%7F"
        if keep is _JS_URL_FORM:
            # application/x-www-form-urlencoded: a space is `+`
            table[0x20] = "+"
        _JS_URL_TABLES[keep] = table
    if text.isascii():
        return text.translate(table)
    return "".join(
        c.translate(table) if c < "\x80" else "".join(f"%{b:02X}" for b in c.encode("utf-8")) for c in text
    )


def _js_url_pct_decode(text):
    """Percent-decode: the bytes of `text`'s UTF-8 with each `%XX` (two hex digits) made its byte."""
    data = text.encode("utf-8")
    if b"%" not in data:
        return data
    out = _js_b_bytearray()
    i, n = 0, len(data)
    hexd = b"0123456789abcdefABCDEF"
    while i < n:
        b = data[i]
        if b == 0x25 and i + 2 < n and data[i + 1] in hexd and data[i + 2] in hexd:
            out.append(int(data[i + 1 : i + 3], 16))
            i += 3
        else:
            out.append(b)
            i += 1
    return _js_b_bytes(out)


# BEGIN generated by scripts/gen-url-idna.py (Node v26.13.0): do not edit
# 1223 entries, 441 bidi runs
_JS_URL_IDNA: _Final = (
    "4h,7,f 1,4,f 0,i 0,f 1,4,f 1,3,f 1,12,f 0,d0 0,e0,f 6,y,f 0,1s,k 0,2,f 0,k 0,3,f 0,9,k 0,i 0,w,k "
    "0,8,f 3,5,f 6,5,f 1,f 1,k,f 1,v,f 0,d0 0,5c,f 0,7,k 0,4m,f 1,12,f 2,1e,f 2,3,f 1,19,k 0,f 0,k 0,f "
    "0,2,k 0,f 0,2,k 0,f 0,k 8,r,f 4,6,f h,a,f 0,b,k 0,f 1,1a,f 0,l,k 0,g,f 0,k 0,2t,f 0,7,k 1,f 0,6,k "
    "0,2,f 0,2,k 0,f 0,4,k 0,w,f 2,f 0,k 0,u,f 0,r,k 2,2h,f 0,b,k 0,f e,17,f 0,9,k 0,7,f 2,k 0,o,f 0,4,k "
    "0,f 0,9,k 0,f 0,3,k 0,f 0,5,k 2,f,f 1,p,f 0,3,k 2,f 1,b,f 5,w,f 7,1o,f 0,f,k 1,x,k 0,1i,f 0,3,k 0,f "
    "0,i,k 0,f 0,7,k 0,a,f 0,2,k 0,t,f 0,3,k 1,8,f 2,2,f 2,m,f 1,7,f 1,f 3,4,f 2,k 0,f 0,7,k 2,2,k 2,3,k "
    "0,f 8,k 4,2,f 1,3,f 0,2,k 2,o,f 0,k 2,3,k 1,6,f 4,2,f 2,m,f 1,7,f 1,2,f 1,2,f 1,2,f 2,k 1,5,k 4,2,k "
    "2,3,k 3,k 7,4,f 1,f 7,a,f 0,2,k 0,3,f 0,k 0,f a,3,k 1,9,f 1,3,f 1,m,f 1,7,f 1,2,f 1,5,f 2,k 0,f "
    "0,8,k 1,3,k 1,3,k 2,f f,2,f 0,2,k 2,c,f 7,f 0,6,k 1,3,k 1,8,f 2,2,f 2,m,f 1,7,f 1,2,f 1,5,f 2,k 0,f "
    "0,7,k 2,2,k 2,3,k 7,3,k 4,2,f 1,3,f 0,2,k 2,i,f a,k 0,f 1,6,f 3,3,f 1,4,f 3,2,f 1,f 1,2,f 3,2,f "
    "3,3,f 3,c,f 4,5,k 3,3,k 1,4,k 2,f 6,k e,l,f 5,5,k 0,8,f 1,3,f 1,n,f 1,g,f 2,2,f 0,7,k 1,3,k 1,4,k "
    "7,2,k 1,3,f 1,2,f 2,2,f 0,2,k 2,a,f 7,a,f 0,3,k 0,9,f 1,3,f 1,n,f 1,a,f 1,5,f 2,k 0,f 0,7,k 1,3,k "
    "1,4,k 7,2,k 5,3,f 1,2,f 0,2,k 2,a,f 1,3,f c,4,k 0,9,f 1,3,f 1,15,f 0,2,k 0,f 0,7,k 1,3,k 1,4,k "
    "0,2,f 4,3,f 0,k 0,a,f 0,2,k 2,q,f 1,3,k 1,i,f 3,o,f 1,9,f 1,f 2,7,f 3,k 4,6,k 1,k 1,8,k 6,a,f 2,2,k "
    "0,f c,1c,f 0,k 0,2,f 0,7,k 4,8,f 0,8,k 0,d,f 11,2,f 1,f 1,5,f 1,o,f 1,f 1,a,f 0,k 0,2,f 0,9,k 0,f "
    "2,5,f 1,f 1,6,k 0,f 1,a,f 2,4,f w,o,f 0,2,k 0,r,f 0,k 0,f 0,k 0,f 0,k 0,4,f 0,2,k 0,8,f 1,10,f "
    "4,2,k 0,f 0,k 0,5,f 0,7,k 0,f 0,3,k 0,f 0,2,k 0,5,f 0,6,k 0,f 0,4,k 1,4,k 0,f 0,4,k 0,f 0,4,k 0,f "
    "0,4,k 0,f 0,c,k 0,f 0,3,k 1,8,f 0,k 0,6,f 1,d,f 11,17,f 0,k,k 0,n,f 0,4,k 0,4,f 0,3,k 0,f 0,3,k "
    "0,2,f 0,7,k 0,3,f 0,4,k 0,d,f 0,c,k 0,f 0,k 0,a,f 0,4,k 0,14,f 1,f 5,f 2,3z,f 0,2,i 0,6g,f 1,4,f "
    "2,7,f 1,f 1,4,f 2,15,f 1,4,f 2,x,f 1,4,f 2,7,f 1,f 1,4,f 2,f,f 1,1l,f 1,4,f 2,1v,f 2,3,k 0,t,f "
    "3,q,f 6,2e,f 2,6,f 2,hs,f 1,s,f 3,2h,f 7,i,f 0,3,k 0,f 9,j,f 0,3,k 0,2,f 9,i,f 0,2,k c,d,f 1,3,f "
    "1,2,k c,1g,f 0,2,i 0,u,k 0,9,f 0,k 2,a,f 6,a,f 6,b,f 0,5,i 0,a,f 6,2h,f 7,5,f 0,2,k 0,y,f 0,k 0,f "
    "5,1y,f a,v,f 1,c,k 4,c,k 4,f 3,16,f 2,5,f b,18,f 4,q,f 6,b,f 3,1l,f 0,5,k 2,1j,f 0,a,k 1,t,k 2,k "
    "0,a,f 6,a,f 6,e,f 2,h,k 0,t,f 2,c,f k,5,k 0,1b,f 0,h,k 0,8,f 1,t,f 0,9,k 0,c,f 0,3,k 0,u,f 0,d,k "
    "0,1k,f 0,e,k 8,14,f 0,k,k 3,f,f 3,1o,f 0,d1 0,f 5,17,f 2,b,f 8,3,k 0,f 0,l,k 0,4,f 0,k 0,6,f 0,k "
    "0,2,f 0,3,k 0,f 5,5c,f 0,1m,k 0,f 0,5,k 0,4e,f 0,d-5vj 0,3b,f 2,6,f 2,12,f 2,6,f 2,8,f 1,f 1,f 1,f "
    "1,v,f 2,1h,f 1,7,f 1,f 3,3,f 1,7,f 3,4,f 2,6,f 4,d,f 2,f 2,3,f 1,7,f e,i 0,2,f 2,7,f 1,c,f 3,f "
    "8,e,f 1,8,f 3,l,f 1,5,i 5,6,i 0,2,f 2,r,f 1,d,f 3,y,f e,x,k h,3,f 2,3p,f 4,ii,f m,b,f l,14,f "
    "k,15k,f 1,73,f 2,ah,f 0,3,k 0,2,f 5,19,f 1,f 5,f 2,1k,f 7,2,f e,k 0,n,f 9,7,f 1,7,f 1,7,f 1,7,f "
    "1,7,f 1,7,f 1,7,f 1,7,f 1,w,k 0,2m,f y,q,f 1,2h,f c,5y,f 17,f 0,d-9g4 0,13,f 0,6,k 0,g,f 1,2e,f "
    "2,2,k 2,2r,f 5,17,f 1,1f,f 0,i 0,16,f 1,2e,f a,1b,f 1,bm,f 1,4,f 1,g,f 1,m9g,f 3,1j,f 9,9o,f k,1b,f "
    "0,4,k 0,f 0,a,k 0,w,f 0,2,k 0,28,f 0,2,k 0,6,f 8,5n,f 0,d-wo7 0,d1 0,f 0,d1 0,3,f 0,d1 0,f 0,d1 "
    "0,5,f 0,d1 0,f 0,d-wu9 k,d-x32 0,g,f 0,k 0,3,f 0,k 0,4,f 0,k 0,n,f 0,5,k 0,4,f 0,k 3,a,f 6,1k,f "
    "8,2,k 0,1e,f 0,i,k 8,c,f 6,i,k 0,d,f 0,k 0,12,f 0,8,k 0,p,f 0,d,k b,u,f 3,4,k 0,1b,f 0,e,k 0,d,f "
    "1,b,f 4,7,f 0,k 0,p,f 1,15,f 0,e,k 9,3,f 0,k 0,8,f 0,2,k 2,a,f 2,v,f 0,3,k 0,1e,f 0,k 0,f 0,3,k "
    "0,2,f 0,2,k 0,5,f 0,2,k 0,f 0,k 0,f o,g,f 0,5,k 0,5,f 0,2,k a,6,f 2,6,f 2,6,f 9,7,f 1,7,f 1,1o,f "
    "4,37,f 0,8,k 0,f 0,2,k 2,a,f 6,8mc,f c,n,f 4,1d,f 6is,a6,f 2,2y,f 12,7,f c,5,f 5,f 0,k 0,o,f 1,5,f "
    "1,f 1,2,f 1,2,f 1,7s,f 6,a4,f w,a,f 2,4,f 0,g,i 0,2,f 2,2,f 1,2,f 7,g,k 1,m,f 6,5,f 2,f 2,8,f 1,4,f "
    "2,f 2,f 7,f 1,f 3,f 1,f 1,f 1,f 1,3i,f 2,i 1,2,f 1,f 1,9,f 1,a,f 1,f 1,f 3,q,f 4,t,f 1,4,f 0,d-1eer "
    "0,1q,f 0,i 0,u,f 3,6,f 2,6,f 2,6,f 2,3,f 3,3,f 1,3,f 1,7,f h,c,f 1,q,f 1,j,f 1,2,f 1,f,f 2,e,f "
    "y,3f,f 5,3,f 4,19,f 3,2g,f 1,d,f 3,f 1b,19,f 0,k 3m,t,f 3,1d,f f,k 0,r,f 4,10,f 9,u,f 5,12,f 0,5,k "
    "5,u,f 1,11,f 4,e,f 16,4e,f 2,a,f 6,10,f 4,10,f 4,14,f 8,1g,f b,c,f 1,f,f 1,7,f 1,2,f 1,b,f 1,f,f "
    "1,7,f 1,2,f 3,1g,f c,8n,f 9,m,f a,8,f o,6,f 1,16,f 1,9,f 1x,6,f 2,f 1,18,f 1,2,f 3,f 2,n,f 1,20,f "
    "8,9,f 1c,j,f 1,2,f 5,x,f 3,r,f 5,r,f 12,1k,f 4,k,f 2,1b,f 0,3,k 1,2,k 5,4,k 0,4,f 1,3,f 1,t,f 2,3,k "
    "4,k 0,9,f 7,9,f 7,1s,f w,11,f 0,2,k 4,c,f 9,1i,f 3,t,f 2,r,f 5,q,f 7,4,f c,7,f 28,21,f 1j,1f,f "
    "d,1f,f 7,16,f 0,4,k 8,a,f 6,g,f 0,m,dw 3,t,f 8,2,f 5s,v,f 1,16,f 1,2,k 0,f 2,2,f g,6,f 8,9,f x,1a,f "
    "8,m,f 0,b,k 0,9,f m,q,f 12,s,f k,n,f 9,3,k 0,1h,f 0,f,k 0,7,f 4,10,f 9,4,k 0,19,f 0,b,k 0,2,f 1,5,f "
    "d,p,f 7,a,f 6,3,k 0,10,f 0,e,k 1,f,f 0,2,k 0,f 8,z,f 0,k 0,3,f 9,3,k 0,1c,f 0,e,k 0,8,f 0,4,k 0,f "
    "0,2,k 0,g,f 1,k,f b,i,f 1,p,f 0,c,k 0,6,f 0,k 0,3,f 1q,7,f 1,f 1,4,f 1,f,f 1,b,f 6,1b,f 0,c,k 5,a,f "
    "6,4,k 1,8,f 2,2,f 2,m,f 1,7,f 1,2,f 1,5,f 1,2,k 0,f 0,7,k 2,2,k 2,3,k 2,f 6,k 5,5,f 0,2,k 2,7,k "
    "3,5,k b,a,f 1,f 2,f 1,12,f 1,a,f 1,f 2,f 1,4,f 1,a,f 1,2,f 8,2,f t,1h,f 0,i,k 0,l,f 1,f 0,k 0,3,f "
    "u,1c,f 0,k,k 0,4,f 8,a,f 4m,1b,f 0,7,k 2,9,k 0,r,f 0,2,k y,1c,f 0,h,k 0,4,f b,a,f 6,d,f j,17,f "
    "0,d,k 0,2,f 6,a,f 6,k,f s,r,f 2,f,k 4,n,f 55,18,f 0,f,k 0,f 2s,2b,f c,8,f 2,f 2,8,f 1,2,f 1,o,f "
    "0,6,k 1,2,k 2,4,k 0,f 0,k 0,f 0,2,k 0,3,f 9,a,f 1y,8,f 2,13,f 0,7,k 2,7,k 0,3,f 0,k r,f 0,a,k "
    "0,14,f 0,7,k 0,f 0,4,k 0,8,f 0,k 8,f 0,b,k 0,1a,f 0,g,k 0,9,f d,21,f 7,a,f 2e,8,f 2g,y,f e,a,f "
    "6,9,f 1,11,f 0,8,k 1,8,k 0,6,f a,t,f 3,w,f 2,m,k 1,e,k 21,7,f 1,2,f 1,12,f 0,6,k 3,k 1,2,k 1,7,k "
    "0,f 0,k 8,a,f 6,6,f 1,2,f 1,w,f 0,5,k 1,2,k 1,5,k 0,f 7,a,f 6,18,f 4,a,f 6u,j,f 0,4,k 0,2,f 7,h,f "
    "1,15,f 3,t,f 2d,f f,1e,f d,pn,f 2u,33,f 1,5,f b,5g,f 218,2r,f d,ts,f g,m,f a,32z,f 5,g7,f 5a1,1m,f "
    "1c6,ft,f 7,v,f 1,a,f 4,29,f 1,a,f 6,u,f 2,5,k 0,f a,1c,f 0,7,k 0,f,f a,a,f 1,7,f 1,l,f 5,j,f "
    "c0,1m,f 5i,2j,f 5,p,dr 2,p,f 18,23,f 4,k 0,f 0,1j,k 7,4,k 0,d,f 1s,4,f 0,k b,2,k 0,5,f 9,5p2,f "
    "15,w,f 2p,37,f 6pp,4,f 1,7,f 1,2,f 1,83,f f,f t,3,f 2,f e,4,f 8,b0,f 1s4,2z,f 5,d,f 3,9,f 7,a,f 2,f "
    "0,2,k 0,f 0,4,i 318,5y,f 0,q,d-2iyd 0,a,d-2j0g 0,3,f 3,c4,f 6,n,f f,h,f f,1a,f 2,n,f 9,38,f 1o,6u,f "
    "a,13,f 2,1o,f 0,5,k 0,3,f 0,6,k 0,8,i 0,8,k 0,2,f 0,7,k 0,u,f 0,4,k 0,1p,f l,1u,f 0,3,k 0,f 3e,k,f "
    "c,k,f c,2f,f 9,p,f 3r,2d,f 1,1z,f 1,2,f 2,f 2,2,f 2,4,f 1,c,f 1,f 1,7,f 1,1t,f 1,4,f 2,8,f 1,7,f "
    "1,s,f 1,4,f 1,5,f 1,f 3,7,f 1,9g,f 2,84,f 2,fm,f 0,1j,k 0,4,f 0,1e,k 0,8,f 0,k 0,e,f 0,k 0,7,f "
    "f,5,k 1,f,k uo,v,f 6,6,f 5x,7,k 1,h,k 2,7,k 1,2,k 1,5,k 5,9,d-2m0w 0,3,d-2m0v 0,b,d-2m0u 0,d-2m0s "
    "0,2,d-2m0r 0,d-1pz5 0,d-2lwy 0,d-2m0m 0,d-2m0l 0,d-2lwl 0,d-2ly8 0,d-2lxd 0,9,d-2m1t 0,2,d-2m1s "
    "0,2,d-2m1q 0,d-2m1p 0,6,d-2m1o 0,2,d-2m1n 0,d-2lzq 0,d-2m1e 0,d-2m1g 0,d-2m17 0,d-2lz4 0,d-1q1n "
    "0,d-2lz0 x,f 34,19,f 3,7,k 0,7,f 2,a,f 4,2,f 8w,v,f h,18,f 0,4,k 0,a,f 5,f cw,16,f 5y,17,f 4,f "
    "5c,v,f 1,m,f 8,2,f 68,7,f 1,4,f 1,2,f 1,f,f 1,5h,f 2,9,f 0,7,k 15,1w,f 0,7,k 0,f 4,a,f 4,2,f "
    "lt,1w,f 24,1p,f 5e,4,f 1,r,f 1,2,f 1,f 2,f 1,a,f 1,4,f 1,f 1,f 6,f 4,f 1,f 1,f 1,3,f 1,2,f 1,f 2,f "
    "1,f 1,f 1,f 1,f 1,2,f 1,f 2,4,f 1,7,f 1,4,f 1,4,f 1,f 1,a,f 1,h,f 5,3,f 1,5,f 1,h,f 1g,2,f 7i,18,f "
    "4,2s,f c,f,f 2,f,f 1,f,f 1,11,f b,4t,f 1k,t,f d,18,f 4,9,f 7,2,f e,6,f 4a,rd,f 3,h,f 3,d,f 3,62,f "
    "6,c,f 4,f f,c,f 4,1k,f 8,a,f 6,14,f 8,u,f 2,c,f 4,2,f e,9,f 13,9k,f 8,e,f 2,d,f 3,b,f 3,1l,f 1,f "
    "4,g,f 2,c,f 4,a,f 7,43,f 1,2v,f sl,wyo,f w,3dq,f 2,4ge,f 2,5rl,f f,ha,f 1wi,f2,f 15u,3t7,f 5,6ju,f "
    "f62u,6o,i "
)
_JS_URL_BIDI: _Final = (
    "x,d,4 2,a,3 1,12,4 q,2l,4 v,1,4 ch,2,4 7,e,4 2,s,4 1,h,4 0,34,5 5,1,4 3k,1,4 3w,7,5 74,6,4 1,19,5 "
    "0,1,1 0,1,5 0,1,1 0,2,5 0,1,1 0,2,5 0,1,1 0,1,5 8,11,1 h,2,4 0,1,1 0,2,4 0,1,1 0,1,4 0,1,1 0,2,4 "
    "0,b,5 0,1,1 2,19,1 0,l,5 0,a,2 0,1,4 0,2,2 0,3,1 0,1,5 0,2t,1 0,7,5 1,1,4 0,6,5 0,2,1 0,2,5 0,1,4 "
    "0,4,5 0,2,1 0,a,3 0,n,1 0,1,5 0,u,1 0,r,5 2,2h,1 0,b,5 0,1m,1 0,9,5 0,2,1 0,4,4 0,1,1 2,1,5 0,o,1 "
    "0,4,5 0,1,1 0,9,5 0,1,1 0,3,5 0,1,1 0,5,5 2,15,1 0,3,5 2,d,1 1h,l,1 1,i,1 b,1c,5 1j,1,5 1,1,5 4,8,5 "
    "4,1,5 3,7,5 a,2,5 t,1,5 1m,1,5 4,4,5 8,1,5 k,2,5 e,2,4 7,1,4 2,5,5 1l,1,5 4,h,5 u,2,5 3,1,5 b,2,5 "
    "1l,1,5 4,8,5 4,1,5 k,2,5 d,1,4 8,8,5 1m,1,5 2,1,5 1,4,5 8,a,5 b,2,5 u,1,5 1p,1,5 c,1,5 11,8,4 5,1,5 "
    "3,1,5 1l,3,5 5,h,5 b,2,5 k,7,4 2,1,5 1m,1,5 f,2,5 k,2,5 s,2,5 1l,2,5 4,4,5 8,1,5 k,2,5 t,1,5 20,1,5 "
    "7,5,5 2i,1,5 2,7,5 4,1,4 7,8,5 2q,1,5 2,9,5 b,6,5 22,2,5 r,1,5 1,1,5 1,1,5 0,4,4 1f,e,5 1,5,5 1,2,5 "
    "5,1c,5 9,1,5 2u,4,5 1,6,5 1,2,5 2,2,5 p,2,5 4,3,5 g,4,5 d,1,5 2,2,5 6,1,5 f,1,5 jj,3,5 1c,a,4 "
    "2u,1,4 ii,2,4 39,3,5 t,3,5 t,2,5 u,2,5 1v,7,5 8,1,5 2,b,5 7,1,4 1,1,5 i,r,4 3e,2,5 y,1,5 3a,3,5 "
    "4,2,5 9,1,5 6,3,5 4,6,4 48,y,4 n,2,5 2,1,5 1m,1,5 1,9,5 1,1,5 2,8,5 6,d,5 1c,h,5 1r,4,5 1c,1,5 "
    "1,5,5 1,1,5 5,1,5 14,9,5 c,2,5 w,4,5 2,2,5 1,3,5 1k,1,5 1,2,5 3,1,5 1,3,5 1m,8,5 2,2,5 48,3,5 1,d,5 "
    "1,7,5 4,1,5 6,1,5 3,2,5 5i,1m,5 1,5,5 eo,4w,4 g,x,5 j,22,4 1o,bw,4 1x,q,4 1,41,4 p,h8,4 1,9f,4 "
    "74,ie,4 1,2x,4 6d,6,4 4,3,5 7,7,4 3j,1,5 2o,w,5 0,2b,4 19,at,4 3,p,4 9,4,5 2,1,4 6,1,4 5,3,4 2h,2,5 "
    "5,1,4 2i,1,4 5g,10,4 5i4,1s,4 h3k,1j,4 92,3,4 2n,4,5 0,1,4 0,a,5 0,2,4 u,2,5 28,2,5 e,y,4 2u,1,4 "
    "3d,1,5 3,1,5 4,1,5 p,2,5 1,4,4 0,1,5 b,2,4 1m,4,4 24,2,5 q,i,5 d,1,5 12,8,5 p,b,5 1a,3,5 1c,1,5 "
    "2,4,5 2,2,5 13,1,5 1v,6,5 2,2,5 2,2,5 c,1,5 8,1,5 1b,1,5 1f,1,5 1,3,5 2,2,5 5,2,5 1,1,5 16,2,5 "
    "8,1,5 37,2,4 3d,1,5 2,1,5 4,1,5 fn4,1,5 43,g,1 ak,2,4 59,1,4 y,g,5 l,2,4 18,1,1 i5,1,4 1q,25,4 "
    "3,h,4 2k,1,5 6a,1,5 0,r,3 3e,5,5 w5,7w,1 3,1,4 0,w,1 1s,3l,1 0,f,5 0,12,1 2,8,5 0,4l,1 0,2,5 4,23,1 "
    "3,7,4 0,dg,1 0,4,5 8,a,2 86,v,2 1,16,1 1,2,5 0,5,1 26,1y,1 0,b,5 0,9,1 2e,1z,1 a,1,5 1i,f,5 b,k,4 "
    "p,3,5 1d,4,5 2,2,5 1x,3,5 10,5,5 1,8,5 1q,1,5 c,2,5 1g,9,5 a,4,5 2,1,5 2n,3,5 2,1,5 1,2,5 6,1,5 "
    "4g,1,5 3,8,5 l,2,5 1l,2,5 3,1,5 11,f,5 5f,8,5 2,3,5 1,1,5 n,1,5 2c,6,5 1,1,5 4,2,5 1,2,5 6m,4,5 "
    "6,2,5 1,2,5 r,2,5 2d,8,5 2,1,5 1,2,5 v,d,4 1q,1,5 1,1,5 2,6,5 1,1,5 2t,3,5 2,4,5 1,5,5 77,9,5 1,2,5 "
    "74,2,5 1,1,5 4,1,5 40,8,5 4,1,5 w,6,5 2,2,5 14,6,5 2,4,5 8,1,5 9,6,5 2,3,5 1a,d,5 1,2,5 ba,e,5 "
    "2c,m,5 2,7,5 1,2,5 1,2,5 3e,l,5 1,1,5 20,2,5 3,1,5 1,1,5 9n,2,5 68,t,4 eta,5,5 1n,7,5 t4,1,5 1r,4,5 "
    "27,1,4 1,1,5 f5k,2,5 43s,3,5 h,8,5 2,7,5 u,4,5 2a,1u,4 0,3,5 0,1,4 56,2f,4 1bd,1j,5 4,1e,5 8,1,5 "
    "e,1,5 m,l,5 11s,17,5 79,7,5 c5,4,5 f,1,4 zk,5s,1 0,7,5 23,y,1 0,7,5 0,s3,1 c2,g0,4 1p,3,4 1p,1,4 "
    "4y,vs,4 8,44,4 c,2h,4 7,c,4 k,4y,4 26,3d,4 1,2a,4 1,3r,4 c,l,4 3,3,4 5,7,4 9,p,4 7,7,4 9,3,4 d,7,4 "
    "15,5n,4 "
)
_JS_URL_VIRAMA: _Final = (
    "1u5,1xp,219,24t,28d,2bx,2fh,2j1,2m3,2m4,2ml,2q2,2t6,2wq,32c,37d,37e,4k4,4l0,4pe,57k,5dw,5gq,5gr,5iq,"
    "5ir,8zj,x6u,x7w,xc4,xg3,xj4,xrq,xyl,1glb,1hs6,1htr,1hvd,1hyr,1hys,1i2o,1i5x,1iay,1idp,1iki,1io2,"
    "1iv3,1iyn,1j1y,1j57,1jcp,1jjx,1jjy,1jog,1jqs,1jrb,1jtl,1k5b,1kck,1kcl,1kev,"
)
_JS_URL_JOIN_LD: _Final = (
    "17k,17q,17s,17u,17v,17w,17x,17y,183,184,185,186,187,188,189,18a,18b,18c,18d,18e,18f,18h,18i,18j,18k,"
    "18l,18m,18n,18p,18q,19q,19r,1a1,1a2,1a3,1a4,1a5,1a6,1a7,1a8,1a9,1aa,1ab,1ac,1ad,1ae,1af,1ay,1az,1b0,"
    "1b1,1b2,1b3,1b4,1b5,1b6,1b7,1b8,1b9,1ba,1bb,1bc,1bd,1be,1bf,1bg,1bh,1bi,1bj,1bk,1bl,1bm,1bn,1bo,1bp,"
    "1bq,1br,1bs,1bt,1bu,1bv,1bw,1bx,1by,1bz,1c1,1c2,1cc,1ce,1cg,1ch,1dm,1dn,1do,1dr,1ea,1eb,1ec,1ei,1ej,"
    "1ek,1el,1en,1eo,1ep,1eq,1er,1es,1et,1eu,1ev,1ex,1ez,1f1,1f2,1fy,1fz,1g0,1g1,1g2,1g3,1g4,1g5,1g6,1g7,"
    "1g8,1gc,1gd,1ge,1gf,1gg,1gh,1gi,1gj,1gk,1gl,1gm,1n4,1n5,1n6,1n7,1n9,1pc,1pe,1pf,1pg,1ph,1pi,1pj,1pk,"
    "1pl,4qv,4rk,4rl,4rm,4rn,4ro,4rp,4rq,4rr,4rs,4rt,4ru,4rv,4rw,4rx,4ry,4rz,4s0,4s1,4s2,4s3,4s4,4s5,4s6,"
    "4s7,4s8,4s9,4sa,4sb,4sc,4sd,4se,4sf,4sg,4sh,4si,4sj,4sk,4sl,4sm,4sn,4so,4sp,4sq,4sr,4ss,4st,4su,4sv,"
    "4sw,4sx,4sy,4sz,4t0,4t1,4t2,4t3,4t4,4t5,4t6,4t7,4t8,4t9,4ta,4tb,4tc,4td,4te,4tf,4tg,4th,4ti,4tj,4tk,"
    "4tl,4tm,4tn,4to,4tp,4tq,4tr,4ts,4tt,4tu,4tv,4tw,4tx,4ty,4tz,4uf,4ug,4uh,4ui,4uj,4uk,4ul,4um,4un,4uo,"
    "4up,4uq,4ur,4us,4ut,4uu,4uv,4uw,4ux,4uy,4uz,4v0,4v1,4v2,4v3,4v4,4v5,4v6,4v7,4v8,4v9,4va,4vb,4vc,4ve,"
    "x8g,x8h,x8i,x8j,x8k,x8l,x8m,x8n,x8o,x8p,x8q,x8r,x8s,x8t,x8u,x8v,x8w,x8x,x8y,x8z,x90,x91,x92,x93,x94,"
    "x95,x96,x97,x98,x99,x9a,x9b,x9c,x9d,x9e,x9f,x9g,x9h,x9i,x9j,x9k,x9l,x9m,x9n,x9o,x9p,x9q,x9r,x9s,x9t,"
    "x9u,"
)
_JS_URL_JOIN_RD: _Final = (
    "17k,17m,17n,17o,17p,17q,17r,17s,17t,17u,17v,17w,17x,17y,17z,180,181,182,183,184,185,186,187,188,189,"
    "18a,18b,18c,18d,18e,18f,18h,18i,18j,18k,18l,18m,18n,18o,18p,18q,19q,19r,19t,19u,19v,1a1,1a2,1a3,1a4,"
    "1a5,1a6,1a7,1a8,1a9,1aa,1ab,1ac,1ad,1ae,1af,1ag,1ah,1ai,1aj,1ak,1al,1am,1an,1ao,1ap,1aq,1ar,1as,1at,"
    "1au,1av,1aw,1ax,1ay,1az,1b0,1b1,1b2,1b3,1b4,1b5,1b6,1b7,1b8,1b9,1ba,1bb,1bc,1bd,1be,1bf,1bg,1bh,1bi,"
    "1bj,1bk,1bl,1bm,1bn,1bo,1bp,1bq,1br,1bs,1bt,1bu,1bv,1bw,1bx,1by,1bz,1c0,1c1,1c2,1c3,1c4,1c5,1c6,1c7,"
    "1c8,1c9,1ca,1cb,1cc,1cd,1ce,1cf,1cg,1ch,1ci,1cj,1cl,1da,1db,1dm,1dn,1do,1dr,1e8,1ea,1eb,1ec,1ed,1ee,"
    "1ef,1eg,1eh,1ei,1ej,1ek,1el,1em,1en,1eo,1ep,1eq,1er,1es,1et,1eu,1ev,1ew,1ex,1ey,1ez,1f0,1f1,1f2,1f3,"
    "1fx,1fy,1fz,1g0,1g1,1g2,1g3,1g4,1g5,1g6,1g7,1g8,1g9,1ga,1gb,1gc,1gd,1ge,1gf,1gg,1gh,1gi,1gj,1gk,1gl,"
    "1gm,1n4,1n5,1n6,1n7,1n8,1n9,1pc,1pe,1pf,1pg,1ph,1pi,1pj,1pk,1pl,1pm,1pn,1po,4qv,4rk,4rl,4rm,4rn,4ro,"
    "4rp,4rq,4rr,4rs,4rt,4ru,4rv,4rw,4rx,4ry,4rz,4s0,4s1,4s2,4s3,4s4,4s5,4s6,4s7,4s8,4s9,4sa,4sb,4sc,4sd,"
    "4se,4sf,4sg,4sh,4si,4sj,4sk,4sl,4sm,4sn,4so,4sp,4sq,4sr,4ss,4st,4su,4sv,4sw,4sx,4sy,4sz,4t0,4t1,4t2,"
    "4t3,4t4,4t5,4t6,4t7,4t8,4t9,4ta,4tb,4tc,4td,4te,4tf,4tg,4th,4ti,4tj,4tk,4tl,4tm,4tn,4to,4tp,4tq,4tr,"
    "4ts,4tt,4tu,4tv,4tw,4tx,4ty,4tz,4uf,4ug,4uh,4ui,4uj,4uk,4ul,4um,4un,4uo,4up,4uq,4ur,4us,4ut,4uu,4uv,"
    "4uw,4ux,4uy,4uz,4v0,4v1,4v2,4v3,4v4,4v5,4v6,4v7,4v8,4v9,4va,4vb,4vc,4ve,x8g,x8h,x8i,x8j,x8k,x8l,x8m,"
    "x8n,x8o,x8p,x8q,x8r,x8s,x8t,x8u,x8v,x8w,x8x,x8y,x8z,x90,x91,x92,x93,x94,x95,x96,x97,x98,x99,x9a,x9b,"
    "x9c,x9d,x9e,x9f,x9g,x9h,x9i,x9j,x9k,x9l,x9m,x9n,x9o,x9p,x9q,x9r,x9s,x9t,"
)
_JS_URL_ADA_CLASS0: _Final = "1p3,5an,5ao,5ap,5aq,5ar,5as,5at,5au,5av,5aw,5ax,5ay,5az,5b0,5b1,5b4,5b5,5b6,5b7,5b8,5b9,5ba,5bb,5bc,5bd,5be,5bf,1h7t,1h7u,1h7v,1h7w,1h7x,1hiy,1hiz,1iha,1ihb,1ihc,1xrj,2nzi,2nzj,2o6b,2o6e,2o6m,2o6n,2o6t"
_JS_URL_ADA_UNPAIRED: _Final = "1fpu,lj,1fpl 1fq2,lj,1fqc 1if6,1ih5,1if7 1if8,1igr,1if9 1iff,1igy,1ifi 1ifk,1ih5,1ifl 1igy,1igo,1ih3 1igy,1igy,1ih1 1igy,1ih5,1ih4 1xr2,1xr2,1xr5 1xr2,1xr3,1xr7 1xr2,1xr4,1xr9 1xr2,1xrd,1xr6 1xr5,1xr3,1xra 1xr5,1xr4,1xrc 1xr6,1xr3,1xrb 1xrd,1xr3,1xr8 206b,206f,206h 206f,206f,206g 206h,206f,206i"
# END generated by scripts/gen-url-idna.py

_JS_URL_HOST: list = []
# Hangul S, L, V and T bases
_JS_URL_HS, _JS_URL_HL, _JS_URL_HV, _JS_URL_HT = 0xAC00, 0x1100, 0x1161, 0x11A7
# Ada's Punycode works in signed 32-bit integers
_JS_URL_LIMIT: _Final = 0x7FFFFFFF


def _js_url_host_tables():
    """The host tables, decoded once: `[starts, ends, kinds, bidi starts, bidi ends, groups, viramas, L or D, R or D,
    Ada's class-0 code points, Ada's unpaired pairs, their composites]`. The runs `starts`..`ends` hold the code
    points a host may hold, with their kind (`_js_url_kind`); any other non-ASCII code point fails the URL."""
    if _JS_URL_HOST:
        return _JS_URL_HOST
    starts, ends, kinds = [], [], []
    start = -1
    for entry in _JS_URL_IDNA.split():
        parts = entry.split(",")
        start += int(parts[0], 36) + 1
        starts.append(start)
        if len(parts) == 3:
            start += int(parts[1], 36) - 1
        ends.append(start)
        kinds.append(parts[-1])
    bidi = [[], [], []]
    last = -1
    for entry in _JS_URL_BIDI.split():
        gap, count, group = (int(x, 36) for x in entry.split(","))
        bidi[0].append(last + gap + 1)
        last += gap + count
        bidi[1].append(last)
        bidi[2].append(group)
    sets = [
        frozenset(int(x, 36) for x in text.split(",") if x)
        for text in (_JS_URL_VIRAMA, _JS_URL_JOIN_LD, _JS_URL_JOIN_RD, _JS_URL_ADA_CLASS0)
    ]
    unpaired = [_js_b_tuple(int(x, 36) for x in p.split(",")) for p in _JS_URL_ADA_UNPAIRED.split()]
    _js_nfc_tables()
    _JS_URL_HOST[:] = (
        [starts, ends, kinds, *bidi, *sets]
        + [frozenset(p[:2] for p in unpaired), frozenset(p[2] for p in unpaired)]
    # one atomic publish
    )
    return _JS_URL_HOST


def _js_url_kind(cp, t):
    """A non-ASCII code point's host kind: its mapping (a string, empty when ignored), 1 valid, 2 valid but not first
    in a label, or None (the URL fails). Most map to their NFKC case folding (kind `f`), which Unicode never changes
    for an assigned code point, so every Python answers the same; the table names the others."""
    at = _js_bisect.bisect_right(t[0], cp) - 1
    if at < 0 or cp > t[1][at]:
        return None
    kind, c = t[2][at], chr(cp)
    if kind == "k":
        return 2
    if kind == "i":
        return ""
    if kind == "f":
        text = _js_unicodedata.normalize("NFKC", c.casefold())
        text = _js_unicodedata.normalize("NFKC", text.casefold())
    else:
        text = chr(cp + int(kind[1:], 36))
    return 1 if text == c else text


def _js_url_group(cp, t):
    """The bidi group (`_JS_URL_BIDI`): 1 R or AL, 2 AN, 3 EN, 4 ES, CS, ET, ON or BN, 5 NSM, 0 L or other."""
    at = _js_bisect.bisect_right(t[3], cp) - 1
    return t[5][at] if at >= 0 and cp <= t[4][at] else 0


def _js_url_class(cp, t):
    """The canonical combining class Ada's normalization reads (older than the core's for a few marks). Below U+0300
    every class is 0 (Unicode 14 to 17)."""
    return 0 if cp < 0x300 or cp in t[9] else _js_nfc_class(chr(cp))


def _js_url_decomposed(cp, t):
    """Ada's full canonical decomposition of one code point (Hangul syllables included)."""
    if cp < 0xC0 or cp in t[11]:
        return (cp,)
    return _js_b_tuple(_js_b_map(ord, _js_unicodedata.normalize("NFD", chr(cp))))


# (first, second) -> composite or None, answers `_js_url_pair` already gave
_JS_URL_PAIR_SEEN: _Final[dict] = {}


def _js_url_pair(first, second, t):
    """The primary composite of `first` then `second` in Ada's tables, or None (Hangul is composed elsewhere). No
    composite's second code point is below U+0300 (Unicode 14 to 17). Answers are kept (at most 65536 pairs)."""
    if second < 0x300:
        return None
    key = (first, second)
    if key in _JS_URL_PAIR_SEEN:
        return _JS_URL_PAIR_SEEN[key]
    found = None
    if key not in t[10]:
        both = _js_unicodedata.normalize("NFC", chr(first) + chr(second))
        if len(both) == 1 and _js_unicodedata.decomposition(both) == f"{first:04X} {second:04X}":
            found = ord(both)
    if len(_JS_URL_PAIR_SEEN) >= 65536:
        _JS_URL_PAIR_SEEN.clear()
    _JS_URL_PAIR_SEEN[key] = found
    return found


def _js_url_is_nfc(cps, t):
    """Ada's `is_already_nfc`: no code point decomposes to one other, the marks' classes never fall, and no pair
    would compose (Ada does not normalize then: a precomposed letter followed by a mark canonical ordering would
    move before its own mark is left as it is, as Node answers)."""
    for cp in cps:
        if cp >= 0xC0:
            text = _js_unicodedata.decomposition(chr(cp))
            if text and text[0] != "<" and len(_js_url_decomposed(cp, t)) == 1:
                return False
    prev = 0
    for cp in cps:
        cls = _js_url_class(cp, t)
        if cls and prev > cls:
            return False
        prev = cls
    hs, hl, hv, ht = _JS_URL_HS, _JS_URL_HL, _JS_URL_HV, _JS_URL_HT
    i, n = 0, len(cps)
    while i < n:
        cur = cps[i]
        if hl <= cur < hl + 19:
            if i + 1 < n and hv <= cps[i + 1] < hv + 21:
                return False
            i += 1
            continue
        if hs <= cur < hs + 11172:
            if (cur - hs) % 28 and i + 1 < n and ht < cps[i + 1] < ht + 28:
                return False
            i += 1
            continue
        prev, j = -1, i
        while j + 1 < n:
            cls = _js_url_class(cps[j + 1], t)
            if prev < cls and _js_url_pair(cur, cps[j + 1], t) is not None:
                return False
            if cls == 0:
                break
            prev = cls
            j += 1
        i = j + 1
    return True


def _js_url_nfc(text, t):
    """Ada's `normalize` (UTS #46's NFC step, `ada::idna::normalize` ported): the text unchanged when
    `_js_url_is_nfc` holds, else its decomposition, the marks stably sorted by class, then Ada's composition."""
    cps = [ord(c) for c in text]
    if _js_url_is_nfc(cps, t):
        return text
    chars = []
    for cp in cps:
        chars.extend(_js_url_decomposed(cp, t))
    for at in range(1, len(chars)):
        cls = _js_url_class(chars[at], t)
        if cls == 0:
            continue
        cp, back = chars[at], at
        while back and _js_url_class(chars[back - 1], t) > cls:
            chars[back] = chars[back - 1]
            back -= 1
        chars[back] = cp
    hs, hl, hv, ht = _JS_URL_HS, _JS_URL_HL, _JS_URL_HV, _JS_URL_HT
    out, i, n = [], 0, len(chars)
    while i < n:
        cp = chars[i]
        if hl <= cp < hl + 19:
            if i + 1 < n and hv <= chars[i + 1] < hv + 21:
                i += 1
                cp = hs + ((cp - hl) * 21 + chars[i] - hv) * 28
                if i + 1 < n and ht < chars[i + 1] < ht + 28:
                    i += 1
                    cp += chars[i] - ht
            out.append(cp)
        elif hs <= cp < hs + 11172:
            if (cp - hs) % 28 and i + 1 < n and ht < chars[i + 1] < ht + 28:
                i += 1
                cp += chars[i] - ht
            out.append(cp)
        else:
            starter, prev = len(out), -1
            out.append(cp)
            while i + 1 < n:
                nxt = chars[i + 1]
                cls = _js_url_class(nxt, t)
                if prev < cls:
                    composite = _js_url_pair(out[starter], nxt, t)
                    if composite is not None:
                        out[starter] = composite
                        i += 1
                        continue
                if cls == 0:
                    break
                prev = cls
                out.append(nxt)
                i += 1
        i += 1
    return "".join(_js_b_map(chr, out))


_JS_URL_PUNY: _Final = "abcdefghijklmnopqrstuvwxyz0123456789"


def _js_url_adapt(delta, count, first):
    delta = delta // 700 if first else delta // 2
    delta += delta // count
    k = 0
    while delta > 455:
        delta //= 35
        k += 36
    return k + 36 * delta // (delta + 38)


def _js_url_punycode(text):
    """RFC 3492 encode (the part after `xn--`), or None where Ada's 32-bit arithmetic would overflow."""
    cps = [ord(c) for c in text]
    out = [c for c in text if c < "\x80"]
    b = h = len(out)
    if b:
        out.append("-")
    n, delta, bias = 128, 0, 72
    while h < len(cps):
        m = min(c for c in cps if c >= n)
        if m - n > (_JS_URL_LIMIT - delta) // (h + 1):
            return None
        delta += (m - n) * (h + 1)
        n = m
        for c in cps:
            if c < n:
                if delta == _JS_URL_LIMIT:
                    return None
                delta += 1
            elif c == n:
                q, k = delta, 36
                while True:
                    t = 1 if k <= bias else 26 if k >= bias + 26 else k - bias
                    if q < t:
                        break
                    out.append(_JS_URL_PUNY[t + (q - t) % (36 - t)])
                    q = (q - t) // (36 - t)
                    k += 36
                out.append(_JS_URL_PUNY[q])
                bias = _js_url_adapt(delta, h + 1, h == b)
                delta = 0
                h += 1
        delta += 1
        n += 1
    return "".join(out)


def _js_url_unpunycode(text):
    """RFC 3492 decode (lowercase ASCII in) as Ada's `punycode_to_utf32` answers, or None where it fails: a bad
    digit, a 32-bit overflow, a decoded code point below U+0080 or past U+10FFFF (Ada's map then fails it), or a
    result that itself starts `xn--`."""
    cut = text.rfind("-")
    out = list(text[:cut]) if cut >= 0 else []
    if any(c >= "\x80" for c in out):
        return None
    i, n, bias, pos = 0, 128, 72, cut + 1
    while pos < len(text):
        old, w, k = i, 1, 36
        while True:
            if pos >= len(text):
                return None
            digit = _JS_URL_PUNY.find(text[pos])
            pos += 1
            if digit < 0 or digit > (_JS_URL_LIMIT - i) // w:
                return None
            i += digit * w
            t = 1 if k <= bias else 26 if k >= bias + 26 else k - bias
            if digit < t:
                break
            if w > _JS_URL_LIMIT // (36 - t):
                return None
            w *= 36 - t
            k += 36
        bias = _js_url_adapt(i - old, len(out) + 1, old == 0)
        if i // (len(out) + 1) > _JS_URL_LIMIT - n:
            return None
        n += i // (len(out) + 1)
        i %= len(out) + 1
        if n < 0x80 or n > 0x10FFFF:
            return None
        out.insert(i, chr(n))
        i += 1
    decoded = "".join(out)
    return None if decoded.startswith("xn--") else decoded


def _js_url_label_ok(label, t):
    """Ada's `is_label_valid` for a non-ASCII label: no combining mark first; then the first joiner decides
    (ContextJ, Ada's lists: after a virama, or U+200C between a joining-type L or D and an R or D); else, in a
    label holding an R, AL or AN, RFC 5893's rules (an all-NSM label fails)."""
    if _js_url_kind(ord(label[0]), t) == 2:
        return False
    for i, c in enumerate(label):
        if c == "\u200c":
            if i and ord(label[i - 1]) in t[6]:
                return True
            if i == 0 or i + 1 >= len(label):
                return False
            return any(ord(x) in t[7] for x in label[:i]) and any(ord(x) in t[8] for x in label[i + 1 :])
        if c == "\u200d":
            return i > 0 and ord(label[i - 1]) in t[6]
    groups = [_js_url_group(ord(c), t) for c in label]
    last = len(groups) - 1
    while last >= 0 and groups[last] == 5:
        last -= 1
    if last < 0:
        return False
    if 1 not in groups and 2 not in groups:
        return True
    if groups[0] != 1:
        # Ada fails a right-to-left label that does not start R or AL (an L start too)
        return False
    en = an = False
    for i in range(last + 1):
        group = groups[i]
        if group == 0:
            return False
        if group == 3:
            en = True
        elif group == 2:
            an = True
        if en and an:
            return False
    return groups[last] in (1, 2, 3)


def _js_url_idna(domain):
    """Domain to ASCII (UTS #46 nontransitional, CheckBidi and CheckJoiners) of a non-ASCII domain as Ada's
    `to_ascii` answers it, or None (the URL fails): each code point mapped (`_JS_URL_IDNA`, Node's answers), the
    text normalized as Ada does (`_js_url_nfc`), each `xn--` label decoded and checked, each other non-ASCII label
    checked (`_js_url_label_ok`) and Punycode-encoded."""
    if len(domain.encode("utf-8", "surrogatepass")) > 16384:
        # Ada's max_domain_input_bytes
        return None
    t = _js_url_host_tables()
    mapped = []
    for c in domain:
        if c < "\x80":
            mapped.append(c.lower())
            continue
        kind = _js_url_kind(ord(c), t)
        if kind is None:
            return None
        mapped.append(c if type(kind) is int else kind)
    text = "".join(mapped)
    if not text.isascii():
        text = _js_url_nfc(text, t)
    labels = text.split(".")
    for at, label in enumerate(labels):
        if label.startswith("xn--"):
            if not label.isascii():
                return None
            decoded = _js_url_unpunycode(label[4:])
            if decoded is None or decoded.isascii():
                return None
            for c in decoded:
                if (c != c.lower()) if c < "\x80" else type(_js_url_kind(ord(c), t)) is not int:
                    return None
            if _js_url_nfc(decoded, t) != decoded or not _js_url_label_ok(decoded, t):
                return None
        elif not label.isascii():
            encoded = _js_url_punycode(label) if _js_url_label_ok(label, t) else None
            if encoded is None:
                return None
            labels[at] = "xn--" + encoded
    return ".".join(labels)


def _js_url_ipv4_number(text):
    """The IPv4 number parser: an int, or None."""
    if text == "":
        return None
    radix = 10
    if text[:2] in ("0x", "0X"):
        text, radix = text[2:], 16
    elif len(text) > 1 and text[0] == "0":
        text, radix = text[1:], 8
    if text == "":
        return 0
    digits = "0123456789abcdefABCDEF" if radix == 16 else "0123456789"[:radix]
    if not all(c in digits for c in text):
        return None
    return int(text, radix)


def _js_url_ends_in_number(text):
    parts = text.split(".")
    if parts[-1] == "":
        if len(parts) == 1:
            return False
        parts.pop()
    last = parts[-1]
    if last != "" and last.isascii() and last.isdigit():
        return True
    return _js_url_ipv4_number(last) is not None


def _js_url_ipv4(text):
    """The IPv4 parser: the address's dotted text, or None."""
    parts = text.split(".")
    if parts[-1] == "" and len(parts) > 1:
        parts.pop()
    if len(parts) > 4:
        return None
    numbers = []
    for part in parts:
        n = _js_url_ipv4_number(part)
        if n is None:
            return None
        numbers.append(n)
    if any(n > 255 for n in numbers[:-1]) or numbers[-1] >= 256 ** (5 - len(numbers)):
        return None
    address = numbers[-1]
    for i, n in enumerate(numbers[:-1]):
        address += n * 256 ** (3 - i)
    return ".".join(str((address >> s) & 255) for s in (24, 16, 8, 0))


def _js_url_ipv6(text):
    """The IPv6 parser: eight pieces, or None."""
    address = [0] * 8
    piece, compress, i, n = 0, None, 0, len(text)
    hexd = "0123456789abcdefABCDEF"
    if text[:1] == ":":
        if text[1:2] != ":":
            return None
        i, piece = 2, 1
        compress = piece
    while i < n:
        if piece == 8:
            return None
        if text[i] == ":":
            if compress is not None:
                return None
            i += 1
            piece += 1
            compress = piece
            continue
        value = length = 0
        while length < 4 and i < n and text[i] in hexd:
            value = value * 16 + int(text[i], 16)
            i += 1
            length += 1
        if i < n and text[i] == ".":
            if length == 0 or piece > 6:
                return None
            i -= length
            seen = 0
            while i < n:
                v4 = None
                if seen > 0:
                    if text[i] == "." and seen < 4:
                        i += 1
                    else:
                        return None
                if i >= n or not "0" <= text[i] <= "9":
                    return None
                while i < n and "0" <= text[i] <= "9":
                    d = ord(text[i]) - 48
                    if v4 is None:
                        v4 = d
                    elif v4 == 0:
                        return None
                    else:
                        v4 = v4 * 10 + d
                    if v4 > 255:
                        return None
                    i += 1
                address[piece] = address[piece] * 0x100 + v4
                seen += 1
                if seen in (2, 4):
                    piece += 1
            if seen != 4:
                return None
            break
        elif i < n and text[i] == ":":
            i += 1
            if i >= n:
                return None
        elif i < n:
            return None
        address[piece] = value
        piece += 1
    if compress is not None:
        swaps = piece - compress
        piece = 7
        while piece != 0 and swaps > 0:
            j = compress + swaps - 1
            address[piece], address[j] = address[j], address[piece]
            piece -= 1
            swaps -= 1
    elif piece != 8:
        return None
    return address


def _js_url_ipv6_text(address):
    best, best_len, run, run_len = None, 1, None, 0
    for i, v in enumerate(address + [1]):
        if v == 0:
            if run is None:
                run, run_len = i, 0
            run_len += 1
        else:
            if run is not None and run_len > best_len:
                best, best_len = run, run_len
            run = None
    out = ""
    skip = False
    for i, v in enumerate(address):
        if skip and v == 0:
            continue
        skip = False
        if i == best:
            out += "::" if i == 0 else ":"
            skip = True
            continue
        out += f"{v:x}" + (":" if i != 7 else "")
    return out


def _js_url_host(text, opaque):
    """The host parser: the host's serialized text, or None (the URL fails)."""
    if text[:1] == "[":
        if text[-1:] != "]":
            return None
        address = _js_url_ipv6(text[1:-1])
        return None if address is None else "[" + _js_url_ipv6_text(address) + "]"
    if opaque:
        if any(c in _JS_URL_FORBIDDEN_HOST for c in text):
            return None
        return _js_url_pe(text, _JS_URL_C0)
    domain = _js_url_pct_decode(text).decode("utf-8", "replace")
    if domain.isascii():
        domain = domain.lower()
    else:
        domain = _js_url_idna(domain)
        if not domain:
            return None
    if any(c in _JS_URL_FORBIDDEN_DOMAIN for c in domain):
        return None
    if _js_url_ends_in_number(domain):
        return _js_url_ipv4(domain)
    return domain


def _js_url_drive(text, normalized=False):
    """A (normalized) Windows drive letter: an ASCII letter then `:` (or `|`)."""
    return (
        len(text) == 2
        and text[0].isascii()
        and text[0].isalpha()
        and (text[1] == ":" or (not normalized and text[1] == "|"))
    )


def _js_url_starts_drive(text, at):
    return _js_url_drive(text[at : at + 2]) and (len(text) == at + 2 or text[at + 2] in "/\\?#")


def _js_url_shorten(url):
    path = url.path
    if url.scheme == "file" and len(path) == 1 and _js_url_drive(path[0], True):
        return
    if path:
        path.pop()


@_mypyc_attr(native_class=False)
class _JsURLRecord:
    """A URL record. `path` is a list of segments, or a string (an opaque path)."""

    __slots__ = ("scheme", "username", "password", "host", "port", "path", "query", "fragment")

    def __init__(self):
        self.scheme = self.username = self.password = ""
        self.host = self.port = self.query = self.fragment = None
        self.path = []

    def copy(self):
        other = _JsURLRecord()
        for name in _JsURLRecord.__slots__:
            setattr(other, name, getattr(self, name))
        if type(self.path) is list:
            other.path = list(self.path)
        return other

    def href(self, fragment=True):
        out = self.scheme + ":"
        if self.host is not None:
            out += "//"
            if self.username or self.password:
                out += self.username + (":" + self.password if self.password else "") + "@"
            out += self.host
            if self.port is not None:
                out += ":" + str(self.port)
        path = self.path
        if type(path) is str:
            out += path
        else:
            if self.host is None and len(path) > 1 and path[0] == "":
                out += "/."
            out += "".join("/" + s for s in path)
        if self.query is not None:
            out += "?" + self.query
        if fragment and self.fragment is not None:
            out += "#" + self.fragment
        return out

    def pathname(self):
        return self.path if type(self.path) is str else "".join("/" + s for s in self.path)

    def origin(self):
        scheme = self.scheme
        if scheme == "blob":
            inner = _js_url_basic(self.pathname()) if type(self.path) is str else None
            if inner is not None and inner.scheme in ("http", "https"):
                return inner.origin()
            return "null"
        if scheme in ("ftp", "http", "https", "ws", "wss"):
            return scheme + "://" + self.host + ("" if self.port is None else ":" + str(self.port))
        return "null"


_JS_URL_ALPHA: _Final = frozenset("abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ")
_JS_URL_SCHEME_CHARS: _Final = _JS_URL_ALPHA | frozenset("0123456789+-.")
_JS_URL_DIGITS: _Final = frozenset("0123456789")
_JS_URL_SLASHES: _Final = frozenset("/\\")
_JS_URL_DOTS: _Final = frozenset({".", "%2e"})
_JS_URL_DOUBLE_DOTS: _Final = frozenset({"..", ".%2e", "%2e.", "%2e%2e"})
_JS_URL_STRIP: _Final = "".join(map(chr, range(0x21)))
_JS_URL_TAB_NL: _Final = {9: None, 10: None, 13: None}


def _js_url_basic(text, base=None, url=None, override=0):
    """The basic URL parser (states numbered in the Standard's order: 1 scheme start ... 21 fragment). Answers the
    record, or None for failure; with `url` and a state `override` it is a setter's run on `url` (which it
    changes in place) and its answer only says whether it failed."""
    if url is None:
        url = _JsURLRecord()
        text = text.strip(_JS_URL_STRIP)
    if "\t" in text or "\n" in text or "\r" in text:
        text = text.translate(_JS_URL_TAB_NL)
    state = override or 1
    buf = ""
    at_seen = brackets = password_seen = False
    i, n = 0, len(text)
    special = url.scheme in _JS_URL_SPECIAL
    while i <= n:
        c = text[i] if i < n else ""
        if state == 1:
            if c in _JS_URL_ALPHA:
                buf += c.lower()
                state = 2
            elif not override:
                state = 3
                i -= 1
            else:
                return None
        elif state == 2:
            if c in _JS_URL_SCHEME_CHARS:
                buf += c.lower()
            elif c == ":":
                if override:
                    if special != (buf in _JS_URL_SPECIAL):
                        return url
                    if (url.username or url.password or url.port is not None) and buf == "file":
                        return url
                    if url.scheme == "file" and url.host == "":
                        return url
                url.scheme = buf
                special = buf in _JS_URL_SPECIAL
                if override:
                    if url.port is not None and url.port == _JS_URL_SPECIAL.get(buf):
                        url.port = None
                    return url
                buf = ""
                if url.scheme == "file":
                    state = 14
                elif special and base is not None and base.scheme == url.scheme:
                    state = 4
                elif special:
                    state = 8
                elif text.startswith("/", i + 1):
                    state = 5
                    i += 1
                else:
                    url.path = ""
                    state = 19
            elif not override:
                buf = ""
                state = 3
                i = -1
            else:
                return None
        elif state == 3:
            opaque_base = base is not None and type(base.path) is str
            if base is None or (opaque_base and c != "#"):
                return None
            if opaque_base:
                url.scheme, url.path, url.query, url.fragment = base.scheme, base.path, base.query, ""
                special = False
                state = 21
            else:
                state = 6 if base.scheme != "file" else 14
                i -= 1
        elif state == 4:
            if c == "/" and text.startswith("/", i + 1):
                state = 9
                i += 1
            else:
                state = 6
                i -= 1
        elif state == 5:
            if c == "/":
                state = 10
            else:
                state = 18
                i -= 1
        elif state == 6:
            url.scheme = base.scheme
            special = url.scheme in _JS_URL_SPECIAL
            if c == "/" or (special and c == "\\"):
                state = 7
            else:
                url.username, url.password, url.host, url.port = base.username, base.password, base.host, base.port
                url.path, url.query = list(base.path), base.query
                if c == "?":
                    url.query = ""
                    state = 20
                elif c == "#":
                    url.fragment = ""
                    state = 21
                elif c != "":
                    url.query = None
                    _js_url_shorten(url)
                    state = 18
                    i -= 1
        elif state == 7:
            if special and c in _JS_URL_SLASHES:
                state = 9
            elif c == "/":
                state = 10
            else:
                url.username, url.password, url.host, url.port = base.username, base.password, base.host, base.port
                state = 18
                i -= 1
        elif state == 8:
            state = 9
            if c == "/" and text.startswith("/", i + 1):
                i += 1
            else:
                i -= 1
        elif state == 9:
            if c not in _JS_URL_SLASHES:
                state = 10
                i -= 1
        elif state == 10:
            if c == "@":
                if at_seen:
                    buf = "%40" + buf
                at_seen = True
                for ch in buf:
                    if ch == ":" and not password_seen:
                        password_seen = True
                    elif password_seen:
                        url.password += _js_url_pe(ch, _JS_URL_USERINFO)
                    else:
                        url.username += _js_url_pe(ch, _JS_URL_USERINFO)
                buf = ""
            elif c in ("", "/", "?", "#") or (special and c == "\\"):
                if at_seen and buf == "":
                    return None
                i -= len(buf) + 1
                buf = ""
                state = 11
            else:
                buf += c
        elif state == 11 or state == 12:
            if override and url.scheme == "file":
                i -= 1
                state = 16
            elif c == ":" and not brackets:
                if buf == "" or override == 12:
                    return None
                host = _js_url_host(buf, not special)
                if host is None:
                    return None
                url.host = host
                buf = ""
                state = 13
            elif c in ("", "/", "?", "#") or (special and c == "\\"):
                i -= 1
                if special and buf == "":
                    return None
                if override and buf == "" and (url.username or url.password or url.port is not None):
                    return None
                host = _js_url_host(buf, not special)
                if host is None:
                    return None
                url.host = host
                buf = ""
                state = 17
                if override:
                    return url
            else:
                if c == "[":
                    brackets = True
                elif c == "]":
                    brackets = False
                buf += c
        elif state == 13:
            if c in _JS_URL_DIGITS:
                buf += c
            elif c in ("", "/", "?", "#") or (special and c == "\\") or override:
                if buf != "":
                    port = int(buf)
                    if port > 65535:
                        return None
                    url.port = None if _JS_URL_SPECIAL.get(url.scheme) == port else port
                    buf = ""
                    if override:
                        return url
                if override:
                    return None
                state = 17
                i -= 1
            else:
                return None
        elif state == 14:
            url.scheme = "file"
            special = True
            url.host = ""
            if c in _JS_URL_SLASHES:
                state = 15
            elif base is not None and base.scheme == "file":
                url.host, url.path, url.query = base.host, list(base.path), base.query
                if c == "?":
                    url.query = ""
                    state = 20
                elif c == "#":
                    url.fragment = ""
                    state = 21
                elif c != "":
                    url.query = None
                    if not _js_url_starts_drive(text, i):
                        _js_url_shorten(url)
                    else:
                        url.path = []
                    state = 18
                    i -= 1
            else:
                state = 18
                i -= 1
        elif state == 15:
            if c in _JS_URL_SLASHES:
                state = 16
            else:
                if base is not None and base.scheme == "file":
                    url.host = base.host
                    if (
                        not _js_url_starts_drive(text, i)
                        and base.path
                        and _js_url_drive(base.path[0], True)
                    ):
                        url.path.append(base.path[0])
                state = 18
                i -= 1
        elif state == 16:
            if c in ("", "/", "\\", "?", "#"):
                i -= 1
                if not override and _js_url_drive(buf):
                    state = 18
                elif buf == "":
                    url.host = ""
                    if override:
                        return url
                    state = 17
                else:
                    host = _js_url_host(buf, False)
                    if host is None:
                        return None
                    url.host = "" if host == "localhost" else host
                    if override:
                        return url
                    buf = ""
                    state = 17
            else:
                buf += c
        elif state == 17:
            if special:
                state = 18
                if c not in _JS_URL_SLASHES:
                    i -= 1
            elif not override and c == "?":
                url.query = ""
                state = 20
            elif not override and c == "#":
                url.fragment = ""
                state = 21
            elif c != "":
                state = 18
                if c != "/":
                    i -= 1
            elif override and url.host is None:
                url.path.append("")
        elif state == 18:
            if c in ("", "/") or (special and c == "\\") or (not override and c in ("?", "#")):
                seg = _js_url_pe(buf, _JS_URL_PATH)
                low = seg.lower() if "%" in seg else seg
                slash = c == "/" or (special and c == "\\")
                if low in _JS_URL_DOUBLE_DOTS:
                    _js_url_shorten(url)
                    if not slash:
                        url.path.append("")
                elif low in _JS_URL_DOTS:
                    if not slash:
                        url.path.append("")
                else:
                    if url.scheme == "file" and not url.path and _js_url_drive(seg):
                        seg = seg[0] + ":"
                    url.path.append(seg)
                buf = ""
                if c == "?":
                    url.query = ""
                    state = 20
                elif c == "#":
                    url.fragment = ""
                    state = 21
            else:
                buf += c
        elif state == 19:
            end = i
            while end < n and text[end] not in "?#":
                end += 1
            run = _js_url_pe(text[i:end], _JS_URL_C0)
            if end < n and run.endswith(" "):
                run = run[:-1] + "%20"
            url.path += run
            i = end
            if end == n:
                break
            if text[end] == "?":
                url.query = ""
                state = 20
            else:
                url.fragment = ""
                state = 21
        elif state == 20:
            end = n if override else text.find("#", i)
            if end < 0:
                end = n
            url.query += _js_url_pe(text[i:end], _JS_URL_SPECIAL_QUERY if special else _JS_URL_QUERY)
            i = end
            if end == n:
                break
            url.fragment = ""
            state = 21
        elif state == 21:
            url.fragment += _js_url_pe(text[i:], _JS_URL_FRAGMENT)
            break
        i += 1
    return url


def _js_url_form_parse(text):
    """The application/x-www-form-urlencoded parser: a list of `[name, value]`."""
    out = []
    for part in text.split("&"):
        if part == "":
            continue
        name, eq, value = part.partition("=")
        out.append(
            [
                _js_url_pct_decode(name.replace("+", " ")).decode("utf-8", "replace"),
                _js_url_pct_decode(value.replace("+", " ")).decode("utf-8", "replace") if eq else "",
            ]
        )
    return out


_JS_URL_HEX: _Final = frozenset("0123456789abcdefABCDEF")


def _js_url_node_unescape(token):
    """Node's `querystring.unescape` of one name or value of `new URLSearchParams(string)`: `decodeURIComponent`, and
    where that throws, each UTF-16 unit kept as its low byte (`%XX` as its byte) and the bytes read as UTF-8."""
    parts, i, n = [], 0, len(token)
    try:
        while i < n:
            j = token.find("%", i)
            if j < 0:
                parts.append(token[i:])
                break
            parts.append(token[i:j])
            data = _js_b_bytearray()
            while j < n and token[j] == "%":
                pair = token[j + 1 : j + 3]
                if len(pair) < 2 or pair[0] not in _JS_URL_HEX or pair[1] not in _JS_URL_HEX:
                    raise ValueError
                data.append(int(pair, 16))
                j += 3
            parts.append(data.decode("utf-8"))
            i = j
        return "".join(parts)
    except ValueError:
        units = token.encode("utf-16-le", "surrogatepass")
        codes = [units[k] | units[k + 1] << 8 for k in range(0, len(units), 2)]
        out, k, last = _js_b_bytearray(), 0, len(codes) - 2
        while k < len(codes):
            c = codes[k]
            if c == 37 and k < last:
                hi, lo = chr(codes[k + 1]), chr(codes[k + 2])
                if hi in _JS_URL_HEX and lo in _JS_URL_HEX:
                    out.append(int(hi + lo, 16))
                    k += 3
                    continue
            out.append(c & 255)
            k += 1
        return out.decode("utf-8", "replace")


def _js_url_node_params(text):
    """Node's `parseParams` of a non-ASCII `new URLSearchParams(string)` (lib/internal/url.js): `+` is a space, and a
    name or value is unescaped (`_js_url_node_unescape`) only when it holds a `%` and two hex digits (a `+` between
    them does not break the run, as Node's check reads)."""
    out = []
    for part in text.split("&"):
        if part == "":
            continue
        name, eq, value = part.partition("=")
        pair = []
        for token in (name, value):
            check, encoded = 0, False
            for c in token:
                if c == "+" or encoded:
                    continue
                if c == "%":
                    check = 1
                elif check:
                    check = check + 1 if c in _JS_URL_HEX else 0
                    encoded = check == 3
            token = token.replace("+", " ")
            pair.append(_js_url_node_unescape(token) if encoded else token)
        out.append(pair if eq else [pair[0], ""])
    return out


def _js_url_form_text(pairs):
    """The application/x-www-form-urlencoded serializer (a space is `+`)."""
    return "&".join(
        _js_url_pe(name, _JS_URL_FORM) + "=" + _js_url_pe(value, _JS_URL_FORM)
        for name, value in pairs
    )


@_mypyc_attr(native_class=False)
class _JsURLError(_JsTypeError):
    """Node's `TypeError` with a `code` (`ERR_INVALID_URL` also carries `input`, and `base` when one was given)."""

    _js_own = frozenset({"code", "input", "base"})

    def __init__(self, message, code, *extra):
        _JsTypeError.__init__(self, message)
        self.code = code
        if extra:
            self.input = extra[0]
        if len(extra) > 1:
            self.base = extra[1]


def _js_url_missing(names):
    return _JsURLError(f"The {names} must be specified", "ERR_MISSING_ARGS")


def _js_url_record(args):
    """`args` of `new URL(...)`, `URL.canParse` or `URL.parse`: the parsed record, or the error to throw."""
    if not args:
        return _js_url_missing('"url" argument')
    text = _js_url_text(args[0])
    base = None
    if len(args) > 1 and args[1] is not _JS_UNDEFINED:
        base_text = _js_url_text(args[1])
        base = _js_url_basic(base_text)
        if base is None:
            return _JsURLError("Invalid URL", "ERR_INVALID_URL", text, base_text)
        url = _js_url_basic(text, base)
        return _JsURLError("Invalid URL", "ERR_INVALID_URL", text, base_text) if url is None else url
    url = _js_url_basic(text)
    return _JsURLError("Invalid URL", "ERR_INVALID_URL", text) if url is None else url


_JS_URL_GETTERS: _Final = frozenset(
    ("href", "origin", "protocol", "username", "password", "host", "hostname", "port", "pathname", "search")
    + ("searchParams", "hash")
)


@_mypyc_attr(native_class=False)
class _JsURL(_JsViewBase):
    """A URL object: its record (`_r`) and, once read, its `searchParams` (`_sp`), whose list it keeps in step."""

    __slots__ = ("_r", "_sp")
    _js_kind = "URL"

    def __init__(self, record):
        self._r = record
        self._sp = None

    def _js_read(self, key):
        r = self._r
        if key == "href":
            return r.href()
        if key == "hostname":
            return "" if r.host is None else r.host
        if key == "protocol":
            return r.scheme + ":"
        if key == "pathname":
            return r.pathname()
        if key == "search":
            return "?" + r.query if r.query else ""
        if key == "hash":
            return "#" + r.fragment if r.fragment else ""
        if key == "host":
            if r.host is None:
                return ""
            return r.host if r.port is None else r.host + ":" + str(r.port)
        if key == "port":
            return "" if r.port is None else str(r.port)
        if key == "origin":
            return r.origin()
        if key == "username":
            return r.username
        if key == "password":
            return r.password
        if key == "searchParams":
            if self._sp is None:
                self._sp = _JsURLSearchParams(_js_url_form_parse(r.query) if r.query else [], self)
            return self._sp
        if key in ("toString", "toJSON") or key in _JS_OBJECT_PROTO_NAMES:
            raise _js_method_value(key)
        if type(key) is str:
            return _JS_UNDEFINED
        raise TypeError(f"crabpot: reading {_js_str(key)!r} of a URL is outside the subset")

    def _js_write(self, key, value):
        r = self._r
        if key in ("origin", "searchParams"):
            raise _JsTypeError(f"Cannot set property {key} of [object URL] which has only a getter")
        if key not in _JS_URL_GETTERS:
            raise TypeError(f"crabpot: assigning {_js_str(key)!r} of a URL is outside the subset")
        text = _js_url_text(value)
        cannot = r.host is None or r.host == "" or r.scheme == "file"
        if key == "href":
            record = _js_url_basic(text)
            if record is None:
                raise _JsURLError("Invalid URL", "ERR_INVALID_URL", text)
            self._r = record
            self._js_sync_list()
        elif key == "protocol":
            _js_url_basic(text + ":", None, r, 1)
        elif key == "username" or key == "password":
            if not cannot:
                setattr(r, key, _js_url_pe(text, _JS_URL_USERINFO))
        elif key == "host" or key == "hostname":
            if type(r.path) is not str:
                _js_url_basic(text, None, r, 11 if key == "host" else 12)
        elif key == "port":
            if not cannot:
                if text == "":
                    r.port = None
                else:
                    _js_url_basic(text, None, r, 13)
        elif key == "pathname":
            if type(r.path) is not str:
                r.path = []
                _js_url_basic(text, None, r, 17)
        elif key == "search":
            if text == "":
                r.query = None
            else:
                r.query = ""
                _js_url_basic(text[1:] if text[0] == "?" else text, None, r, 20)
            self._js_sync_list()
        else:
            if text == "":
                r.fragment = None
            else:
                r.fragment = ""
                _js_url_basic(text[1:] if text[0] == "#" else text, None, r, 21)

    def _js_sync_list(self):
        if self._sp is not None:
            query = self._r.query
            self._sp._list[:] = _js_url_form_parse(query) if query else []

    def _js_method(self, key):
        if key == "toString" or key == "toJSON":
            return lambda *_: self._r.href()
        raise TypeError(f"crabpot: calling {_js_str(key)!r} of a URL is outside the subset")

    def _js_text(self):
        return self._r.href()

    def _js_keys(self):
        return []

    def _js_json_text(self):
        return _js_json_quote(self._r.href())


@_mypyc_attr(native_class=False)
class _JsURLSearchParams(_JsTypedBase):
    """A `URLSearchParams`: its list of `[name, value]` and the URL it belongs to (or None), whose query each change
    rewrites (the Standard's update steps). It iterates as `entries()` does."""

    __slots__ = ("_list", "_url")
    _js_kind = "URLSearchParams"
    # the core's `_js_m_*` collection helpers hand it its own method
    _js_params = True

    def __init__(self, pairs, url=None):
        self._list = pairs
        self._url = url

    def _js_update(self):
        if self._url is not None:
            text = _js_url_form_text(self._list)
            self._url._r.query = text or None

    def __iter__(self):
        i = 0
        while i < len(self._list):
            name, value = self._list[i]
            yield [name, value]
            i += 1

    def _js_read(self, key):
        if key == "size":
            return len(self._list)
        if key in _JS_URL_PARAM_METHODS or key in _JS_OBJECT_PROTO_NAMES:
            raise _js_method_value(key)
        if type(key) is str:
            return _JS_UNDEFINED
        raise TypeError(f"crabpot: reading {_js_str(key)!r} of a URLSearchParams is outside the subset")

    def _js_write(self, key, value):
        if key == "size":
            raise _JsTypeError("Cannot set property size of [object URLSearchParams] which has only a getter")
        raise TypeError(f"crabpot: assigning {_js_str(key)!r} of a URLSearchParams is outside the subset")

    def _js_set_from(self, name, value):
        """`params.set(name, value)` through the core's two-argument `.set` row (`_js_m_set`); the one-argument
        call has its own row (`method.set.one`, `_js_m_set1`), so an `undefined` here was written: `"undefined"`."""
        return self._js_method("set")(name, value)

    def _js_method(self, key):
        items = self._list
        if key not in _JS_URL_PARAM_METHODS:
            raise TypeError(f"crabpot: calling {_js_str(key)!r} of a URLSearchParams is outside the subset")

        def need(args, count):
            if len(args) < count:
                raise _js_url_missing('"name" and "value" arguments' if count == 2 else '"name" argument')
            return [_js_url_text(a) for a in args[:count]]

        def call(*args):
            if key == "append":
                items.append(need(args, 2))
            elif key == "get":
                (name,) = need(args, 1)
                return _js_b_next((v for k, v in items if k == name), None)
            elif key == "getAll":
                (name,) = need(args, 1)
                return [v for k, v in items if k == name]
            elif key == "has" or key == "delete":
                (name,) = need(args, 1)
                value = None if len(args) < 2 or args[1] is _JS_UNDEFINED else _js_url_text(args[1])
                hit = [k == name and (value is None or v == value) for k, v in items]
                if key == "has":
                    return any(hit)
                items[:] = [p for p, h in _js_b_zip(items, hit) if not h]
            elif key == "set":
                name, value = need(args, 2)
                first = _js_b_next((i for i, (k, _) in enumerate(items) if k == name), None)
                if first is None:
                    items.append([name, value])
                else:
                    items[first] = [name, value]
                    items[first + 1 :] = [p for p in items[first + 1 :] if p[0] != name]
            elif key == "sort":
                items.sort(key=lambda p: p[0].encode("utf-16-be", "surrogatepass"))
            elif key == "toString":
                return _js_url_form_text(items)
            elif key == "forEach":
                if not args or not callable(args[0]):
                    raise TypeError("crabpot: URLSearchParams.forEach of anything but a function is outside the subset")
                callback = _js_loosen(args[0], 3)
                i = 0
                while i < len(items):
                    name, value = items[i]
                    callback(value, name, self)
                    i += 1
                return _JS_UNDEFINED
            else:
                walk = self.__iter__()
                if key == "keys":
                    return _JsLiveIter(p[0] for p in walk)
                if key == "values":
                    return _JsLiveIter(p[1] for p in walk)
                return _JsLiveIter(walk)
            if key != "has":
                self._js_update()
            return _JS_UNDEFINED

        return call

    def _js_text(self):
        return _js_url_form_text(self._list)

    def _js_keys(self):
        return []

    def _js_json_text(self):
        return "{}"


_JS_URL_PARAM_METHODS: _Final = frozenset(
    ("append", "delete", "get", "getAll", "has", "set", "sort", "toString", "forEach", "keys", "values", "entries")
)


@_mypyc_attr(native_class=False)
class _JsURLClass(_JsViewBase):
    """`URL` or `URLSearchParams` read as a value: a function (`typeof` answers so) whose `canParse` and `parse`
    (`URL`'s) can be read and called; calling it without `new` is Node's TypeError."""

    __slots__ = ("_name",)
    _js_kind = "Function"

    def __init__(self, name):
        self._name = name

    def __call__(self, *args):
        raise _JsTypeError(f"Class constructor {self._name} cannot be invoked without 'new'")

    def _js_read(self, key):
        if self._name == "URL" and key in ("canParse", "parse"):
            return _js_url_can_parse if key == "canParse" else _js_url_parse
        if key == "name":
            return self._name
        raise TypeError(f"crabpot: reading {_js_str(key)!r} of {self._name} is outside the subset")

    def _js_write(self, key, value):
        raise TypeError(f"crabpot: assigning {_js_str(key)!r} of {self._name} is outside the subset")

    def _js_method(self, key):
        if self._name == "URL" and key in ("canParse", "parse"):
            return _js_url_can_parse if key == "canParse" else _js_url_parse
        raise TypeError(f"crabpot: calling {_js_str(key)!r} of {self._name} is outside the subset")

    def _js_text(self):
        raise TypeError(f"crabpot: the text of {self._name} is outside the subset")

    def _js_keys(self):
        return []

    def _js_json_text(self):
        raise TypeError(f"crabpot: JSON of {self._name} is outside the subset")


_JS_URL: _Final = _JsURLClass("URL")
_JS_URL_SEARCH_PARAMS: _Final = _JsURLClass("URLSearchParams")


def _js_url_new(*args):
    """`new URL(input[, base])`: a URL, or Node's TypeError (`Invalid URL`, code `ERR_INVALID_URL`)."""
    record = _js_url_record(args)
    if isinstance(record, BaseException):
        raise record
    return _JsURL(record)


def _js_url_call(*args):
    raise _JsTypeError("Class constructor URL cannot be invoked without 'new'")


def _js_url_can_parse(*args):
    """`URL.canParse(input[, base])`."""
    record = _js_url_record(args)
    if isinstance(record, _JsURLError) and record.code == "ERR_MISSING_ARGS":
        raise record
    return not isinstance(record, BaseException)


def _js_url_parse(*args):
    """`URL.parse(input[, base])`: a URL, or null."""
    record = _js_url_record(args)
    if isinstance(record, _JsURLError) and record.code == "ERR_MISSING_ARGS":
        raise record
    return None if isinstance(record, BaseException) else _JsURL(record)


_JS_URL_TUPLE: _Final = "Each query pair must be an iterable [name, value] tuple"


def _js_url_iterates(value):
    """Whether `value` has an iterator the subset walks (an array, a Map, a Set, a generator, a live
    iterator, a typed array or a URLSearchParams): Node's `typeof init[Symbol.iterator] === "function"`."""
    return isinstance(value, (list, _JsMap, _JsSet, _JS_ITER_TYPES))


def _js_url_params_new(*args):
    """`new URLSearchParams(init)` as Node's constructor (lib/internal/url.js) reads `init`: `undefined` is empty;
    another URLSearchParams is copied; an object or a function with an iterator is a sequence of pairs, each pair
    walked to a list of USVStrings (all of them first, then each checked to hold two: `ERR_INVALID_TUPLE`); any
    other object is a record (own enumerable keys, a key repeated after USVString conversion keeps its first
    place and takes the last value); anything else is a string (a leading `?` dropped)."""
    init = args[0] if args else _JS_UNDEFINED
    if init is _JS_UNDEFINED:
        return _JsURLSearchParams([])
    if isinstance(init, _JsURLSearchParams):
        return _JsURLSearchParams([list(p) for p in init._list])
    if init is None or type(init) in (str, bool, int, float, _JsBigInt):
        text = _js_url_text(init)
        text = text[1:] if text[:1] == "?" else text
        return _JsURLSearchParams(_js_url_form_parse(text) if text.isascii() else _js_url_node_params(text))
    if _js_url_iterates(init):
        walked = []
        for pair in _js_spread_list(init, None, False):
            if pair is None or pair is _JS_UNDEFINED or type(pair) in (str, bool, int, float, _JsBigInt):
                raise _JsURLError(_JS_URL_TUPLE, "ERR_INVALID_TUPLE")
            if _js_url_iterates(pair):
                walked.append([_js_url_text(x) for x in _js_spread_list(pair, None, False)])
            elif isinstance(pair, _JsViewBase) or (
                (type(pair) is dict or isinstance(pair, _JS_OBJECT_CLASS) or callable(pair))
                and (type(pair) is dict or not _js_b_hasattr(type(pair), "__iter__"))
            ):
                # an object with no iterator
                raise _JsURLError(_JS_URL_TUPLE, "ERR_INVALID_TUPLE")
            else:
                raise TypeError("crabpot: a URLSearchParams pair of this kind is outside the subset")
        for pair in walked:
            if len(pair) != 2:
                raise _JsURLError(_JS_URL_TUPLE, "ERR_INVALID_TUPLE")
        return _JsURLSearchParams(walked)
    if isinstance(init, _JsViewBase):
        # a URL, a Date, a DataView: no iterator, no own enumerable key
        keys = []
    elif callable(init) or (type(init) is not dict and _js_b_hasattr(type(init), "__iter__")):
        # A function's own keys, or an object whose iterator the subset does not model.
        raise TypeError("crabpot: new URLSearchParams of this value is outside the subset")
    elif type(init) is dict or isinstance(init, _JS_OBJECT_CLASS):
        keys = _js_object_keys(init)
    else:
        raise TypeError("crabpot: new URLSearchParams of this value is outside the subset")
    pairs, seen = [], {}
    for key in keys:
        name, value = _js_url_text(key), _js_url_text(_js_get(init, key))
        at = seen.get(name)
        if at is None:
            seen[name] = len(pairs)
            pairs.append([name, value])
        else:
            pairs[at][1] = value
    return _JsURLSearchParams(pairs)


def _js_url_params_call(*args):
    raise _JsTypeError("Class constructor URLSearchParams cannot be invoked without 'new'")

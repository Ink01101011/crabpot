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
    _js_own_keys,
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
    "_JS_URL_IDNA_STRINGS",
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
# 4815 entries, 938 strings, 441 bidi runs
_JS_URL_IDNA: _Final = (
    "4h,7,v 1,v 0,d-21 0,2,v 0,i 0,v 1,2,v 0,2,d-3k 1,dlj 0,2,v 1,d-3s 0,d-23 0,v 0,s0 0,s1 0,s2 0,v "
    "0,n,dw 0,v 0,7,dw 0,x,v 0,1c,d1/v 0,s3 0,v 0,s4 0,s4 0,d1 0,v 0,d1 0,2,v 0,6,d1/v 0,s5 0,s5 "
    "0,8,d1/v 0,s6 0,1a,d1/v 0,d-3d 0,6,d1/v 0,d-7g 0,v 0,d5u 0,4,d1/v 0,d5q 0,d1 0,v 0,2,d5p 0,d1 0,2,v "
    "0,d27 0,d5m 0,d5n 0,d1 0,v 0,d5p 0,d5r 0,v 0,d5v 0,d5t 0,d1 0,3,v 0,d5v 0,d5x 0,v 0,d5y 0,6,d1/v "
    "0,d62 0,d1 0,v 0,d62 0,2,v 0,d1 0,v 0,d62 0,d1 0,v 0,2,d61 0,4,d1/v 0,d63 0,d1 0,3,v 0,d1 0,7,v "
    "0,s7 0,s7 0,s7 0,s8 0,s8 0,s8 0,s9 0,s9 0,s9 0,f,d1/v 0,2,v 0,h,d1/v 0,2,v 0,sa 0,sa 0,sa 0,d1 0,v "
    "0,d-2p 0,d-1k 0,14,d1/v 0,d-3m 0,i,v/d1 0,7,v 0,d8bv 0,d1 0,v 0,d-4j 0,d8bs 0,2,v 0,d1 0,v 0,d-5f "
    "0,d1x 0,d1z 0,9,d1/v 0,2p,v 0,d-g8 0,d-23 0,d-g8 0,d-g1 0,d-1n 0,d-1m 0,d-1h 0,d-g0 0,d-fz 0,v,v "
    "6,2,v 0,d-3h 0,d-hh 0,d-hb 0,d-h7 0,d-27 0,r,v 0,1s,k 0,2,d-1s 0,k 0,d-1c 0,sb 0,d38 0,9,k 0,i "
    "0,w,k 0,4,d1/v 0,d-57 0,v 0,d1 0,v 3,3,v 0,d-n7 0,d38 6,d12 0,d-k0 0,3,d11 1,d1s 1,2,d1r 0,v 0,h,dw "
    "1,9,dw 0,z,v 0,d8 0,d-u 0,d-p 0,d-d 0,d-6 0,d-9 0,d-f 0,d-m 0,p,v/d1 0,d-1i 0,d-1c 0,d-1b 0,v "
    "0,d-1o 0,d-1s 0,v 0,d1 0,v 0,d-1i 0,d1 0,2,v 0,3,d-3m 0,g,d28 0,w,dw 0,1c,v 0,x,d1/v 0,2,v 0,7,k "
    "0,1i,d1/v 0,df 0,d,d1/v 0,2,v 0,2o,d1/v 1,12,d1c 2,1a,v 0,sc 0,3,v 2,3,v 1,19,k 0,v 0,k 0,v 0,2,k "
    "0,v 0,2,k 0,v 0,k 8,r,v 4,6,v h,a,v 0,b,k 0,v 1,1a,v 0,l,k 0,g,v 0,k 0,4,v 0,sd 0,se 0,sf 0,sg "
    "0,2l,v 0,7,k 1,v 0,6,k 0,2,v 0,2,k 0,v 0,4,k 0,w,v 2,v 0,k 0,u,v 0,r,k 2,2h,v 0,b,k 0,v e,17,v "
    "0,9,k 0,7,v 2,k 0,o,v 0,4,k 0,v 0,9,k 0,v 0,3,k 0,v 0,5,k 2,f,v 1,p,v 0,3,k 2,v 1,b,v 5,w,v 7,1o,v "
    "0,f,k 1,x,k 0,1i,v 0,3,k 0,v 0,i,k 0,v 0,7,k 0,sh 0,si 0,sj 0,sk 0,sl 0,sm 0,sn 0,so 0,2,v 0,2,k "
    "0,t,v 0,3,k 1,8,v 2,2,v 2,m,v 1,7,v 1,v 3,4,v 2,k 0,v 0,7,k 2,2,k 2,3,k 0,v 8,k 4,sp 0,sq 1,sr "
    "0,2,v 0,2,k 2,o,v 0,k 2,3,k 1,6,v 4,2,v 2,m,v 1,7,v 1,v 0,ss 1,v 0,st 1,2,v 2,k 1,5,k 4,2,k 2,3,k "
    "3,k 7,su 0,sv 0,sw 0,v 1,sx 7,a,v 0,2,k 0,3,v 0,k 0,v a,3,k 1,9,v 1,3,v 1,m,v 1,7,v 1,2,v 1,5,v 2,k "
    "0,v 0,8,k 1,3,k 1,3,k 2,v f,2,v 0,2,k 2,c,v 7,v 0,6,k 1,3,k 1,8,v 2,2,v 2,m,v 1,7,v 1,2,v 1,5,v 2,k "
    "0,v 0,7,k 2,2,k 2,3,k 7,3,k 4,sy 0,sz 1,3,v 0,2,k 2,i,v a,k 0,v 1,6,v 3,3,v 1,4,v 3,2,v 1,v 1,2,v "
    "3,2,v 3,3,v 3,c,v 4,5,k 3,3,k 1,4,k 2,v 6,k e,l,v 5,5,k 0,8,v 1,3,v 1,n,v 1,g,v 2,2,v 0,7,k 1,3,k "
    "1,4,k 7,2,k 1,3,v 1,2,v 2,2,v 0,2,k 2,a,v 7,a,v 0,3,k 0,9,v 1,3,v 1,n,v 1,a,v 1,5,v 2,k 0,v 0,7,k "
    "1,3,k 1,4,k 7,2,k 5,3,v 1,2,v 0,2,k 2,a,v 1,3,v c,4,k 0,9,v 1,3,v 1,15,v 0,2,k 0,v 0,7,k 1,3,k "
    "1,4,k 0,2,v 4,3,v 0,k 0,a,v 0,2,k 2,q,v 1,3,k 1,i,v 3,o,v 1,9,v 1,v 2,7,v 3,k 4,6,k 1,k 1,8,k 6,a,v "
    "2,2,k 0,v c,1c,v 0,k 0,v 0,s10 0,7,k 4,8,v 0,8,k 0,d,v 11,2,v 1,v 1,5,v 1,o,v 1,v 1,a,v 0,k 0,v "
    "0,s11 0,9,k 0,v 2,5,v 1,v 1,6,k 0,v 1,a,v 2,s12 0,s13 0,2,v w,c,v 0,d-1 0,b,v 0,2,k 0,r,v 0,5,k/v "
    "0,4,v 0,2,k 0,3,v 0,s14 0,4,v 1,4,v 0,s15 0,4,v 0,s16 0,4,v 0,s17 0,4,v 0,s18 0,c,v 0,s19 0,3,v "
    "4,2,k 0,s1a 0,k 0,s1b 0,s1c 0,s1d 0,s1e 0,s1f 0,7,k 0,s1g 0,3,k 0,v 0,2,k 0,5,v 0,6,k 0,s1h 0,4,k "
    "1,4,k 0,s1i 0,4,k 0,s1j 0,4,k 0,s1k 0,4,k 0,s1l 0,c,k 0,s1m 0,3,k 1,8,v 0,k 0,6,v 1,d,v 11,17,v "
    "0,k,k 0,n,v 0,4,k 0,4,v 0,3,k 0,v 0,3,k 0,2,v 0,7,k 0,3,v 0,4,k 0,d,v 0,c,k 0,v 0,k 0,a,v 0,4,k "
    "0,2,v 0,12,d5ls 1,d5ls 5,d5ls 2,18,v 0,d-w 0,2q,v 0,2,i 0,6g,v 1,4,v 2,7,v 1,v 1,4,v 2,15,v 1,4,v "
    "2,x,v 1,4,v 2,7,v 1,v 1,4,v 2,f,v 1,1l,v 1,4,v 2,1v,v 2,3,k 0,t,v 3,q,v 6,2e,v 2,6,d-8 2,hs,v 1,s,v "
    "3,2h,v 7,i,v 0,3,k 0,v 9,j,v 0,3,k 0,2,v 9,i,v 0,2,k c,d,v 1,3,v 1,2,k c,1g,v 0,2,i 0,u,k 0,9,v 0,k "
    "2,a,v 6,a,v 6,b,v 0,5,i 0,a,v 6,2h,v 7,5,v 0,2,k 0,y,v 0,k 0,v 5,1y,v a,v,v 1,c,k 4,c,k 4,v 3,16,v "
    "2,5,v b,18,v 4,q,v 6,b,v 3,1l,v 0,5,k 2,1j,v 0,a,k 1,t,k 2,k 0,a,v 6,a,v 6,e,v 2,h,k 0,t,v 2,c,v "
    "k,5,k 0,1b,v 0,h,k 0,8,v 1,t,v 0,9,k 0,c,v 0,3,k 0,u,v 0,d,k 0,1k,v 0,e,k 8,14,v 0,k,k 3,f,v 3,1f,v "
    "0,d-4su 0,d-4st 0,d-4sk 0,2,d-4si 0,d-4sj 0,d-4sc 0,d-4ro 0,dr7n 0,d1 0,v 5,17,d-2bk 2,3,d-2bk "
    "0,8,v 8,3,k 0,v 0,l,k 0,4,v 0,k 0,6,v 0,k 0,2,v 0,3,k 0,v 5,18,v 0,d-5or 0,d-5l3 0,d-5os 0,v "
    "0,2,d-5os 0,d-5ed 0,8,d-5os 0,v 0,d-5ot 0,d-5cq 0,d-5ou 0,d-5ot 0,2,d-5os 0,d-5or 0,d-5pe 0,2,d-5bo "
    "0,d-1w 0,d-5ph 0,2,d-5pg 0,d-5bl 0,2,d-5bk 0,d-5pi 0,v 0,d-5pg 0,d-5pf 0,d-5ja 0,d-5pf 0,d-5bz "
    "0,2,d-1q 0,d-5pi 0,2,d-5pf 0,d-1o 0,d-5bf 0,d-5ph 0,d-1j 0,3,d-52j 0,2,d-522 0,d-5q1 0,d-5pt "
    "0,2,d-5pr 0,2,d-52s 0,d-52f 0,2,d-52b 0,d,v 0,d-4zf 0,y,v 0,d-5e1 0,d-5rt 0,d-5e0 0,d-5ny 0,d-5dv "
    "0,d-5ru 0,d-5du 0,d-5dt 0,d-5dq 0,3,d-5do 0,d-18 0,d-5cb 0,d-5do 0,d-11 0,d-5cc 0,d-5dn 0,d-5dp "
    "0,4,d-5do 0,d-5dm 0,2,d-5dd 0,d-5je 0,2,d-5d9 0,d-4c 0,2,d-5da 0,d-5s1 0,3,d-5d8 0,d-553 0,1m,k 0,v "
    "0,5,k 0,45,d1/v 0,5,v 0,s1n 0,d-1m 0,2,v 0,d-5vj 0,2o,v/d1 0,9,v 0,8,d-8 0,6,v 2,6,d-8 2,8,v "
    "0,8,d-8 0,8,v 0,8,d-8 0,6,v 2,6,d-8 2,8,v 1,d-8 1,d-8 1,d-8 1,d-8 0,8,v 0,8,d-8 0,v 0,d-5hh 0,v "
    "0,d-5hi 0,v 0,d-5hj 0,v 0,d-5hk 0,v 0,d-5gt 0,v 0,d-5gu 0,v 0,d-5gv 2,s1o 0,s1p 0,s1q 0,s1r 0,s1s "
    "0,s1t 0,s1u 0,s1v 0,s1o 0,s1p 0,s1q 0,s1r 0,s1s 0,s1t 0,s1u 0,s1v 0,s1w 0,s1x 0,s1y 0,s1z 0,s20 "
    "0,s21 0,s22 0,s23 0,s1w 0,s1x 0,s1y 0,s1z 0,s20 0,s21 0,s22 0,s23 0,s24 0,s25 0,s26 0,s27 0,s28 "
    "0,s29 0,s2a 0,s2b 0,s24 0,s25 0,s26 0,s27 0,s28 0,s29 0,s2a 0,s2b 0,2,v 0,s2c 0,s2d 0,s2e 1,v 0,s2f "
    "0,2,d-8 0,d-22 0,d-5jj 0,s2d 1,d-5j9 3,s2g 0,s2h 0,s2i 1,v 0,s2j 0,d-2e 0,d-5jw 0,d-2e 0,d-5jx "
    "0,s2h 3,3,v 0,d-5kz 2,2,v 0,2,d-8 0,d-2s 0,d-5kc 4,3,v 0,d-5kj 0,4,v 0,2,d-8 0,d-34 0,d-5jy 0,d-7 "
    "2,d-68f 2,s2k 0,s2l 0,s2m 1,v 0,s2n 0,d-3k 0,d-5kd 0,d-3i 0,d-5kd 0,s2l e,i 0,2,v 2,v 0,d-1 0,5,v "
    "1,c,v 3,v 8,3,v 0,s2o 0,s2p 0,v 0,s2q 0,s2r 0,4,v 0,s2s 0,v 1,8,v 3,d,v 0,s2t 0,7,v 1,5,i 5,6,i "
    "0,d-6dc 0,d-6bs 2,6,d-6dc 0,d-6dr 0,dbb 0,d-6db 0,2,d-6dx 0,d-6c1 0,a,d-6ds 0,d-6e7 0,dav 0,d-6dr "
    "0,2,d-6ed 1,d-6cv 0,d-6cs 0,d-6cj 0,d-6cb 0,d-5yz 0,d-6ct 0,4,d-6cr 0,d-6cq 0,2,d-6co 3,8,v 0,s2u "
    "0,p,v e,x,k h,d-6fz 0,s2v 0,v 2,d-624 0,v 0,s2w 0,2,d-6g3 0,d-6g4 0,d-6g5 0,d-6g6 0,d-6aw 0,d-6g7 "
    "0,d-6g8 0,d-6g6 0,d-6g7 0,v 0,d-6g7 0,s2x 0,2,v 0,3,d-6g9 0,d-6ga 0,d-6gb 0,2,v 0,s2y 0,s2z 0,s30 "
    "0,v 0,d-6ga 0,v 0,d-5st 0,v 0,d-6ge 0,v 0,d-6gv 0,d-6di 0,2,d-6h6 0,v 0,d-6h6 0,2,d-6h7 0,ds "
    "0,d-6h2 0,d-6h1 0,4,d-5et 0,d-6hc 0,v 0,s31 0,d-5to 0,d-5u2 0,d-5u3 0,d-5tr 0,d5t 0,4,v 0,d-6ht "
    "0,2,d-6hu 0,2,d-6hr 0,6,v 0,s32 0,s33 0,s34 0,s35 0,s36 0,s37 0,s38 0,s39 0,s3a 0,s3b 0,s3c 0,s3d "
    "0,s3e 0,s3f 0,s3g 0,s3h 0,d-6if 0,s3i 0,s3j 0,s3k 0,d-6i6 0,s3l 0,s3m 0,s3n 0,s3o 0,d-6i9 0,s3p "
    "0,s3q 0,d-6io 0,2,d-6iy 0,d-6iq 0,d-6iv 0,s3i 0,s3j 0,s3k 0,d-6im 0,s3l 0,s3m 0,s3n 0,s3o 0,d-6ip "
    "0,s3p 0,s3q 0,d-6j4 0,2,d-6je 0,d-6j6 0,3,v 0,d1 0,5,v 0,s3r 0,2,v 4,4c,v 0,s3s 0,s3t 0,v 0,s3u "
    "0,s3v 0,6w,v 0,2,d2jj 0,73,v m,b,v l,9,d-75b 0,s3w 0,s3x 0,s3y 0,s3z 0,s40 0,s41 0,s42 0,s43 0,s44 "
    "0,s45 0,s46 0,s47 0,s48 0,s49 0,s4a 0,s4b 0,s4c 0,s4d 0,s4e 0,s4f 0,s4g 0,s4h 0,s4i 0,s4j 0,s4k "
    "0,s4l 0,s4m 0,s4n 0,s4o 0,s4p 0,s4q k,s4r 0,s4s 0,s4t 0,s4u 0,s4v 0,s4w 0,s4x 0,s4y 0,s4z 0,s50 "
    "0,s51 0,s52 0,s53 0,s54 0,s55 0,s56 0,s57 0,s58 0,s59 0,s5a 0,s5b 0,s5c 0,s5d 0,s5e 0,s5f 0,s5g "
    "0,q,d-76d 0,q,d-773 0,d-796 0,10h,v 0,s5h 0,2v,v 1,s5i 0,s5j 0,2t,v 0,s5k 0,47,v 2,3u,v 0,1c,d1c "
    "0,1c,v 0,d1 0,v 0,d-8af 0,d-2xy 0,d-89z 0,2,v 0,6,d1/v 0,d-8bg 0,d-8al 0,d-8bj 0,d-8bi 0,v 0,d1 "
    "0,2,v 0,d1 0,6,v 0,d-8pe 0,d-8p3 0,2,d-8cf 0,2r,d1/v 0,8,v 0,4,d1/v 0,3,k 0,d1 0,v 5,19,v 1,v 5,v "
    "2,1k,v 7,d-e 0,v e,k 0,n,v 9,7,v 1,7,v 1,7,v 1,7,v 1,7,v 1,7,v 1,7,v 1,7,v 1,w,k 0,2m,v y,q,v 1,4,v "
    "0,dc32 0,2b,v 0,dm98 c,d64g 0,d65j 0,d65w 0,d664 0,d66t 0,d680 0,d686 0,d68p 0,d69e 0,d6ra 0,d6sb "
    "0,d6sg 0,d6t2 0,d6tl 0,d6u5 0,d6vl 0,d6w5 0,d6wf 0,d70p 0,d73a 0,d741 0,d745 0,d74y 0,d756 0,d75w "
    "0,d768 0,d76w 0,d78b 0,d78s 0,d79i 0,d7uh 0,d7wg 0,d897 0,d89t 0,d8a0 0,d8aa 0,d8ar 0,d8cu 0,d8q2 "
    "0,d8rd 0,d8uo 0,d8va 0,d8vs 0,d8wd 0,d8xu 0,d8xw 0,d97x 0,d986 0,d98h 0,d98t 0,d9c0 0,d9c7 0,d9cb "
    "0,d9fj 0,d9fs 0,d9g4 0,d9gb 0,d9hz 0,d9if 0,d9iw 0,d9l3 0,da17 0,da2g 0,da30 0,danj 0,dann 0,dapx "
    "0,daqc 0,daqo 0,dar8 0,dasa 0,dase 0,dazs 0,db0f 0,db1a 0,dbth 0,dbva 0,dbvw 0,dbxh 0,dby4 0,dbyc "
    "0,dbyi 0,dbzx 0,dc01 0,dc0w 0,dcuu 0,dd78 0,dd7j 0,dd7n 0,dd7q 0,dd7x 0,dd8e 0,dd8f 0,ddan 0,ddgm "
    "0,ddgq 0,ddq4 0,ddqd 0,ddrq 0,ddrw 0,dds4 0,ddsb 0,ddut 0,dduz 0,de1a 0,de1g 0,de2s 0,de38 0,de4i "
    "0,deb2 0,deb8 0,debo 0,dekq 0,deo7 0,deoc 0,detd 0,devr 0,dex0 0,df7h 0,dfb5 0,dfr2 0,dfrs 0,dftc "
    "0,dfuq 0,dfwl 0,dfwv 0,dfx0 0,dfxw 0,dfzz 0,dg08 0,dg9t 0,dg9z 0,dga7 0,dgaf 0,dgau 0,dgb8 0,dgbb "
    "0,dgdh 0,dgdk 0,dgdp 0,dh4x 0,dh5q 0,dhiq 0,dhj1 0,dhjn 0,dhrh 0,dhrt 0,dhtr 0,dhv0 0,diaq 0,dib4 "
    "0,dibi 0,dicg 0,didg 0,diiy 0,dij9 0,dil3 0,diry 0,diss 0,diyk 0,diz4 0,diz8 0,dj5b 0,djae 0,djdu "
    "0,djdz 0,dje3 0,dk40 0,dk48 0,dk8j 0,dkcs 0,dkcu 0,dke4 0,dkh0 0,dkhc 0,dkhf 0,dkhl 0,dkka 0,dkl7 "
    "0,dklc 0,dklp 0,dkqb 0,dkrp 0,dkrs 0,dkwu 0,dkww 0,dkxe 0,dl4d 0,dl5o 0,dl5u 0,dl7r 0,dl80 0,dl82 "
    "0,dl8b 0,dl94 0,dlk2 0,dlv5 0,dlve 0,dlwf 0,dlx0 0,dlx7 0,dlxg 0,dlxj 0,dlym 0,dlyp 0,dlz5 0,dlz9 "
    "0,dlzl 0,dm0b 0,dm0p 0,dm0w 0,dm2i 0,dm2w 0,dm2z 17,v 0,d-9g4 0,13,v 0,6,k 0,6,v 0,d-10 0,v 0,d6x5 "
    "0,2,d6x7 0,5,v 1,2e,v 2,2,k 2,2,v 0,s5l 0,2n,v 0,s5m 5,17,v 1,2,d-6cx 0,d-689 0,d-6cy 0,2,d-689 "
    "0,3,d-6d0 0,6,d-68a 0,d-6cm 0,3,d-6d7 0,d-6cj 0,a,d-6d8 0,l,d-6b2 0,i 0,2,d-6dt 0,2,d-68w 0,d-68t "
    "0,d-68s 0,d-68o 0,d-68l 0,d-68k 0,d-6du 0,d-68i 0,d-68h 0,2,d-6dw 0,d-6dv 0,2,d-6du 0,d-6dr 0,d-6dq "
    "0,5,d-6dp 0,d-6dn 0,d-6dk 0,d-6db 0,d-6d5 0,d-6d1 0,2,d-68h 0,3,d-6ct 0,2,d-6bn 0,d-6bl 0,2,d-6bd "
    "0,d-6bc 0,d-6b3 0,d-6b1 1,2,v 0,d5m6 0,d5q1 0,d5md 0,d7d2 0,d5mc 0,d5na 0,d5mb 0,ddcp 0,d5of 0,d5mm "
    "0,d5lx 0,d7t8 0,d7f6 0,d5qz 0,1y,v a,g,v 0,s5n 0,s5o 0,s5p 0,s5q 0,s5r 0,s5s 0,s5t 0,s5u 0,s5v "
    "0,s5w 0,s5x 0,s5y 0,s5z 0,s60 0,s61 0,s62 0,s63 0,s64 0,s65 0,s66 0,s67 0,s68 0,s69 0,s6a 0,s6b "
    "0,s6c 0,s6d 0,s6e 0,s6f 0,s6g 0,s6h 1,s6i 0,s6j 0,s6k 0,s6l 0,s6m 0,s6n 0,s6o 0,s6p 0,s6q 0,s6r "
    "0,s6s 0,s6t 0,s6u 0,s6v 0,s6w 0,s6x 0,s6y 0,s6z 0,s70 0,s71 0,s72 0,s73 0,s74 0,s75 0,s76 0,s77 "
    "0,s78 0,s79 0,s7a 0,s7b 0,s7c 0,s7d 0,s7e 0,s7f 0,s7g 0,s7h 0,d6x7 0,d8qf 0,da4h 0,deh4 0,8,v 0,s7i "
    "0,s7j 0,s7k 0,s7l 0,s7m 0,s7n 0,s7o 0,s7p 0,s7q 0,s7r 0,s7s 0,s7t 0,s7u 0,s7v 0,s7w 0,s7x 0,d-6lc "
    "0,2,d-6lb 0,3,d-6la 0,d-6l9 0,2,d-6l8 0,5,d-6l7 0,do0i 0,dox5 0,dpdg 0,dqa3 0,dqqe 0,dr6p 0,ds3c "
    "0,dszz 0,dtga 0,ducx 0,dut8 0,dv9j 0,dvpu 0,dw65 0,s7y 0,s7z 0,dt9u 0,v 0,d5fk 0,d5jf 0,d5fr 0,d76g "
    "0,d5jk 0,d63s 0,d5fh 0,d63o 0,d5hx 0,d6go 0,dada 0,dc80 0,dbe0 0,dae3 0,ditf 0,d780 0,da51 0,dal5 "
    "0,dad3 0,ddyj 0,d6m1 0,dcmc 0,dhsb 0,ddza 0,d6cc 0,de2n 0,dd5p 0,d7o8 0,dij1 0,d619 0,d6he 0,dbih "
    "0,dk11 0,d5m8 0,d647 0,db7k 0,d5eu 0,d5fs 0,d5et 0,d8jj 0,d6kr 0,d6fm 0,d831 0,d81n 0,ddh3 0,d5lg "
    "0,dhsp 0,d6g5 0,d7l8 0,s80 0,s81 0,s82 0,s83 0,s84 0,s85 0,s86 0,s87 0,s88 0,s89 0,s8a 0,s8b 0,s8c "
    "0,s8d 0,s8e 0,s8f 0,s8g 0,s8h 0,s8i 0,s8j 0,s8k 0,s8l 0,s8m 0,s8n 0,s8o 0,s8p 0,s8q 0,s8r 0,s8s "
    "0,s8t 0,s8u 0,d-fi 0,d-fh 0,d-fg 0,d-ff 0,2,d-fe 0,d-fd 0,d-fc 0,d-fb 0,d-fa 0,d-f9 0,d-f8 0,d-f7 "
    "0,d-f6 0,d-f5 0,d-f4 0,d-f3 0,d-f1 0,d-f0 0,d-ez 0,6,d-ey 0,d-ew 0,d-eu 0,d-es 0,d-eq 0,5,d-eo "
    "0,d-en 0,d-em 0,6,d-el 0,4,d-ek 0,s8v 0,s8w 0,s8x 0,s8y 0,s8z 0,s90 0,s91 0,s92 0,s93 0,s94 0,s95 "
    "0,s96 0,s97 0,s98 0,s99 0,s9a 0,s9b 0,s9c 0,s9d 0,s9e 0,s9f 0,s9g 0,s9h 0,s9i 0,s9j 0,s9k 0,s9l "
    "0,s9m 0,s9n 0,s9o 0,s9p 0,s9q 0,s9r 0,s9s 0,s9t 0,s9u 0,s9v 0,s9w 0,s9x 0,s9y 0,s9z 0,sa0 0,sa1 "
    "0,sa2 0,sa3 0,sa4 0,sa5 0,sa6 0,sa7 0,sa8 0,sa9 0,saa 0,sab 0,sac 0,sad 0,sae 0,saf 0,sag 0,sah "
    "0,sai 0,saj 0,sak 0,sal 0,sam 0,san 0,sao 0,sap 0,saq 0,sar 0,sas 0,sat 0,sau 0,sav 0,saw 0,sax "
    "0,say 0,saz 0,sb0 0,sb1 0,sb2 0,sb3 0,sb4 0,sb5 0,sb6 0,sb7 0,sb8 0,sb9 0,sba 0,sbb 0,sbc 0,sbd "
    "0,sbe 0,sbf 0,sbg 0,sbh 0,sbi 0,sbj 0,sbk 0,sbl 0,sbm 0,sbn 0,sbo 0,sbp 0,sbq 0,sbr 0,sbs 0,sbt "
    "0,sbu 0,sbv 0,sbw 0,sbx 0,sby 0,sbz 0,sc0 0,sc1 0,sc2 0,sc3 0,sc4 0,sc5 0,sc6 0,sc7 0,sc8 0,sc9 "
    "0,sca 0,scb 0,scc 0,scd 0,sce 0,scf 0,scg 0,sch 0,sci 0,scj 0,sck 0,scl 0,scm 0,scn 0,sco 0,scp "
    "0,scq 0,scr 0,scs 0,sct 0,scu 0,scv 0,scw 0,scx 0,scy 0,scz 0,sd0 0,sd1 0,sd2 0,sd3 0,sd4 0,sd5 "
    "0,sd6 0,sd7 0,sd8 0,sd9 0,sda 0,sdb 0,sdc 0,sdd 0,sde 0,sdf 0,sdg 0,sdh 0,sdi 0,sdj 0,sdk 0,scg "
    "0,sdl 0,sdm 0,sdn 0,sdo 0,sdp 0,sdq 0,sdr 0,sds 0,sdt 0,sdu 0,sdv 0,sdw 0,sdx 0,sdy 0,sdz 0,sdy "
    "0,se0 0,se1 0,se2 0,se3 0,se4 0,se3 0,se5 0,se6 1,se7 0,se8 0,se9 0,sea 1,seb 0,sec 0,sed 0,see "
    "0,sef 0,seg 0,sda 0,seh 0,sei 0,sej 0,sek 0,sel 0,scm 0,sem 0,sen 0,seo 1,sep 0,seq 0,ser 0,ses "
    "0,set 0,seu 0,sev 0,sew 0,sex 0,sey 0,sez 0,sf0 0,sf1 0,sf2 0,sf3 0,sf4 0,sf5 0,sf6 0,sf7 0,sf8 "
    "0,sf9 0,sfa 0,sfb 0,sfc 0,sfd 0,sfe 0,sff 0,sfg 0,sfh 0,sfi 0,sfj 0,sfk 0,sfl 0,sfm 0,sfn 0,sfo "
    "0,sfp 0,sfq 0,sfr 0,m8d,v 3,1j,v 9,9o,v k,19,d1/v 0,2,v 0,4,k 0,v 0,a,k 0,2,v 0,s,d1/v 0,d-w2a "
    "0,d-w29 0,2,k 0,28,v 0,2,k 0,6,v 8,y,v 0,d,d1/v 0,3,v 0,1q,d1/v 0,d-1 0,8,v 0,4,d1/v 0,d-r9g "
    "0,9,d1/v 0,4,v 0,d1 0,v 0,d-wmg 0,2,v 0,d1 0,v 0,d1 0,3,v 0,k,d1/v 0,d-wn8 0,d-wnj 0,d-wnf 0,d-wn5 "
    "0,d-wn8 0,v 0,d-wlu 0,d-wmi 0,d-wlx 0,dps 0,g,d1/v 0,d-1c 0,d-wn7 0,d-raw 0,4,d1/v 0,d-wo7 0,g,d1/v "
    "0,d-wu9 k,d-x32 0,d-x3j 0,d-x3h 0,d-x37 0,d1 0,2,v 0,d-wy9 0,d-wx2 0,8,v 0,k 0,3,v 0,k 0,4,v 0,k "
    "0,n,v 0,5,k 0,4,v 0,k 3,a,v 6,1k,v 8,2,k 0,1e,v 0,i,k 8,c,v 6,i,k 0,d,v 0,k 0,12,v 0,8,k 0,p,v "
    "0,d,k b,u,v 3,4,k 0,1b,v 0,e,k 0,d,v 1,b,v 4,7,v 0,k 0,p,v 1,15,v 0,e,k 9,3,v 0,k 0,8,v 0,2,k 2,a,v "
    "2,v,v 0,3,k 0,1e,v 0,k 0,v 0,3,k 0,2,v 0,2,k 0,5,v 0,2,k 0,v 0,k 0,v o,g,v 0,5,k 0,5,v 0,2,k a,6,v "
    "2,6,v 2,6,v 9,7,v 1,7,v 1,18,v 0,d-tx 0,d-12 0,d-xdf 0,d-d 0,9,v 0,d-xcs 0,2,v 4,28,d-tzk 0,z,v "
    "0,8,k 0,v 0,2,k 2,a,v 6,8mc,v c,n,v 4,1d,v 6is,d-lh4 0,d-sul 0,d-kzc 0,d-ldn 0,d-rar 0,d-xqr "
    "0,d-wm9 0,d-hnv 0,d-hnw 0,d-vjs 0,d-ke1 0,d-was 0,d-vk4 0,d-tuf 0,d-pt1 0,d-o0a 0,d-moh 0,d-mdz "
    "0,d-m56 0,d-kn8 0,d-s9e 0,d-rne 0,d-qwt 0,d-qbd 0,d-n2z 0,d-khb 0,d-isp 0,d-xp5 0,d-wpz 0,d-s2h "
    "0,d-qo3 0,d-mpe 0,d-hz6 0,d-us1 0,d-r3r 0,d-ms6 0,d-m2o 0,d-tp8 0,d-nke 0,d-mbs 0,d-uhq 0,d-suq "
    "0,d-rls 0,d-qi7 0,d-km6 0,d-xif 0,d-x2v 0,d-wup 0,d-tbg 0,d-s4e 0,d-qoy 0,d-pqk 0,d-nxv 0,d-mr3 "
    "0,d-moq 0,d-l6w 0,d-jd2 0,d-iiy 0,d-i0w 0,d-pf3 0,d-p8d 0,d-of1 0,d-n79 0,d-k6z 0,d-hxd 0,d-lt7 "
    "0,d-voj 0,d-ugv 0,d-oo4 0,d-nuv 0,d-qn8 0,d-pdp 0,d-lfq 0,d-jf6 0,d-voy 0,d-uzt 0,d-sah 0,d-rjn "
    "0,d-rb3 0,d-oio 0,d-obd 0,d-jk6 0,d-ww0 0,d-nuw 0,d-x2w 0,d-x3d 0,d-p4q 0,d-oex 0,d-n6v 0,d-jj8 "
    "0,d-lp6 0,d-tqk 0,d-sbe 0,d-lsv 0,d-xt1 0,d-v3s 0,d-ua6 0,d-qfu 0,d-q2a 0,d-wuk 0,d-pd5 0,d-xie "
    "0,d-ud9 0,d-xui 0,d-rrw 0,d-t81 0,d-ojs 0,d-wq0 0,d-vta 0,d-prg 0,d-n51 0,d-lvp 0,d-rzq 0,d-kw1 "
    "0,d-ru2 0,d-tpx 0,d-nf3 0,d-tlh 0,d-q35 0,d-xqh 0,d-x73 0,d-x4g 0,d-smx 0,d-olw 0,d-nil 0,d-luz "
    "0,d-khb 0,d-wwa 0,d-wn2 0,d-vm6 0,d-uja 0,d-t6m 0,d-r5y 0,d-pcr 0,d-jq1 0,d-isd 0,d-hyp 0,d-hx7 "
    "0,d-wz3 0,d-szp 0,d-s2d 0,d-kyz 0,d-umy 0,d-u0v 0,d-txs 0,d-tfb 0,d-rcf 0,d-qx6 0,d-qa3 0,d-p8r "
    "0,d-of6 0,d-nxk 0,d-l0y 0,d-n1n 0,d-ktz 0,d-k7l 0,d-x39 0,d-wze 0,d-wkh 0,d-r13 0,d-mam 0,d-lx3 "
    "0,d-ul5 0,d-ucu 0,d-tnt 0,d-s1j 0,d-ors 0,d-qia 0,d-xqc 0,d-w4w 0,d-v5v 0,d-usx 0,d-uc0 0,d-qgr "
    "0,d-qbp 0,d-o45 0,d-nze 0,d-kfx 0,d-ji4 0,d-jfv 0,d-ja4 0,d-xm2 0,d-pag 0,d-kjn 0,d-jk0 0,d-u6w "
    "0,d-xtg 0,d-xcx 0,d-v66 0,d-v3y 0,d-t9h 0,d-se5 0,d-quq 0,d-pz3 0,d-n2e 0,d-ksn 0,d-htj 0,d-t31 "
    "0,d-jo8 0,d-x1a 0,d-swd 0,d-st2 0,d-rrd 0,d-rhr 0,d-qf7 0,d-q5w 0,d-pk3 0,d-on3 0,d-j8y 0,d-x9g "
    "0,d-tyc 0,d-jmj 0,d-xih 0,d-uyk 0,d-rn0 0,d-l2l 0,d-uh9 0,d-u51 0,d-ssj 0,d-qj8 0,d-jme 0,d-x4k "
    "0,d-wr3 0,d-v3u 0,d-t71 0,d-syb 0,d-soq 0,d-rum 0,d-qfy 0,d-q2r 0,d-o6l 0,d-mc8 0,d-mbr 0,d-kkd "
    "0,d-jk8 0,d-wx8 0,d-rhu 0,d-wr4 0,d-qvy 0,d-qc7 0,d-mwm 0,d-jm6 0,d-ihn 0,d-i1g 0,d-swt 0,d-roq "
    "0,d-npq 0,d-p4c 0,d-p20 0,d-orr 0,d-qpm 0,d-r4y 0,d-lus 0,d-xtp 0,d-ngo 0,d-x51 0,d-x6h 0,d-uor "
    "0,d-tv3 0,d-oq5 0,d-vb3 0,d-rtz 0,d-t3m 0,d-l3g 0,d-mgs 0,d-jp8 0,d-m7z 0,d-uns 0,d-xcc 0,d-wgd "
    "0,2,v 0,d-vxy 0,v 0,d-t5q 0,2,v 0,d-x87 0,d-qng 0,d-pxp 0,d-pgc 0,d-pff 0,d-pf9 0,d-pe4 0,d-jie "
    "0,d-orj 0,d-o69 0,v 0,d-mxa 0,v 0,d-lyi 0,2,v 0,d-kx9 0,d-krt 0,3,v 0,d-j7f 0,d-j73 0,d-j5w 0,d-i9l "
    "0,d-ksw 0,d-jnc 0,d-xoi 0,d-xfu 0,d-xd1 0,d-x2i 0,d-x1s 0,d-wys 0,d-wih 0,d-wfl 0,d-wcw 0,d-vzt "
    "0,d-vwy 0,d-v6f 0,d-v66 0,d-ucp 0,d-u6u 0,d-u5t 0,d-u32 0,d-tf6 0,d-tb4 0,d-t6a 0,d-ssf 0,d-rta "
    "0,d-ros 0,d-rhh 0,d-r16 0,d-qvy 0,d-qi0 0,d-pmi 0,d-phq 0,d-phg 0,d-phi 0,d-phb 0,d-ph6 0,d-ph0 "
    "0,2,d-pfp 0,d-pas 0,d-p90 0,d-p06 0,d-okj 0,d-ojz 0,d-oig 0,d-oa0 0,d-o5y 0,d-nsf 0,d-nok 0,d-nol "
    "0,d-nbc 0,d-mds 0,d-ma3 0,d-m01 0,d-lyi 0,d-ln5 0,d-llp 0,d-l2o 0,d-kz3 0,d-jnp 0,d-jfu 0,d-je7 "
    "0,d-ueu 0,d1sw2 0,d-nrp 2,d-y16 0,d-xbw 0,d-xe2 0,d-xrn 0,d-xf3 0,d-xdh 0,d-x4f 0,d-x31 0,d-wkb "
    "0,d-wmc 0,d-wkh 0,d-wih 0,d-w0y 0,d-vyi 0,d-vui 0,d-vu3 0,d-vmm 0,d-vh5 0,d-ur4 0,d-uqy 0,d-umz "
    "0,d-ul4 0,d-ucu 0,d-u9l 0,d-ubk 0,d-u7v 0,d-u96 0,d-u55 0,d-u3c 0,d-ts9 0,d-tpu 0,d-tod 0,d-th6 "
    "0,d-t99 0,d-t4r 0,d-t4o 0,d-t32 0,d-s9o 0,d-s7w 0,d-rx2 0,d-rlp 0,d-rm6 0,d-rjs 0,d-rct 0,d-r3i "
    "0,d-pva 0,d-qy1 0,d-quo 0,d-qra 0,d-qi8 0,d-qe4 0,d-qco 0,d-q6f 0,d-q6e 0,d-q1o 0,d-q18 0,d-q0k "
    "0,d-py7 0,d-pyi 0,d-pnj 0,d-pa3 0,d-p2l 0,d-oxf 0,d-or8 0,d-on0 0,d-odv 0,d-o8d 0,d-nkx 0,d-ngl "
    "0,d-mrg 0,d-met 0,d-mcx 0,d-mci 0,d-m4a 0,d-m2q 0,d-m40 0,d-m2j 0,d-m2n 0,d-m35 0,d-m12 0,d-lyu "
    "0,d-lo9 0,d-l8q 0,d-l01 0,d-krv 0,d-klr 0,d-jt6 0,d-jqc 0,d-jn6 0,d-jji 0,d-jij 0,d-ji8 0,d-jgx "
    "0,d-iwr 0,d-i0i 0,d1njv 0,d1njo 0,d1ptw 0,d-11rp 0,d-10vv 0,d-10uz 0,d1vuc 0,d1xx6 0,d24n0 0,d-i39 "
    "0,d-i17 12,sfs 0,sft 0,sfu 0,sfv 0,sfw 0,sfx 0,sfx c,sfy 0,sfz 0,sg0 0,sg1 0,sg2 5,sg3 0,k 0,sg4 "
    "0,d-1cfy 0,d-1cgh 0,2,d-1cgf 0,3,d-1cg9 0,d-1cfz 0,d-1cfy 0,d-1dku 0,sg5 0,sg6 0,sg7 0,sg8 0,sg9 "
    "0,sga 0,sgb 0,sgc 0,sgd 0,sge 0,sgf 0,sgg 0,sgh 1,sgi 0,sgj 0,sgk 0,sgl 0,sgm 1,sgn 1,sgo 0,sgp "
    "1,sgq 0,sgr 1,sgs 0,sgt 0,sgu 0,sgv 0,sgw 0,sgx 0,sgy 0,sgz 0,sh0 0,sh1 0,d-1cdb 0,d-1cdc 0,d-1cd3 "
    "0,d-1cd4 0,d-1cd5 0,d-1cd6 0,d-1cd4 0,d-1cd5 0,4,d-1cd6/d-1cd7 0,d-1cd8 0,d-1cd9 0,d-1cdg 0,d-1cdh "
    "0,d-1cdi 0,d-1cdj 0,d-1cdf 0,d-1cdg 0,d-1cdh 0,d-1cdi 0,d-1cdp 0,d-1cdq 0,d-1cdr 0,d-1cds 0,d-1ccm "
    "0,d-1ccn 0,4,d-1cco/d-1ccp 0,d-1ccq 0,d-1ccr 0,d-1cdq 0,d-1cdr 0,d-1cds 0,d-1cdt 0,d-1cdv 0,d-1cdw "
    "0,d-1cdx 0,d-1cdy 0,d-1cdw 0,d-1cdx 0,d-1cdy 0,2,d-1cdz 0,d-1ce0 0,d-1ce1 0,d-1ce2 0,d-1cdx "
    "0,d-1cdy 0,4,d-1ce0/d-1ce1 0,d-1ce8 0,d-1ce9 0,d-1cdu 0,d-1cdv 0,d-1ce3 0,d-1ce4 0,d-1cdh 0,d-1cdi "
    "0,d-1cdj 0,d-1cdk 0,d-1cdf 0,d-1cdg 0,d-1cdh 0,d-1cdi 0,d-1cdf 0,d-1cdg 0,d-1cdh 0,d-1cdi 0,d-1cdl "
    "0,d-1cdm 0,d-1cdn 0,d-1cdo 0,d-1cdg 0,2,d-1cdh 0,d-1cdi 0,d-1cdj 0,d-1cdk 0,d-1cdg 0,2,d-1cdh "
    "0,d-1cdi 0,d-1cdj 0,d-1cdk 0,d-1cdo 0,d-1cdp 0,d-1cdq 0,d-1cdr 0,d-1cd8 0,2,d-1cd9 0,d-1cda 0,x,v "
    "0,d-1cfa 0,d-1cfb 0,d-1cfc 0,d-1cfd 0,d-1ceo 0,d-1cep 0,4,d-1cer/d-1ces 0,sf 0,d-1cer 0,d-1ces "
    "0,d-1cez 0,d-1cf0 0,d-1cex 0,d-1cey 0,d-1ces 0,d-1cet 0,d-1ceu 0,d-1cev 0,d-1cin 0,d-1cio 0,sh2 "
    "0,sh2 0,sh3 0,sh3 0,sh4 0,sh4 0,sh5 0,sh5 0,sh6 0,sh6 0,sh7 0,sh7 0,sh8 0,sh8 0,sh8 0,sh9 0,sh9 "
    "0,sh9 0,d-1cfk 0,d-1cfl 0,d-1cfm 0,d-1cfn 0,sha 0,shb 0,shc 0,sh9 0,shd 0,she 0,shf 0,shg 0,shh "
    "0,shi 0,shj 0,shk 0,shl 0,shm 0,shn 0,sho 0,shp 0,shq 0,shr 0,shs 0,sht 0,shu 0,shv 0,shw 0,shx "
    "0,shy 0,shz 0,si0 0,si1 0,si2 0,si3 0,si4 0,si5 0,si6 0,si7 0,si8 0,si9 0,sia 0,sib 0,sic 0,sid "
    "0,sie 0,sif 0,sig 0,sih 0,sii 0,sij 0,sik 0,sil 0,sim 0,sin 0,sio 0,sip 0,siq 0,sir 0,sis 0,sit "
    "0,siu 0,siv 0,siw 0,six 0,siy 0,siz 0,sj0 0,sj1 0,sj2 0,sj3 0,sj4 0,sj5 0,sj6 0,sj7 0,sj8 0,sj9 "
    "0,sja 0,sjb 0,sjc 0,sjd 0,sje 0,sjf 0,sjg 0,sjh 0,sji 0,sjj 0,sjk 0,sjl 0,sjm 0,sjn 0,sjo 0,sjp "
    "0,sjq 0,sjr 0,sjs 0,sjt 0,sju 6,sjv 0,sjw 0,shc 0,sjx 0,sh9 0,shd 0,sjy 0,sjz 0,shh 0,sk0 0,shi "
    "0,shj 0,sk1 0,sk2 0,shn 0,sk3 0,sho 0,shp 0,sk4 0,sk5 0,shr 0,sk6 0,shs 0,sht 0,sim 0,sin 0,siq "
    "0,sir 0,sis 0,siw 0,six 0,siy 0,siz 0,sj3 0,sj4 0,sj5 0,sk7 0,sj9 0,sk8 0,sk9 0,sjf 0,ska 0,sjg "
    "0,sjh 0,sju 0,skb 0,skc 0,sjp 0,skd 0,sjq 0,sjr 0,sha 0,shb 0,ske 0,shc 0,skf 0,she 0,shf 0,shg "
    "0,shh 0,skg 0,shk 0,shl 0,shm 0,shn 0,skh 0,shr 0,shu 0,shv 0,shw 0,shx 0,shy 0,si0 0,si1 0,si2 "
    "0,si3 0,si4 0,si5 0,ski 0,si6 0,si7 0,si8 0,si9 0,sia 0,sib 0,sid 0,sie 0,sif 0,sig 0,sih 0,sii "
    "0,sij 0,sik 0,sil 0,sio 0,sip 0,sit 0,siu 0,siv 0,siw 0,six 0,sj0 0,sj1 0,sj2 0,sj3 0,skj 0,sj6 "
    "0,sj7 0,sj8 0,sj9 0,sjc 0,sjd 0,sje 0,sjf 0,skk 0,sji 0,sjj 0,skl 0,sjm 0,sjn 0,sjo 0,sjp 0,skm "
    "0,shc 0,skf 0,shh 0,skg 0,shn 0,skh 0,shr 0,skn 0,si4 0,sko 0,skp 0,skq 0,siw 0,six 0,sj3 0,sjf "
    "0,skk 0,sjp 0,skm 0,skr 0,sks 0,skt 0,sku 0,skv 0,skw 0,skx 0,sky 0,skz 0,sl0 0,sl1 0,sl2 0,sl3 "
    "0,sl4 0,sl5 0,sl6 0,sl7 0,sl8 0,sl9 0,sla 0,slb 0,slc 0,sld 0,sle 0,slf 0,slg 0,skp 0,slh 0,sli "
    "0,slj 0,slk 0,sku 0,skv 0,skw 0,skx 0,sky 0,skz 0,sl0 0,sl1 0,sl2 0,sl3 0,sl4 0,sl5 0,sl6 0,sl7 "
    "0,sl8 0,sl9 0,sla 0,slb 0,slc 0,sld 0,sle 0,slf 0,slg 0,skp 0,slh 0,sli 0,slj 0,slk 0,sle 0,slf "
    "0,slg 0,skp 0,sko 0,skq 0,sic 0,si1 0,si2 0,si3 0,sle 0,slf 0,slg 0,sic 0,sid 0,sll 0,sll 0,i,v "
    "0,slm 0,sln 0,sln 0,slo 0,slp 0,slq 0,slr 0,sls 0,slt 0,slt 0,slu 0,slv 0,slw 0,slx 0,sly 0,slz "
    "0,slz 0,sm0 0,sm1 0,sm1 0,sm2 0,sm2 0,sm3 0,sm4 0,sm4 0,sm5 0,sm6 0,sm6 0,sm7 0,sm7 0,sm8 0,sm9 "
    "0,sm9 0,sma 0,sma 0,smb 0,smc 0,smd 0,sme 0,sme 0,smf 0,smg 0,smh 0,smi 0,smj 0,smj 0,smk 0,sml "
    "0,smm 0,smn 0,smo 0,smp 0,smp 0,smq 0,smq 0,smr 0,smr 0,sms 0,smt 0,smu 0,smv 0,smw 0,smx 0,smy "
    "0,2,v 0,smz 0,sn0 0,sn1 0,sn2 0,sn3 0,sn4 0,sn4 0,sn5 0,sn6 0,sn7 0,sn8 0,sn8 0,sn9 0,sna 0,snb "
    "0,snc 0,snd 0,sne 0,snf 0,sng 0,snh 0,sni 0,snj 0,snk 0,snl 0,snm 0,snn 0,sno 0,snp 0,snq 0,snr "
    "0,sns 0,snt 0,snu 0,smk 0,smm 0,snv 0,snw 0,snx 0,sny 0,snz 0,so0 0,snz 0,snx 0,so1 0,so2 0,so3 "
    "0,so4 0,so5 0,so0 0,smd 0,sm3 0,so6 0,so7 0,8,v w,so8 0,so9 0,soa 0,sob 0,soc 0,sod 0,soe 0,sof "
    "0,sog 0,soh 2,soi 0,3,v 0,g,i 0,d-1e5g 0,d-14pc 2,d-1e55 0,d-1e5w 1,2,d-14ox 7,g,k 1,d-17vh "
    "0,d-17vj 0,d-1e50 0,d-1e51 0,2,d-1e6l 0,d-1e4c 0,d-1e4b 0,2,d-14px 0,2,d-14q3 0,2,d-14qb 0,2,d-14qf "
    "0,4,d-14qd 0,2,v 6,d-1e5q 0,d-1e5r 0,d-1e5s 0,d-1e78 0,d-14r4 2,d-1e6x 2,d-1e7q 0,d-17wk 0,2,d-1e7l "
    "0,d-1e5c 0,d-1e5b 0,2,d-14qx 1,d-1e7u 0,2,d-1e7r 0,d-1e7q 2,d-1e7d 2,d-1e85 7,soj 1,v 3,sok 1,sol "
    "1,som 1,son 1,soo 0,2,d-1d27 0,2,d-1d28 0,2,d-1d29 0,2,d-1d2a 0,2,d-1d2b 0,d-1d2c 0,d-1d2d "
    "0,2,d-1d2e 0,2,d-1d2f 0,d-1d2g 0,d-1d2h 0,2,d-1d2i 0,2,d-1d2j 0,d-1d2k 0,d-1d2l 0,2,d-1d2m 0,d-1d2n "
    "0,d-1d2o 0,2,d-1d2p 0,d-1d2q 0,d-1d2r 0,2,d-1d2s 0,d-1d2t 0,d-1d2u 0,2,d-1d2v 0,d-1d2w 0,d-1d2x "
    "0,2,d-1d2y 0,2,d-1d2z 0,2,d-1d30 0,2,d-1d31 0,2,d-1d32 0,d-1d33 0,d-1d34 0,2,d-1d35 0,d-1d36 "
    "0,d-1d37 0,2,d-1d38 0,d-1d39 0,d-1d3a 0,2,d-1d3b 0,d-1d3c 0,d-1d3d 0,2,d-1d3e 0,d-1d3f 0,d-1d3g "
    "0,2,d-1d3h 0,d-1d3i 0,d-1d3j 0,2,d-1d3k 0,d-1d3l 0,d-1d3m 0,2,d-1d3n 0,d-1d3o 0,d-1d3p 0,d-1d3q "
    "0,d-1d3k 0,d-1d3l 0,d-1d3m 0,2,d-1d3n 0,d-1d3o 0,d-1d3p 0,2,d-1d3q 0,d-1d3r 0,d-1d3s 0,2,d-1d3t "
    "0,d-1d3u 0,d-1d3v 0,2,d-1d3w 0,d-1d3x 0,d-1d3y 0,2,d-1d3z 0,d-1d40 0,d-1d41 0,2,d-1d42 0,d-1d43 "
    "0,d-1d44 0,2,d-1d45 0,2,d-1d46 0,2,d-1d47 0,d-1d48 0,d-1d49 0,d-1d4a 0,sop 0,sop 0,soq 0,soq 0,sor "
    "0,sor 0,sos 0,sos 2,i 1,2,d-1ecg 1,d-1ecg 1,9,d-1ecg 1,a,d-1ecg 1,d-1ecg 1,d-1ecg 3,q,d-1ebk "
    "4,t,d-1ecg 1,2,d-1ecg 0,2,d-168q 0,d-1eer 0,2,d-14ye 0,d-14yr 0,d-14ru 0,d-14s4 0,d-14ue 0,d-14ud "
    "0,d-14uc 0,d-14ub 0,d-14ua 0,d-14sp 0,d-14so 0,d-14sn 0,d-14to 0,d-14s4 0,d-14un 0,d-14um 0,d-14ul "
    "0,d-14uk 0,2,d-14uj 0,d-14ui 0,d-14uh 0,d-14ug 0,d-14uf 0,d-14ue 0,d-14ud 0,d-14uc 0,d-14ub "
    "0,d-14ua 0,d-14u9 0,d-14u8 0,d-14u6 0,d-14u5 0,d-14u4 0,6,d-14u3 0,d-14u1 0,d-14tz 0,d-14tx "
    "0,d-14tv 0,5,d-14tt 0,d-14ts 0,d-14tr 0,6,d-14tq 0,d-14tp 0,d-14tm 0,2,d-14w5 0,i 0,2,d-1b4x "
    "0,d-1b09 0,d-1b4y 0,2,d-1b09 0,3,d-1b50 0,6,d-1b0a 0,d-1b4m 0,3,d-1b57 0,d-1b4j 0,a,d-1b58 "
    "3,6,d-1b35 2,6,d-1b37 2,6,d-1b39 2,3,d-1b3b 3,2,d-1ef2 0,d-1eeu 1,d-1ef2 0,d-1ef4 0,d-183h 1,d-178m "
    "0,4,d-17x5 0,d-174d 0,d-1737 h,c,v 1,q,v 1,j,v 1,2,v 1,f,v 2,e,v y,3f,v 5,3,v 4,19,v 3,2g,v 1,d,v "
    "3,v 1b,19,v 0,k 3m,t,v 3,1d,v f,k 0,r,v 4,10,v 9,u,v 5,12,v 0,5,k 5,u,v 1,11,v 4,e,v 16,14,d14 "
    "0,3a,v 2,a,v 6,10,d14 4,10,v 4,14,v 8,1g,v b,v 0,b,d13 1,f,d13 1,7,d13 1,2,d13 1,b,v 1,f,v 1,7,v "
    "1,2,v 3,1g,v c,8n,v 9,m,v a,8,v o,v 0,2,d-1fht 0,d-1fvh 0,d-1fjf 0,d-1fle 1,d-1fj8 0,d-i76 0,d-1fj8 "
    "0,d-1fja 0,2,d-1flh 0,d-1a7w 0,d-1fli 0,d-1fld 0,d-1fjb 0,d-1fl9 0,d-1flc 0,d-1flf 0,d-1fjt "
    "0,d-1fu6 0,d-1fju 0,d-1flc 0,d-1fkk 0,2,d-1fjj 0,d-1flb 0,d16js 0,d-iz3 0,d-1flc 0,d16jq 0,d-1fki "
    "0,d16jp 0,d-1fvu 0,2,d-1fl9 0,d-1fzo 0,d-1fl8 0,d16jl 0,2,d-1fl7 0,d-1fl6 0,d-1fk3 0,d-1fk6 0,d-i86 "
    "0,d-1fk7 0,d-1fl3 0,d-17b3 1,d-1fkz 0,2,d-1fki 0,d-1fkt 0,3,d-1fqu 0,d16j5 0,d16jo 1x,6,v 2,v "
    "1,18,v 1,2,v 3,v 2,n,v 1,20,v 8,9,v 1c,j,v 1,2,v 5,x,v 3,r,v 5,r,v 12,1k,v 4,k,v 2,1b,v 0,3,k 1,2,k "
    "5,4,k 0,4,v 1,3,v 1,t,v 2,3,k 4,k 0,9,v 7,9,v 7,1s,v w,11,v 0,2,k 4,c,v 9,1i,v 3,t,v 2,r,v 5,q,v "
    "7,4,v c,7,v 28,21,v 1j,1f,d1s d,1f,v 7,16,v 0,4,k 8,a,v 6,g,v 0,m,dw 3,t,v 8,2,v 5s,v,v 1,16,v "
    "1,2,k 0,v 2,2,v g,6,v 8,9,v x,1a,v 8,m,v 0,b,k 0,9,v m,q,v 12,s,v k,n,v 9,3,k 0,1h,v 0,f,k 0,7,v "
    "4,10,v 9,4,k 0,19,v 0,b,k 0,2,v 1,5,v d,p,v 7,a,v 6,3,k 0,10,v 0,e,k 1,f,v 0,2,k 0,v 8,z,v 0,k "
    "0,3,v 9,3,k 0,1c,v 0,e,k 0,8,v 0,4,k 0,v 0,2,k 0,g,v 1,k,v b,i,v 1,p,v 0,c,k 0,6,v 0,k 0,3,v 1q,7,v "
    "1,v 1,4,v 1,f,v 1,b,v 6,1b,v 0,c,k 5,a,v 6,4,k 1,8,v 2,2,v 2,m,v 1,7,v 1,2,v 1,5,v 1,2,k 0,v 0,7,k "
    "2,2,k 2,3,k 2,v 6,k 5,5,v 0,2,k 2,7,k 3,5,k b,a,v 1,v 2,v 1,12,v 1,a,v 1,v 2,v 1,4,v 1,a,v 1,2,v "
    "8,2,v t,1h,v 0,i,k 0,l,v 1,v 0,k 0,3,v u,1c,v 0,k,k 0,4,v 8,a,v 4m,1b,v 0,7,k 2,9,k 0,r,v 0,2,k "
    "y,1c,v 0,h,k 0,4,v b,a,v 6,d,v j,17,v 0,d,k 0,2,v 6,a,v 6,k,v s,r,v 2,f,k 4,n,v 55,18,v 0,f,k 0,v "
    "2s,w,dw 0,1f,v c,8,v 2,v 2,8,v 1,2,v 1,o,v 0,6,k 1,2,k 2,4,k 0,v 0,k 0,v 0,2,k 0,3,v 9,a,v 1y,8,v "
    "2,13,v 0,7,k 2,7,k 0,3,v 0,k r,v 0,a,k 0,14,v 0,7,k 0,v 0,4,k 0,8,v 0,k 8,v 0,b,k 0,1a,v 0,g,k "
    "0,9,v d,21,v 7,a,v 2e,8,v 2g,y,v e,a,v 6,9,v 1,11,v 0,8,k 1,8,k 0,6,v a,t,v 3,w,v 2,m,k 1,e,k "
    "21,7,v 1,2,v 1,12,v 0,6,k 3,k 1,2,k 1,7,k 0,v 0,k 8,a,v 6,6,v 1,2,v 1,w,v 0,5,k 1,2,k 1,5,k 0,v "
    "7,a,v 6,18,v 4,a,v 6u,j,v 0,4,k 0,2,v 7,h,v 1,15,v 3,t,v 2d,v f,1e,v d,pn,v 2u,33,v 1,5,v b,5g,v "
    "218,2r,v d,ts,v g,m,v a,32z,v 5,g7,v 5a1,1m,v 1c6,ft,v 7,v,v 1,a,v 4,29,v 1,a,v 6,u,v 2,5,k 0,v "
    "a,1c,v 0,7,k 0,f,v a,a,v 1,7,v 1,l,v 5,j,v c0,1m,v 5i,w,dw 0,1n,v 5,p,dr 2,p,v 18,23,v 4,k 0,v "
    "0,1j,k 7,4,k 0,d,v 1s,4,v 0,k b,2,k 0,5,v 9,5p2,v 15,w,v 2p,37,v 6pp,4,v 1,7,v 1,2,v 1,83,v f,v "
    "t,3,v 2,v e,4,v 8,b0,v 1s4,2z,v 5,d,v 3,9,v 7,a,v 2,v 0,2,k 0,v 0,4,i 318,5y,v 0,q,d-2iyd "
    "0,a,d-2j0g 0,3,v 3,c4,v 6,n,v f,h,v f,1a,v 2,n,v 9,38,v 1o,6u,v a,13,v 2,1h,v 0,sot 0,sou 0,sov "
    "0,sow 0,sox 0,soy 0,soz 0,5,k 0,3,v 0,6,k 0,8,i 0,8,k 0,2,v 0,7,k 0,u,v 0,4,k 0,d,v 0,sp0 0,sp1 "
    "0,sp2 0,sp3 0,sp4 0,sp5 0,16,v l,1u,v 0,3,k 0,v 3e,k,v c,k,v c,2f,v 9,p,v 3r,q,d-2kdb 0,q,d-2ke1 "
    "0,q,d-2ker 0,7,d-2kfh 1,i,d-2kfh 0,q,d-2kg7 0,q,d-2kgx 0,d-2khn 1,2,d-2khn 2,d-2khn 2,2,d-2khn "
    "2,4,d-2khn 1,8,d-2khn 0,4,d-2kid 1,d-2kid 1,7,d-2kid 1,b,d-2kid 0,q,d-2kj3 0,q,d-2kjt 0,2,d-2kkj "
    "1,4,d-2kkj 2,8,d-2kkj 1,7,d-2kkj 1,q,d-2kl9 0,2,d-2klz 1,4,d-2klz 1,5,d-2klz 1,d-2klz 3,7,d-2klz "
    "1,q,d-2kmp 0,q,d-2knf 0,q,d-2ko5 0,q,d-2kov 0,q,d-2kpl 0,q,d-2kqb 0,q,d-2kr1 0,q,d-2krr 0,q,d-2ksh "
    "0,q,d-2kt7 0,q,d-2ktx 0,q,d-2kun 0,q,d-2kvd 0,d-2kqb 0,d-2kj2 2,h,d-2k8n 0,d-2k8x 0,7,d-2k8n "
    "0,d-2e9m 0,h,d-2k9d 0,d-2k9c 0,7,d-2k9d 0,d-2eah 0,d-2k9z 0,d-2k9x 0,d-2k9w 0,d-2k9l 0,d-2k9r "
    "0,d-2k9t 0,h,d-2ka9 0,d-2kaj 0,7,d-2ka9 0,d-2eb8 0,h,d-2kaz 0,d-2kay 0,7,d-2kaz 0,d-2ec3 0,d-2kbl "
    "0,d-2kbj 0,d-2kbi 0,d-2kb7 0,d-2kbd 0,d-2kbf 0,h,d-2kbv 0,d-2kc5 0,7,d-2kbv 0,d-2ecu 0,h,d-2kcl "
    "0,d-2kck 0,7,d-2kcl 0,d-2edp 0,d-2kd7 0,d-2kd5 0,d-2kd4 0,d-2kct 0,d-2kcz 0,d-2kd1 0,h,d-2kdh "
    "0,d-2kdr 0,7,d-2kdh 0,d-2eeg 0,h,d-2ke7 0,d-2ke6 0,7,d-2ke7 0,d-2efb 0,d-2ket 0,d-2ker 0,d-2keq "
    "0,d-2kef 0,d-2kel 0,d-2ken 0,h,d-2kf3 0,d-2kfd 0,7,d-2kf3 0,d-2eg2 0,h,d-2kft 0,d-2kfs 0,7,d-2kft "
    "0,d-2egx 0,d-2kgf 0,d-2kgd 0,d-2kgc 0,d-2kg1 0,d-2kg7 0,d-2kg9 0,d-2kfh 0,d-2kfi 2,a,d-2l5q "
    "0,a,d-2l60 0,a,d-2l6a 0,a,d-2l6k 0,a,d-2l6u 0,e8,v 0,1j,k 0,4,v 0,1e,k 0,8,v 0,k 0,e,v 0,k 0,7,v "
    "f,5,k 1,f,k uo,v,v 6,6,v 5x,7,k 1,h,k 2,7,k 1,2,k 1,5,k 5,9,d-2m0w 0,3,d-2m0v 0,b,d-2m0u 0,d-2m0s "
    "0,2,d-2m0r 0,d-1pz5 0,d-2lwy 0,d-2m0m 0,d-2m0l 0,d-2lwl 0,d-2ly8 0,d-2lxd 0,9,d-2m1t 0,2,d-2m1s "
    "0,2,d-2m1q 0,d-2m1p 0,6,d-2m1o 0,2,d-2m1n 0,d-2lzq 0,d-2m1e 0,d-2m1g 0,d-2m17 0,d-2lz4 0,d-1q1n "
    "0,d-2lz0 x,v 34,19,v 3,7,k 0,7,v 2,a,v 4,2,v 8w,v,v h,18,v 0,4,k 0,a,v 5,v cw,16,v 5y,17,v 4,v "
    "5c,v,v 1,m,v 8,2,v 68,7,v 1,4,v 1,2,v 1,f,v 1,5h,v 2,9,v 0,7,k 15,y,dy 0,y,v 0,7,k 0,v 4,a,v 4,2,v "
    "lt,1w,v 24,1p,v 5e,2,d-2od5 0,d-2od2 0,d-2od0 1,d-2ocd 0,d-2od0 0,d-2od6 0,d-2ocx 0,d-2ocf "
    "0,4,d-2ocn 0,d-2od7 0,d-2od2 0,d-2ocv 0,d-2od8 0,d-2ocw 0,d-2ode 0,d-2odc 0,2,d-2odn 0,d-2odl "
    "0,d-2odk 0,d-2odf 0,d-2ode 0,d-2odd 0,d-2oby 0,d-2o9v 0,d-2oal 0,d-2oc0 1,d-2oe1 0,d-2ody 1,d-2od9 "
    "2,d-2oe2 1,d-2odb 0,4,d-2odj 0,d-2oe3 0,d-2ody 0,d-2odr 0,d-2oe4 0,d-2ods 1,d-2oe8 0,2,d-2oej "
    "0,d-2oeh 1,d-2oeb 1,d-2oe9 6,d-2oeu 4,d-2oey 1,d-2oe7 1,d-2oef 1,d-2oef 0,d-2oez 0,d-2oeu 1,d-2of0 "
    "0,d-2oeo 1,d-2of4 2,d-2ofd 1,d-2of7 1,d-2of5 1,d-2obn 1,d-2ods 1,d-2oft 0,d-2ofq 1,d-2of1 2,d-2ofu "
    "0,d-2ofl 0,d-2of3 0,d-2ofb 1,2,d-2ofb 0,d-2ofv 0,d-2ofq 0,d-2ofj 0,d-2ofw 0,d-2ofk 1,d-2og0 "
    "0,2,d-2ogb 0,d-2og9 1,d-2og3 0,d-2og2 0,d-2og1 0,d-2oem 1,d-2od9 1,2,d-2ogp 0,d-2ogm 0,d-2ogk "
    "0,2,d-2ofx 0,d-2ogk 0,d-2ogq 0,d-2ogh 0,d-2ofz 1,3,d-2og7 0,d-2ogr 0,d-2ogm 0,d-2ogf 0,d-2ogs "
    "0,d-2ogg 0,d-2ogy 0,d-2ogw 0,2,d-2oh7 0,d-2oh5 0,d-2oh4 0,d-2ogz 0,d-2ogy 0,d-2ogx 5,d-2ohl "
    "0,d-2ohi 0,d-2ohg 1,d-2ogt 0,d-2ohg 0,d-2ohm 0,d-2ohd 0,d-2ogv 1,3,d-2oh3 0,d-2ohn 0,d-2ohi "
    "0,d-2ohb 0,d-2oho 0,d-2ohc 0,d-2ohu 0,d-2ohs 0,2,d-2oi3 0,d-2oi1 0,d-2oi0 0,d-2ohv 0,d-2ohu "
    "0,d-2oht 1g,2,v 7i,18,v 4,2s,v c,f,v 2,f,v 1,f,v 1,11,v b,sp6 0,sp7 0,sp8 0,sp9 0,spa 0,spb 0,spc "
    "0,spd 0,spe 0,spf 0,5,v 0,s4r 0,s4s 0,s4t 0,s4u 0,s4v 0,s4w 0,s4x 0,s4y 0,s4z 0,s50 0,s51 0,s52 "
    "0,s53 0,s54 0,s55 0,s56 0,s57 0,s58 0,s59 0,s5a 0,s5b 0,s5c 0,s5d 0,s5e 0,s5f 0,s5g 0,spg 0,d-2q4o "
    "0,d-2q4a 0,se9 0,sph 0,v 0,q,d-2q4v 0,spi 0,sdy 0,spj 0,spk 0,spl 0,spm 0,q,v 0,spn 0,spo 0,spp "
    "0,z,v 0,spq 0,t,v 1k,q,v 0,spr 0,sps 0,d-2gr1 d,d-26yt 0,d-28ca 0,d-29ty 0,d-2gr0 0,d-2avc 0,d-28sb "
    "0,d-1z5f 0,d-28ry 0,d-2aus 0,d-267t 0,d-241l 0,d-26bm 0,d-2a4v 0,d-27ip 0,d-2aa9 0,d-26b3 0,d-2a6b "
    "0,d-21nj 0,d-239f 0,d-1ym2 0,d-28tw 0,d-29rg 0,d-24gi 0,d-26xe 0,d-26s3 0,d-2azt 0,d-2azl 0,d-1xwh "
    "0,d-27uu 0,d-2ayo 0,d-29tn 0,d-26ug 0,d-1ygw 0,d-26zi 0,d-22ep 0,d-227t 0,d-29t8 0,d-24l1 0,d-2625 "
    "0,d-2627 0,d-239h 0,d-2a4n 0,d-29hg 0,d-1xpq 4,spt 0,spu 0,spv 0,spw 0,spx 0,spy 0,spz 0,sq0 0,sq1 "
    "7,d-27jt 0,d-29uq e,6,v 4a,rd,v 3,h,v 3,d,v 3,62,v 6,c,v 4,v f,c,v 4,1k,v 8,a,v 6,14,v 8,u,v 2,c,v "
    "4,2,v e,9,v 13,9k,v 8,e,v 2,d,v 3,b,v 3,1l,v 1,v 4,g,v 2,c,v 4,a,v 7,43,v 1,2k,v 0,a,d-2sao 0,v "
    "sl,wyo,v w,3dq,v 2,4ge,v 2,5rl,v f,ha,v 1wi,d-3qo3 0,d-3qo9 0,d-3qo1 0,d-1crl 0,d-3qg4 0,d-3qdz "
    "0,d-3qdn 0,d-3qbp 0,d-3q8e 0,d-3q7k 0,d-3q5f 0,d-3q64 0,d-3vqm 0,d-1brn 0,d-3q2p 0,d-3q2j 0,d-3q24 "
    "0,d-3q1m 0,d-1bzq 0,d-3vq2 0,d-3q25 0,d-3q14 0,d-1byj 0,d-3q0w 0,d-3q0k 0,d-3qkt 0,d-3q0e 0,d-3q06 "
    "0,d-k71 0,d-3pyg 0,d-3py3 0,d-3vpc 0,d-3pwl 0,d-3pwb 0,d-3pv4 0,d-3pv0 0,d-3vnz 0,d-3psu 0,d-3pst "
    "0,d-3ps3 0,d-3pri 0,2,d-3pr8 0,d-3pqs 0,d-3ppf 0,d-3pp8 0,d-3pp0 0,d-3poc 0,d-3po3 0,d-3po2 "
    "0,d-3po3 0,d-3po4 0,d-1b0o 0,d-3jyd 0,d-3pm4 0,d-3plk 0,d-1as5 0,d-3pla 0,d-3pl5 0,d-3pkl 0,d-3pge "
    "0,d-3pj9 0,d-3piu 0,d-3phz 0,d-3pge 0,d-3pe3 0,d-3pde 0,d-3pbk 0,d-3pb5 0,d-3pa9 0,d-3paa 0,d-3p9q "
    "0,d-3p99 0,d-3p92 0,d-3p8o 0,d-3oz9 0,d-3p6u 0,d-3oza 0,d-3p4t 0,d-3p3v 0,d-3pzd 0,d-3omb 0,d-3ouc "
    "0,d-3otb 0,d-3osn 0,d-3owa 0,d-3oro 0,d-3orq 0,d-3ooc 0,d-18xh 0,d-3omg 0,d-3omc 0,d-3oly 0,d-3olf "
    "0,d-3ol8 0,d-3ojh 0,d-18l4 0,d-18jb 0,d-3ofq 0,d-3oeg 0,d-3oe5 0,d-3ogd 0,d-3ocg 0,d-3vcp 0,d-3vcc "
    "0,d-3o81 0,d-3o6k 0,d-3o6l 0,d-17z8 0,d-3o2y 0,d-3o2e 0,d-3o20 0,d-3o1p 0,d-17q1 0,d-3o1f 0,d-3o19 "
    "0,d-3ndt 0,d-3o0j 0,d-3v91 0,d-3nyv 0,d-3nyi 0,d-3nw9 0,d-3nxp 0,d-176f 0,d-3nsp 0,d-176f 0,d-3nrk "
    "0,d-3nro 0,d-3nr8 0,2,d-3nog 0,d-3v4k 0,d-3nnr 0,d-3nml 0,d-3nm1 0,d-3nku 0,d-3v3a 0,d-16h2 "
    "0,d-3v2m 0,d-3niz 0,d-3nix 0,d-3niv 0,d-3nic 0,d-gsd 0,d-3ngy 0,d-165c 0,d-165d 0,d-3gk2 0,d-3ng2 "
    "0,d-3ng3 0,d-3v0v 0,d-1333 0,d-try 0,d-3nef 0,d-3ne7 0,d-3v08 0,d-3ncy 0,d-3nbk 0,d-3nbb 0,d-3nae "
    "0,d-3n6n 0,d-3uxz 0,d-3uyu 0,d-3n67 0,d-15g0 0,d-3n4u 0,d-3n1a 0,d-3n17 0,d-3n16 0,d-3n19 0,d-3n00 "
    "0,d-3mzh 0,d-3myi 0,d-3myx 0,d-3myn 0,d-3mxd 0,d-3mwu 0,d-3mwr 0,d-3mw2 0,d-3mvs 0,d-3mtz 0,d-3mro "
    "0,d-3mqq 0,d-3mnb 0,d-14mk 0,d-3mnw 0,d-3mpq 0,d-3mmr 0,d-3mm1 0,d-3mjd 0,d-14gd 0,d-3mhp 0,d-3mkb "
    "0,d-3ml4 0,d-3us4 0,d-3mfu 0,d-3mfa 0,d-3meg 0,d-3mfj 0,d-3uqj 0,d-3m9l 0,d-3m8t 0,d-13nk 0,d-3m5k "
    "0,d-3lxw 0,d-3m2s 0,d-3ulx 0,d-3m0u 0,d-3umg 0,d-3unh 0,d-3q68 0,d-3q66 0,d-3lxw 0,d-3m0p 0,d-3gvd "
    "0,d-3svy 0,d-3lxd 0,d-3lxa 0,d-3lx5 0,d-3lvh 0,d-3lvt 0,d-12xm 0,d-3ul1 0,d-3lr9 0,d-3luj 0,d-3lov "
    "0,d-3lnh 0,d-12t2 0,d-3lna 0,d-3lqe 0,d-3ljm 0,d-3uiy 0,d-3lie 0,d-3lfq 0,d-3lds 0,d-3l8j 0,d-12dl "
    "0,d-3l76 0,d-3ufq 0,d-3l5a 0,d-11zd 0,d-3l3x 0,d-3uec 0,d-3l35 0,d-3l1x 0,2,d-3l17 0,d-11m2 "
    "0,d-17fx 0,d-11j3 0,d-3kx8 0,d-116n 0,d-3ku5 0,d-3kts 0,d-3kwn 0,d-3krt 0,d-3kqq 0,d-3kp6 0,d-3kqp "
    "0,d-3kpm 0,d-3kp8 0,d-3kow 0,d-1148 0,d-3kr7 0,d-3kk9 0,d-3kij 0,d-3u8n 0,d-3kg0 0,d-3kg5 0,d-10sc "
    "0,d-3klx 0,d-3kbl 0,d-10oi 0,d-10n7 0,d-3k98 0,d-3k62 0,d-3k6u 0,d-3k6y 0,d-3u68 0,d-3k5p 0,d-3k4b "
    "0,d-3k4i 0,d-3k31 0,d-1c6u 0,d-3jyv 0,d-103e 0,d-3jwi 0,d-zuc 0,d-3jso 0,d-3jsc 0,d-3jrm 0,d-zdn "
    "0,d-3jqc 0,d-3jps 0,d-z5d 0,d-yz7 0,d-3jji 0,d-3jj2 0,d-3tz2 0,d-3jie 0,d-3tys 0,d-3tyt 0,d-3jdz "
    "0,d-3jdf 0,d-3jcv 0,d-3jcc 0,d-3jag 0,d-3tw8 0,d-3j80 0,d-y67 0,d-3j7c 0,d-y3p 0,d-3j60 0,d-16l6 "
    "0,d-3j1m 0,d-xi2 0,d-xhg 0,d-xdl 0,d-3tqa 0,d-3tpz 0,d-3ivg 0,d-x8u 0,d-x8w 0,d-x7u 0,d-x75 "
    "0,2,d-3iuf 0,d-3iug 0,d-3ita 0,d-3tow 0,d-3irj 0,d-3tol 0,d-3tme 0,d-wmo 0,d-3im8 0,d-3ikj 0,d-3iis "
    "0,d-3tke 0,d-w8c 0,d-3if1 0,d-w56 0,d-w40 0,d-3idj 0,d-3ib0 0,d-3tih 0,d-3i8p 0,d-3i8g 0,d-3i8c "
    "0,d-vkw 0,d-vcm 0,d-vcn 0,d-3i41 0,d-3tcu 0,d-v5i 0,d-3hy4 0,d-3hy2 0,d-3tbx 0,d-uzp 0,d-3hqs "
    "0,d-3t8n 0,d-3hq8 0,d-3hqe 0,d-3hpm 0,d-ued 0,d-3hmx 0,d-3t64 0,d-3hk7 0,d-3hil 0,d-3hgr 0,d-3t4t "
    "0,d-tvu 0,d-tv0 0,d-3t3v 0,d-tr0 0,d-3h8c 0,d-to9 0,d-3h7n 0,d-3h4v 0,d-3h4l 0,d-tcx 0,d-tax "
    "0,d-3h25 0,d-t7a 0,d-3h1r 0,d-134x 0,d-3t0s 0,d-3h00 0,d-3gxs 0,d-3szd 0,d-3gw7 0,d-3oi9 0,d-stc "
    "0,d-ssz 0,d-133q 0,d-133i 0,d-3gqy 0,d-3gqw 0,d-3e27 0,d-3swz 0,d-3gn2 0,d-3gn9 0,d-3gms 0,d-3q3j "
    "0,d-3gma 0,d-3gm9 0,d-3gm0 0,d-3gkw 0,d-s4b 0,d-3gkz 0,d-3gjg 0,d-3ghj 0,d-3gfi 0,d-3gjd 0,d-3gf4 "
    "0,d-3gdz 0,d-3gaw 0,d-3gi5 0,d-3gev 0,d-3geu 0,d-3gef 0,d-rxq 0,d-rp6 0,d-rtd 0,d-3ssc 0,d-3g6v "
    "0,d-3g6u 0,d-3g5w 0,d-qg1 0,d-3g3s 0,d-rcx 0,d-3sr5 0,d-3sr2 0,d-r9b 0,d-r1b 0,d-3sqv 0,d-3fxf "
    "0,d-3fx4 0,d-3fwu 0,d-3fwt 0,d-3fv2 0,d-3fw0 0,d-3fsb 0,d-3ftk 0,d-3fpe 0,d-3fro 0,d-3fpu 0,d-3fp4 "
    "0,d-3so8 0,d-3fmn 0,d-3fls 0,d-3snd 0,d-3fj7 0,d-3fj5 0,d-py6 0,d-3ffz 0,d-3fft 0,d-3slv 0,d-3ff3 "
    "0,d-3w27 0,d-pi5 0,d-pd2 0,d-3si7 0,d-3shz 0,d-3f3j 0,d-3f1f 0,d-3ex3 0,d-3erh 0,d-oq3 0,d-3ep5 "
    "0,d-3eok 0,d-3em3 0,d-3ejk 0,d-o89 0,d-1brp 0,d-3ehb 0,d-3ehr 0,d-3egc 0,d-1blr 0,d-3ea2 0,d-3e7b "
    "0,d-mxa 0,d-mwk 0,d-3dxq 0,d-3dv6 0,d-3dub 0,d-mnr 0,d-3du3 0,d-3dm7 0,2,d-3dht 0,d-3dke 0,d-3d9u "
    "0,d-3d93 0,d-lpv 0,d-3cyr 0,d-3ryy 0,d-3cxl 0,d-lfe 0,d-3rws 0,d-3cq8 0,d-3o02 0,d-3cnm 0,d-koh "
    "0,d-kil 0,d-3rt6 0,d-3rsz 0,d-3cii 0,d-k4x 0,d-3rre 0,d-k13 0,d-3chf 0,d-3chg 0,d-3cgn 0,d-jt7 "
    "0,d-3cbk 0,d-3ro0 0,d-3c9n 0,d-3c66 0,d-3c5g 0,d-3c3t 0,d-3rju 0,d-iqh 0,d-3bw8 0,d-3bnv 0,d-3bin "
    "0,d-3rcv 0,d-3rc1 0,d-3bfs 0,d-hmq 0,d-3rbt 0,d-hl9 0,d-hdx 0,d-hab 0,d-3b6i 0,d-3r9c 0,d-3b4u "
    "0,d-3b4q 0,d-3b4k 0,d-3b4b 0,d-3b45 0,d-3b35 0,d-gm5 15u,3t7,v 5,6ju,v f62u,6o,i "
)
_JS_URL_IDNA_STRINGS: _Final = (
    "1\u20444\x1f1\u20442\x1f3\u20444\x1fi\u0307\x1fij\x1fl\xb7\x1f\u02bcn\x1fd\u017e\x1flj\x1fnj\x1fdz"
    "\x1f\u0308\u0301\x1f\u0565\u0582\x1f\u0627\u0674\x1f\u0648\u0674\x1f\u06c7\u0674\x1f\u064a\u0674\x1f"
    "\u0915\u093c\x1f\u0916\u093c\x1f\u0917\u093c\x1f\u091c\u093c\x1f\u0921\u093c\x1f\u0922\u093c\x1f\u092b"
    "\u093c\x1f\u092f\u093c\x1f\u09a1\u09bc\x1f\u09a2\u09bc\x1f\u09af\u09bc\x1f\u0a32\u0a3c\x1f\u0a38"
    "\u0a3c\x1f\u0a16\u0a3c\x1f\u0a17\u0a3c\x1f\u0a1c\u0a3c\x1f\u0a2b\u0a3c\x1f\u0b21\u0b3c\x1f\u0b22\u0b3c"
    "\x1f\u0e4d\u0e32\x1f\u0ecd\u0eb2\x1f\u0eab\u0e99\x1f\u0eab\u0ea1\x1f\u0f42\u0fb7\x1f\u0f4c\u0fb7\x1f"
    "\u0f51\u0fb7\x1f\u0f56\u0fb7\x1f\u0f5b\u0fb7\x1f\u0f40\u0fb5\x1f\u0f71\u0f72\x1f\u0f71\u0f74\x1f\u0fb2"
    "\u0f80\x1f\u0fb2\u0f71\u0f80\x1f\u0fb3\u0f80\x1f\u0fb3\u0f71\u0f80\x1f\u0f71\u0f80\x1f\u0f92\u0fb7"
    "\x1f\u0f9c\u0fb7\x1f\u0fa1\u0fb7\x1f\u0fa6\u0fb7\x1f\u0fab\u0fb7\x1f\u0f90\u0fb5\x1fa\u02be\x1f\u1f00"
    "\u03b9\x1f\u1f01\u03b9\x1f\u1f02\u03b9\x1f\u1f03\u03b9\x1f\u1f04\u03b9\x1f\u1f05\u03b9\x1f\u1f06"
    "\u03b9\x1f\u1f07\u03b9\x1f\u1f20\u03b9\x1f\u1f21\u03b9\x1f\u1f22\u03b9\x1f\u1f23\u03b9\x1f\u1f24\u03b9"
    "\x1f\u1f25\u03b9\x1f\u1f26\u03b9\x1f\u1f27\u03b9\x1f\u1f60\u03b9\x1f\u1f61\u03b9\x1f\u1f62\u03b9\x1f"
    "\u1f63\u03b9\x1f\u1f64\u03b9\x1f\u1f65\u03b9\x1f\u1f66\u03b9\x1f\u1f67\u03b9\x1f\u1f70\u03b9\x1f\u03b1"
    "\u03b9\x1f\u03ac\u03b9\x1f\u1fb6\u03b9\x1f\u1f74\u03b9\x1f\u03b7\u03b9\x1f\u03ae\u03b9\x1f\u1fc6"
    "\u03b9\x1f\u1f7c\u03b9\x1f\u03c9\u03b9\x1f\u03ce\u03b9\x1f\u1ff6\u03b9\x1f\u2032\u2032\x1f\u2032\u2032"
    "\u2032\x1f\u2035\u2035\x1f\u2035\u2035\u2035\x1f!!\x1f\u2032\u2032\u2032\u2032\x1frs\x1f\xb0c\x1f\xb0f"
    "\x1fno\x1fsm\x1ftel\x1ftm\x1ffax\x1f1\u20447\x1f1\u20449\x1f1\u204410\x1f1\u20443\x1f2\u20443\x1f1"
    "\u20445\x1f2\u20445\x1f3\u20445\x1f4\u20445\x1f1\u20446\x1f5\u20446\x1f1\u20448\x1f3\u20448\x1f5\u20448"
    "\x1f7\u20448\x1f1\u2044\x1fii\x1fiii\x1fiv\x1fvi\x1fvii\x1fviii\x1fix\x1fxi\x1fxii\x1f0\u20443\x1f"
    "\u222b\u222b\x1f\u222b\u222b\u222b\x1f\u222e\u222e\x1f\u222e\u222e\u222e\x1f10\x1f11\x1f12\x1f13\x1f14"
    "\x1f15\x1f16\x1f17\x1f18\x1f19\x1f20\x1f(1)\x1f(2)\x1f(3)\x1f(4)\x1f(5)\x1f(6)\x1f(7)\x1f(8)\x1f(9)"
    "\x1f(10)\x1f(11)\x1f(12)\x1f(13)\x1f(14)\x1f(15)\x1f(16)\x1f(17)\x1f(18)\x1f(19)\x1f(20)\x1f(a)\x1f(b"
    ")\x1f(c)\x1f(d)\x1f(e)\x1f(f)\x1f(g)\x1f(h)\x1f(i)\x1f(j)\x1f(k)\x1f(l)\x1f(m)\x1f(n)\x1f(o)\x1f(p)"
    "\x1f(q)\x1f(r)\x1f(s)\x1f(t)\x1f(u)\x1f(v)\x1f(w)\x1f(x)\x1f(y)\x1f(z)\x1f\u222b\u222b\u222b\u222b"
    "\x1f==\x1f===\x1f\u2add\u0338\x1f\u3088\u308a\x1f\u30b3\u30c8\x1f(\u1100)\x1f(\u1102)\x1f(\u1103)\x1f("
    "\u1105)\x1f(\u1106)\x1f(\u1107)\x1f(\u1109)\x1f(\u110b)\x1f(\u110c)\x1f(\u110e)\x1f(\u110f)\x1f("
    "\u1110)\x1f(\u1111)\x1f(\u1112)\x1f(\uac00)\x1f(\ub098)\x1f(\ub2e4)\x1f(\ub77c)\x1f(\ub9c8)\x1f(\ubc14)"
    "\x1f(\uc0ac)\x1f(\uc544)\x1f(\uc790)\x1f(\ucc28)\x1f(\uce74)\x1f(\ud0c0)\x1f(\ud30c)\x1f(\ud558)\x1f("
    "\uc8fc)\x1f(\uc624\uc804)\x1f(\uc624\ud6c4)\x1f(\u4e00)\x1f(\u4e8c)\x1f(\u4e09)\x1f(\u56db)\x1f("
    "\u4e94)\x1f(\u516d)\x1f(\u4e03)\x1f(\u516b)\x1f(\u4e5d)\x1f(\u5341)\x1f(\u6708)\x1f(\u706b)\x1f(\u6c34)"
    "\x1f(\u6728)\x1f(\u91d1)\x1f(\u571f)\x1f(\u65e5)\x1f(\u682a)\x1f(\u6709)\x1f(\u793e)\x1f(\u540d)\x1f("
    "\u7279)\x1f(\u8ca1)\x1f(\u795d)\x1f(\u52b4)\x1f(\u4ee3)\x1f(\u547c)\x1f(\u5b66)\x1f(\u76e3)\x1f("
    "\u4f01)\x1f(\u8cc7)\x1f(\u5354)\x1f(\u796d)\x1f(\u4f11)\x1f(\u81ea)\x1f(\u81f3)\x1fpte\x1f21\x1f22\x1f23"
    "\x1f24\x1f25\x1f26\x1f27\x1f28\x1f29\x1f30\x1f31\x1f32\x1f33\x1f34\x1f35\x1f\ucc38\uace0\x1f\uc8fc"
    "\uc758\x1f36\x1f37\x1f38\x1f39\x1f40\x1f41\x1f42\x1f43\x1f44\x1f45\x1f46\x1f47\x1f48\x1f49\x1f50\x1f1"
    "\u6708\x1f2\u6708\x1f3\u6708\x1f4\u6708\x1f5\u6708\x1f6\u6708\x1f7\u6708\x1f8\u6708\x1f9\u6708\x1f10"
    "\u6708\x1f11\u6708\x1f12\u6708\x1fhg\x1ferg\x1fev\x1fltd\x1f\u4ee4\u548c\x1f\u30a2\u30d1\u30fc\u30c8"
    "\x1f\u30a2\u30eb\u30d5\u30a1\x1f\u30a2\u30f3\u30da\u30a2\x1f\u30a2\u30fc\u30eb\x1f\u30a4\u30cb\u30f3"
    "\u30b0\x1f\u30a4\u30f3\u30c1\x1f\u30a6\u30a9\u30f3\x1f\u30a8\u30b9\u30af\u30fc\u30c9\x1f\u30a8\u30fc"
    "\u30ab\u30fc\x1f\u30aa\u30f3\u30b9\x1f\u30aa\u30fc\u30e0\x1f\u30ab\u30a4\u30ea\x1f\u30ab\u30e9\u30c3"
    "\u30c8\x1f\u30ab\u30ed\u30ea\u30fc\x1f\u30ac\u30ed\u30f3\x1f\u30ac\u30f3\u30de\x1f\u30ae\u30ac\x1f"
    "\u30ae\u30cb\u30fc\x1f\u30ad\u30e5\u30ea\u30fc\x1f\u30ae\u30eb\u30c0\u30fc\x1f\u30ad\u30ed\x1f\u30ad"
    "\u30ed\u30b0\u30e9\u30e0\x1f\u30ad\u30ed\u30e1\u30fc\u30c8\u30eb\x1f\u30ad\u30ed\u30ef\u30c3\u30c8\x1f"
    "\u30b0\u30e9\u30e0\x1f\u30b0\u30e9\u30e0\u30c8\u30f3\x1f\u30af\u30eb\u30bc\u30a4\u30ed\x1f\u30af\u30ed"
    "\u30fc\u30cd\x1f\u30b1\u30fc\u30b9\x1f\u30b3\u30eb\u30ca\x1f\u30b3\u30fc\u30dd\x1f\u30b5\u30a4\u30af"
    "\u30eb\x1f\u30b5\u30f3\u30c1\u30fc\u30e0\x1f\u30b7\u30ea\u30f3\u30b0\x1f\u30bb\u30f3\u30c1\x1f\u30bb"
    "\u30f3\u30c8\x1f\u30c0\u30fc\u30b9\x1f\u30c7\u30b7\x1f\u30c9\u30eb\x1f\u30c8\u30f3\x1f\u30ca\u30ce"
    "\x1f\u30ce\u30c3\u30c8\x1f\u30cf\u30a4\u30c4\x1f\u30d1\u30fc\u30bb\u30f3\u30c8\x1f\u30d1\u30fc\u30c4"
    "\x1f\u30d0\u30fc\u30ec\u30eb\x1f\u30d4\u30a2\u30b9\u30c8\u30eb\x1f\u30d4\u30af\u30eb\x1f\u30d4\u30b3"
    "\x1f\u30d3\u30eb\x1f\u30d5\u30a1\u30e9\u30c3\u30c9\x1f\u30d5\u30a3\u30fc\u30c8\x1f\u30d6\u30c3\u30b7"
    "\u30a7\u30eb\x1f\u30d5\u30e9\u30f3\x1f\u30d8\u30af\u30bf\u30fc\u30eb\x1f\u30da\u30bd\x1f\u30da\u30cb"
    "\u30d2\x1f\u30d8\u30eb\u30c4\x1f\u30da\u30f3\u30b9\x1f\u30da\u30fc\u30b8\x1f\u30d9\u30fc\u30bf\x1f"
    "\u30dd\u30a4\u30f3\u30c8\x1f\u30dc\u30eb\u30c8\x1f\u30db\u30f3\x1f\u30dd\u30f3\u30c9\x1f\u30db\u30fc"
    "\u30eb\x1f\u30db\u30fc\u30f3\x1f\u30de\u30a4\u30af\u30ed\x1f\u30de\u30a4\u30eb\x1f\u30de\u30c3\u30cf\x1f"
    "\u30de\u30eb\u30af\x1f\u30de\u30f3\u30b7\u30e7\u30f3\x1f\u30df\u30af\u30ed\u30f3\x1f\u30df\u30ea\x1f"
    "\u30df\u30ea\u30d0\u30fc\u30eb\x1f\u30e1\u30ac\x1f\u30e1\u30ac\u30c8\u30f3\x1f\u30e1\u30fc\u30c8"
    "\u30eb\x1f\u30e4\u30fc\u30c9\x1f\u30e4\u30fc\u30eb\x1f\u30e6\u30a2\u30f3\x1f\u30ea\u30c3\u30c8\u30eb\x1f"
    "\u30ea\u30e9\x1f\u30eb\u30d4\u30fc\x1f\u30eb\u30fc\u30d6\u30eb\x1f\u30ec\u30e0\x1f\u30ec\u30f3\u30c8"
    "\u30b2\u30f3\x1f\u30ef\u30c3\u30c8\x1f0\u70b9\x1f1\u70b9\x1f2\u70b9\x1f3\u70b9\x1f4\u70b9\x1f5\u70b9"
    "\x1f6\u70b9\x1f7\u70b9\x1f8\u70b9\x1f9\u70b9\x1f10\u70b9\x1f11\u70b9\x1f12\u70b9\x1f13\u70b9\x1f14"
    "\u70b9\x1f15\u70b9\x1f16\u70b9\x1f17\u70b9\x1f18\u70b9\x1f19\u70b9\x1f20\u70b9\x1f21\u70b9\x1f22\u70b9"
    "\x1f23\u70b9\x1f24\u70b9\x1fhpa\x1fda\x1fau\x1fbar\x1fov\x1fpc\x1fdm\x1fdm2\x1fdm3\x1fiu\x1f\u5e73"
    "\u6210\x1f\u662d\u548c\x1f\u5927\u6b63\x1f\u660e\u6cbb\x1f\u682a\u5f0f\u4f1a\u793e\x1fpa\x1fna\x1f"
    "\u03bca\x1fma\x1fka\x1fkb\x1fmb\x1fgb\x1fcal\x1fkcal\x1fpf\x1fnf\x1f\u03bcf\x1f\u03bcg\x1fmg\x1fkg\x1fhz"
    "\x1fkhz\x1fmhz\x1fghz\x1fthz\x1f\u03bcl\x1fml\x1fdl\x1fkl\x1ffm\x1fnm\x1f\u03bcm\x1fmm\x1fcm\x1fkm"
    "\x1fmm2\x1fcm2\x1fm2\x1fkm2\x1fmm3\x1fcm3\x1fm3\x1fkm3\x1fm\u2215s\x1fm\u2215s2\x1fkpa\x1fmpa\x1fgpa"
    "\x1frad\x1frad\u2215s\x1frad\u2215s2\x1fps\x1fns\x1f\u03bcs\x1fms\x1fpv\x1fnv\x1f\u03bcv\x1fmv\x1fkv"
    "\x1fpw\x1fnw\x1f\u03bcw\x1fmw\x1fkw\x1fk\u03c9\x1fm\u03c9\x1fbq\x1fcc\x1fcd\x1fc\u2215kg\x1fdb\x1fgy"
    "\x1fha\x1fhp\x1fin\x1fkk\x1fkt\x1flm\x1fln\x1flog\x1flx\x1fmil\x1fmol\x1fph\x1fppm\x1fpr\x1fsr\x1fsv"
    "\x1fwb\x1fv\u2215m\x1fa\u2215m\x1f1\u65e5\x1f2\u65e5\x1f3\u65e5\x1f4\u65e5\x1f5\u65e5\x1f6\u65e5\x1f7"
    "\u65e5\x1f8\u65e5\x1f9\u65e5\x1f10\u65e5\x1f11\u65e5\x1f12\u65e5\x1f13\u65e5\x1f14\u65e5\x1f15\u65e5"
    "\x1f16\u65e5\x1f17\u65e5\x1f18\u65e5\x1f19\u65e5\x1f20\u65e5\x1f21\u65e5\x1f22\u65e5\x1f23\u65e5\x1f2"
    "4\u65e5\x1f25\u65e5\x1f26\u65e5\x1f27\u65e5\x1f28\u65e5\x1f29\u65e5\x1f30\u65e5\x1f31\u65e5\x1fgal"
    "\x1fff\x1ffi\x1ffl\x1fffi\x1fffl\x1fst\x1f\u0574\u0576\x1f\u0574\u0565\x1f\u0574\u056b\x1f\u057e\u0576"
    "\x1f\u0574\u056d\x1f\u05d9\u05b4\x1f\u05f2\u05b7\x1f\u05e9\u05c1\x1f\u05e9\u05c2\x1f\u05e9\u05bc"
    "\u05c1\x1f\u05e9\u05bc\u05c2\x1f\u05d0\u05b7\x1f\u05d0\u05b8\x1f\u05d0\u05bc\x1f\u05d1\u05bc\x1f\u05d2"
    "\u05bc\x1f\u05d3\u05bc\x1f\u05d4\u05bc\x1f\u05d5\u05bc\x1f\u05d6\u05bc\x1f\u05d8\u05bc\x1f\u05d9\u05bc"
    "\x1f\u05da\u05bc\x1f\u05db\u05bc\x1f\u05dc\u05bc\x1f\u05de\u05bc\x1f\u05e0\u05bc\x1f\u05e1\u05bc\x1f"
    "\u05e3\u05bc\x1f\u05e4\u05bc\x1f\u05e6\u05bc\x1f\u05e7\u05bc\x1f\u05e8\u05bc\x1f\u05e9\u05bc\x1f"
    "\u05ea\u05bc\x1f\u05d5\u05b9\x1f\u05d1\u05bf\x1f\u05db\u05bf\x1f\u05e4\u05bf\x1f\u05d0\u05dc\x1f\u0626"
    "\u0627\x1f\u0626\u06d5\x1f\u0626\u0648\x1f\u0626\u06c7\x1f\u0626\u06c6\x1f\u0626\u06c8\x1f\u0626\u06d0"
    "\x1f\u0626\u0649\x1f\u0626\u062c\x1f\u0626\u062d\x1f\u0626\u0645\x1f\u0626\u064a\x1f\u0628\u062c\x1f"
    "\u0628\u062d\x1f\u0628\u062e\x1f\u0628\u0645\x1f\u0628\u0649\x1f\u0628\u064a\x1f\u062a\u062c\x1f"
    "\u062a\u062d\x1f\u062a\u062e\x1f\u062a\u0645\x1f\u062a\u0649\x1f\u062a\u064a\x1f\u062b\u062c\x1f\u062b"
    "\u0645\x1f\u062b\u0649\x1f\u062b\u064a\x1f\u062c\u062d\x1f\u062c\u0645\x1f\u062d\u062c\x1f\u062d\u0645"
    "\x1f\u062e\u062c\x1f\u062e\u062d\x1f\u062e\u0645\x1f\u0633\u062c\x1f\u0633\u062d\x1f\u0633\u062e\x1f"
    "\u0633\u0645\x1f\u0635\u062d\x1f\u0635\u0645\x1f\u0636\u062c\x1f\u0636\u062d\x1f\u0636\u062e\x1f"
    "\u0636\u0645\x1f\u0637\u062d\x1f\u0637\u0645\x1f\u0638\u0645\x1f\u0639\u062c\x1f\u0639\u0645\x1f\u063a"
    "\u062c\x1f\u063a\u0645\x1f\u0641\u062c\x1f\u0641\u062d\x1f\u0641\u062e\x1f\u0641\u0645\x1f\u0641\u0649"
    "\x1f\u0641\u064a\x1f\u0642\u062d\x1f\u0642\u0645\x1f\u0642\u0649\x1f\u0642\u064a\x1f\u0643\u0627\x1f"
    "\u0643\u062c\x1f\u0643\u062d\x1f\u0643\u062e\x1f\u0643\u0644\x1f\u0643\u0645\x1f\u0643\u0649\x1f"
    "\u0643\u064a\x1f\u0644\u062c\x1f\u0644\u062d\x1f\u0644\u062e\x1f\u0644\u0645\x1f\u0644\u0649\x1f\u0644"
    "\u064a\x1f\u0645\u062c\x1f\u0645\u062d\x1f\u0645\u062e\x1f\u0645\u0645\x1f\u0645\u0649\x1f\u0645\u064a"
    "\x1f\u0646\u062c\x1f\u0646\u062d\x1f\u0646\u062e\x1f\u0646\u0645\x1f\u0646\u0649\x1f\u0646\u064a\x1f"
    "\u0647\u062c\x1f\u0647\u0645\x1f\u0647\u0649\x1f\u0647\u064a\x1f\u064a\u062c\x1f\u064a\u062d\x1f"
    "\u064a\u062e\x1f\u064a\u0645\x1f\u064a\u0649\x1f\u064a\u064a\x1f\u0630\u0670\x1f\u0631\u0670\x1f\u0649"
    "\u0670\x1f\u0626\u0631\x1f\u0626\u0632\x1f\u0626\u0646\x1f\u0628\u0631\x1f\u0628\u0632\x1f\u0628\u0646"
    "\x1f\u062a\u0631\x1f\u062a\u0632\x1f\u062a\u0646\x1f\u062b\u0631\x1f\u062b\u0632\x1f\u062b\u0646\x1f"
    "\u0645\u0627\x1f\u0646\u0631\x1f\u0646\u0632\x1f\u0646\u0646\x1f\u064a\u0631\x1f\u064a\u0632\x1f"
    "\u064a\u0646\x1f\u0626\u062e\x1f\u0626\u0647\x1f\u0628\u0647\x1f\u062a\u0647\x1f\u0635\u062e\x1f\u0644"
    "\u0647\x1f\u0646\u0647\x1f\u0647\u0670\x1f\u064a\u0647\x1f\u062b\u0647\x1f\u0633\u0647\x1f\u0634\u0645"
    "\x1f\u0634\u0647\x1f\u0640\u064e\u0651\x1f\u0640\u064f\u0651\x1f\u0640\u0650\u0651\x1f\u0637\u0649"
    "\x1f\u0637\u064a\x1f\u0639\u0649\x1f\u0639\u064a\x1f\u063a\u0649\x1f\u063a\u064a\x1f\u0633\u0649\x1f"
    "\u0633\u064a\x1f\u0634\u0649\x1f\u0634\u064a\x1f\u062d\u0649\x1f\u062d\u064a\x1f\u062c\u0649\x1f\u062c"
    "\u064a\x1f\u062e\u0649\x1f\u062e\u064a\x1f\u0635\u0649\x1f\u0635\u064a\x1f\u0636\u0649\x1f\u0636"
    "\u064a\x1f\u0634\u062c\x1f\u0634\u062d\x1f\u0634\u062e\x1f\u0634\u0631\x1f\u0633\u0631\x1f\u0635\u0631"
    "\x1f\u0636\u0631\x1f\u0627\u064b\x1f\u062a\u062c\u0645\x1f\u062a\u062d\u062c\x1f\u062a\u062d\u0645\x1f"
    "\u062a\u062e\u0645\x1f\u062a\u0645\u062c\x1f\u062a\u0645\u062d\x1f\u062a\u0645\u062e\x1f\u062c\u0645"
    "\u062d\x1f\u062d\u0645\u064a\x1f\u062d\u0645\u0649\x1f\u0633\u062d\u062c\x1f\u0633\u062c\u062d\x1f"
    "\u0633\u062c\u0649\x1f\u0633\u0645\u062d\x1f\u0633\u0645\u062c\x1f\u0633\u0645\u0645\x1f\u0635\u062d"
    "\u062d\x1f\u0635\u0645\u0645\x1f\u0634\u062d\u0645\x1f\u0634\u062c\u064a\x1f\u0634\u0645\u062e\x1f"
    "\u0634\u0645\u0645\x1f\u0636\u062d\u0649\x1f\u0636\u062e\u0645\x1f\u0637\u0645\u062d\x1f\u0637\u0645"
    "\u0645\x1f\u0637\u0645\u064a\x1f\u0639\u062c\u0645\x1f\u0639\u0645\u0645\x1f\u0639\u0645\u0649\x1f\u063a"
    "\u0645\u0645\x1f\u063a\u0645\u064a\x1f\u063a\u0645\u0649\x1f\u0641\u062e\u0645\x1f\u0642\u0645\u062d"
    "\x1f\u0642\u0645\u0645\x1f\u0644\u062d\u0645\x1f\u0644\u062d\u064a\x1f\u0644\u062d\u0649\x1f\u0644"
    "\u062c\u062c\x1f\u0644\u062e\u0645\x1f\u0644\u0645\u062d\x1f\u0645\u062d\u062c\x1f\u0645\u062d\u0645"
    "\x1f\u0645\u062d\u064a\x1f\u0645\u062c\u062d\x1f\u0645\u062c\u0645\x1f\u0645\u062e\u062c\x1f\u0645"
    "\u062e\u0645\x1f\u0645\u062c\u062e\x1f\u0647\u0645\u062c\x1f\u0647\u0645\u0645\x1f\u0646\u062d\u0645\x1f"
    "\u0646\u062d\u0649\x1f\u0646\u062c\u0645\x1f\u0646\u062c\u0649\x1f\u0646\u0645\u064a\x1f\u0646\u0645"
    "\u0649\x1f\u064a\u0645\u0645\x1f\u0628\u062e\u064a\x1f\u062a\u062c\u064a\x1f\u062a\u062c\u0649\x1f"
    "\u062a\u062e\u064a\x1f\u062a\u062e\u0649\x1f\u062a\u0645\u064a\x1f\u062a\u0645\u0649\x1f\u062c\u0645"
    "\u064a\x1f\u062c\u062d\u0649\x1f\u062c\u0645\u0649\x1f\u0633\u062e\u0649\x1f\u0635\u062d\u064a\x1f"
    "\u0634\u062d\u064a\x1f\u0636\u062d\u064a\x1f\u0644\u062c\u064a\x1f\u0644\u0645\u064a\x1f\u064a\u062d"
    "\u064a\x1f\u064a\u062c\u064a\x1f\u064a\u0645\u064a\x1f\u0645\u0645\u064a\x1f\u0642\u0645\u064a\x1f\u0646"
    "\u062d\u064a\x1f\u0639\u0645\u064a\x1f\u0643\u0645\u064a\x1f\u0646\u062c\u062d\x1f\u0645\u062e\u064a"
    "\x1f\u0644\u062c\u0645\x1f\u0643\u0645\u0645\x1f\u062c\u062d\u064a\x1f\u062d\u062c\u064a\x1f\u0645"
    "\u062c\u064a\x1f\u0641\u0645\u064a\x1f\u0628\u062d\u064a\x1f\u0633\u062e\u064a\x1f\u0646\u062c\u064a"
    "\x1f\u0635\u0644\u06d2\x1f\u0642\u0644\u06d2\x1f\u0627\u0644\u0644\u0647\x1f\u0627\u0643\u0628\u0631"
    "\x1f\u0645\u062d\u0645\u062f\x1f\u0635\u0644\u0639\u0645\x1f\u0631\u0633\u0648\u0644\x1f\u0639\u0644"
    "\u064a\u0647\x1f\u0648\u0633\u0644\u0645\x1f\u0635\u0644\u0649\x1f\u0631\u06cc\u0627\u0644\x1f\u0640"
    "\u064b\x1f\u0640\u064e\x1f\u0640\u064f\x1f\u0640\u0650\x1f\u0640\u0651\x1f\u0640\u0652\x1f\u0644\u0622"
    "\x1f\u0644\u0623\x1f\u0644\u0625\x1f\u0644\u0627\x1f\U0001d157\U0001d165\x1f\U0001d158\U0001d165\x1f"
    "\U0001d158\U0001d165\U0001d16e\x1f\U0001d158\U0001d165\U0001d16f\x1f\U0001d158\U0001d165\U0001d170"
    "\x1f\U0001d158\U0001d165\U0001d171\x1f\U0001d158\U0001d165\U0001d172\x1f\U0001d1b9\U0001d165\x1f"
    "\U0001d1ba\U0001d165\x1f\U0001d1b9\U0001d165\U0001d16e\x1f\U0001d1ba\U0001d165\U0001d16e\x1f\U0001d1b9"
    "\U0001d165\U0001d16f\x1f\U0001d1ba\U0001d165\U0001d16f\x1f0,\x1f1,\x1f2,\x1f3,\x1f4,\x1f5,\x1f6,\x1f7,"
    "\x1f8,\x1f9,\x1f\u3014s\u3015\x1fwz\x1fhv\x1fsd\x1fss\x1fppv\x1fwc\x1fmc\x1fmd\x1fmr\x1fdj\x1f\u307b"
    "\u304b\x1f\u30b3\u30b3\x1f\u3014\u672c\u3015\x1f\u3014\u4e09\u3015\x1f\u3014\u4e8c\u3015\x1f\u3014"
    "\u5b89\u3015\x1f\u3014\u70b9\u3015\x1f\u3014\u6253\u3015\x1f\u3014\u76d7\u3015\x1f\u3014\u52dd\u3015\x1f"
    "\u3014\u6557\u3015"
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
    """The host tables, decoded once: `[mapped, starts, ends, kinds, bidi starts, bidi ends, groups, viramas, L or
    D, R or D, Ada's class-0 code points, Ada's unpaired pairs, their composites]`. `mapped` holds each code point
    mapped (to a string, empty when ignored); the runs `starts`..`ends` hold the valid ones (kind 1, or 2 when one
    may not lead a label); any other non-ASCII code point fails the URL."""
    if _JS_URL_HOST:
        return _JS_URL_HOST
    strings = _JS_URL_IDNA_STRINGS.split("\x1f")
    mapped, starts, ends, kinds = {}, [], [], []
    start = -1
    for entry in _JS_URL_IDNA.split():
        parts = entry.split(",")
        start += int(parts[0], 36) + 1
        count = int(parts[1], 36) if len(parts) == 3 else 1
        names = parts[-1].split("/")
        for i in range(count if len(names) > 1 else 1):
            name, cp = names[i % len(names)], start + i
            last = cp if len(names) > 1 else start + count - 1
            if name in ("v", "k"):
                if starts and kinds[-1] == (name == "k") + 1 and ends[-1] == cp - 1:
                    ends[-1] = last
                else:
                    starts.append(cp)
                    ends.append(last)
                    kinds.append((name == "k") + 1)
            else:
                for at in range(cp, last + 1):
                    if name == "i":
                        mapped[at] = ""
                    elif name[0] == "d":
                        mapped[at] = chr(at + int(name[1:], 36))
                    else:
                        mapped[at] = strings[int(name[1:], 36)]
        start += count - 1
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
        [mapped, starts, ends, kinds, *bidi, *sets]
        + [frozenset(p[:2] for p in unpaired), frozenset(p[2] for p in unpaired)]
    # one atomic publish
    )
    return _JS_URL_HOST


def _js_url_kind(cp, t):
    """A non-ASCII code point's host kind: its mapping (a string), 1 valid, 2 valid but not first in a label, or
    None (the URL fails)."""
    found = t[0].get(cp)
    if found is not None:
        return found
    at = _js_bisect.bisect_right(t[1], cp) - 1
    return t[3][at] if at >= 0 and cp <= t[2][at] else None


def _js_url_group(cp, t):
    """The bidi group (`_JS_URL_BIDI`): 1 R or AL, 2 AN, 3 EN, 4 ES, CS, ET, ON or BN, 5 NSM, 0 L or other."""
    at = _js_bisect.bisect_right(t[4], cp) - 1
    return t[6][at] if at >= 0 and cp <= t[5][at] else 0


def _js_url_class(cp, t):
    """The canonical combining class Ada's normalization reads (older than the core's for a few marks). Below U+0300
    every class is 0 (Unicode 14 to 17)."""
    return 0 if cp < 0x300 or cp in t[10] else _js_nfc_class(chr(cp))


def _js_url_decomposed(cp, t):
    """Ada's full canonical decomposition of one code point (Hangul syllables included)."""
    if cp < 0xC0 or cp in t[12]:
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
    if key not in t[11]:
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
            if i and ord(label[i - 1]) in t[7]:
                return True
            if i == 0 or i + 1 >= len(label):
                return False
            return any(ord(x) in t[8] for x in label[:i]) and any(ord(x) in t[9] for x in label[i + 1 :])
        if c == "\u200d":
            return i > 0 and ord(label[i - 1]) in t[7]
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

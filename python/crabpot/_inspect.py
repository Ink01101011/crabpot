# crabpot runtime submodule `_inspect`: ported from Node's lib/internal/util/inspect.js (v26.13.0), MIT:
# Copyright Node.js contributors. All rights reserved.
# Copyright Joyent, Inc. and other Node contributors. All rights reserved.
# Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated
# documentation files (the "Software"), to deal in the Software without restriction, including without limitation the
# rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to
# permit persons to whom the Software is furnished to do so, subject to the following conditions: The above copyright
# notice and this permission notice shall be included in all copies or substantial portions of the Software. THE
# SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE
# WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR
# COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR
# OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.

# crabpot runtime submodule `_inspect` (J105-NG1, C12c `console`): Node 26.13's `util.inspect` and `util.format` for

# the values of the subset, ported from Node's `lib/internal/util/inspect.js` (`formatValue`, `formatRaw`,
# `formatList`, `groupArrayElements`, `reduceToSingleString`, `strEscape`, `formatWithOptionsInternal`) with its
# default options (depth 2, breakLength 80, compact 3, maxArrayLength 100, maxStringLength 10000). A value whose text
# the port does not reproduce exactly (a function or class, an Error and its stack, a typed array, a Buffer, the
# global object, a host object, a RegExp in color, an East Asian width ICU measures) is a loud refusal, never a guess.
# Colors are Node's default `inspect.styles`, used when the console's stream would show them (`shouldColorize`).
# The core reaches this file through `_js_insp_format` and `_js_insp_dir` (`_js_console_format`, `_js_console_dir`),
# and a program loads it only when it prints a value that is not a primitive. Every name here is also a name of the
# core (`__all__`).
from .runtime import (  # noqa: F401
    _JS_ERROR_CLASS,
    _JS_ARRAY_PROPS,
    _JS_HOLEY_CLASS,
    _js_helper,
    _JS_MATCH_ARRAY_CLASS,
    _JS_OBJECT_CLASS,
    _JS_UNDEFINED,
    _Final,
    _js_b_sum,
    _js_bisect,
    _js_code_units,
    _js_date_to_iso,
    _js_from_units,
    _js_get,
    _js_int_to_radix,
    _js_is_hole,
    _js_json_stringify,
    _js_m_normalize,
    _js_math,
    _js_module_getattr,
    _js_num_str,
    _js_object_keys,
    _js_own_callable,
    _js_own_keys,
    _js_parse_float,
    _js_parse_int,
    _js_re,
    _js_str,
    _js_typeof,
    _js_symbol_text,
    _js_to_number,
    _js_to_primitive,
    _mypyc_attr,
    _JsBigInt,
    _JsMap,
    _JsNullProto,
    _JsObj,
    _JS_OBJECT_PROTOTYPE,
    _JsRegExp,
    _JsSet,
    _JsSymbol,
    _JsTimeBase,
    _JsWeakMap,
    _JsWeakSet,
)

__all__ = [
    "_JS_INSP_META",
    "_JS_INSP_STYLES",
    "_JS_INSP_ANSI",
    "_JS_INSP_KEY",
    "_JsInspCtx",
    "_js_insp_outside",
    "_js_insp_style",
    "_js_insp_plain",
    "_js_insp_prim",
    "_js_insp_len",
    "_js_insp_quote",
    "_js_insp_string",
    "_JS_INSP_REGEXP_PALETTE",
    "_js_insp_regexp_colors",
    "_js_insp_number",
    "_js_insp_value",
    "_js_insp_as_dict",
    "_js_insp_side_object",
    "_js_insp_raw",
    "_js_insp_array",
    "_js_insp_holes",
    "_js_insp_more",
    "_js_insp_property",
    "_js_insp_side_property",
    "_js_insp_key",
    "_JS_INSP_WIDTHS",
    "_js_insp_width",
    "_js_insp_group",
    "_js_insp_below",
    "_js_insp_reduce",
    "_js_insp_builtin_to_string",
    "_js_insp_circular",
    "_js_insp_format",
    "_js_insp_thrown",
    "_js_insp_dir",
]

# Node's `meta`: how `strEscape` writes a code unit below 0xA0 it escapes.
_JS_INSP_META: _Final = {
    **{code: f"\\x{code:02X}" for code in [*range(0x20), *range(0x7F, 0xA0)]},
    8: "\\b",
    9: "\\t",
    10: "\\n",
    12: "\\f",
    13: "\\r",
    39: "\\'",
    92: "\\\\",
}
# Node's default `inspect.styles` (`regexp` is a highlighter: refused in color), as SGR codes.
_JS_INSP_STYLES: _Final = {
    "special": ("\x1b[36m", "\x1b[39m"),
    "number": ("\x1b[33m", "\x1b[39m"),
    "bigint": ("\x1b[33m", "\x1b[39m"),
    "boolean": ("\x1b[33m", "\x1b[39m"),
    "undefined": ("\x1b[90m", "\x1b[39m"),
    "null": ("\x1b[1m", "\x1b[22m"),
    "string": ("\x1b[32m", "\x1b[39m"),
    "symbol": ("\x1b[32m", "\x1b[39m"),
    "date": ("\x1b[35m", "\x1b[39m"),
}
# `removeColors`: the codes this file writes (a string's own ESC is printed escaped, `\x1B`).
_JS_INSP_ANSI: _Final = _js_re.compile("\x1b\\[[0-9]+m")
# `keyStrRegExp`: a key printed without quotes.
_JS_INSP_KEY: _Final = _js_re.compile(r"[a-zA-Z_][a-zA-Z_0-9]*\Z")


@_mypyc_attr(native_class=False)
class _JsInspCtx:
    """`inspect`'s `ctx`: the options and the state of one call."""

    __slots__ = (
        "seen", "circular", "indent", "current", "depth", "breaks", "compact", "max_array", "max_string", "colors"
    )

    def __init__(self, colors=False):
        self.colors = colors
        self.seen = []
        self.circular = []
        self.indent = 0
        self.current = 0
        self.depth = 2
        self.breaks = 80
        self.compact = 3
        self.max_array = 100
        self.max_string = 10000


def _js_insp_outside(what):
    return TypeError(f"crabpot: printing {what} (util.inspect) is outside the subset")


def _js_insp_style(ctx, text, kind):
    """`ctx.stylize(text, kind)`."""
    if ctx.colors:
        start, end = _JS_INSP_STYLES[kind]
        return start + text + end
    return text


def _js_insp_plain(ctx, text):
    """`removeColors` when the call prints in color."""
    return _JS_INSP_ANSI.sub("", text) if ctx.colors else text


def _js_insp_prim(ctx, value):
    """`formatPrimitive` (and `null`) of a primitive other than a string, styled; None for anything else."""
    if value is None:
        return _js_insp_style(ctx, "null", "null")
    if value is _JS_UNDEFINED:
        return _js_insp_style(ctx, "undefined", "undefined")
    kind = type(value)
    if kind is bool:
        return _js_insp_style(ctx, "true" if value else "false", "boolean")
    if kind is int or kind is float:
        return _js_insp_style(ctx, _js_insp_number(value), "number")
    if kind is _JsBigInt:
        return _js_insp_style(ctx, _js_int_to_radix(value.value, 10) + "n", "bigint")
    if kind is _JsSymbol:
        return _js_insp_style(ctx, _js_symbol_text(value), "symbol")
    return None


def _js_insp_len(text):
    """`text.length`: UTF-16 code units."""
    return len(text) if text.isascii() else len(_js_code_units(text))


def _js_insp_quote(text):
    """`strEscape`: quoted with `'`, or `"` when it holds a `'` and no `"`, or a backtick when it holds both and no
    backtick or `${`; controls, C1 controls, the backslash, the chosen quote if `'` and a lone surrogate escaped."""
    quote = "'"
    if "'" in text:
        if '"' not in text:
            quote = '"'
        elif "`" not in text and "${" not in text:
            quote = "`"
    out = []
    for char in text:
        code = ord(char)
        if code < 32 or 0x7F <= code < 0xA0 or code == 92 or (code == 39 and quote == "'"):
            out.append(_JS_INSP_META[code])
        elif 0xD800 <= code <= 0xDFFF:
            out.append(f"\\u{code:x}")
        else:
            out.append(char)
    return quote + "".join(out) + quote


def _js_insp_string(ctx, value):
    """`formatPrimitive` of a string: at most `maxStringLength` code units; one longer than 16 that does not fit the
    line is split after each line feed into `'...' +` lines."""
    trailer = ""
    length = _js_insp_len(value)
    if length > ctx.max_string:
        # `value.slice(0, maxStringLength)`: ToIntegerOrInfinity of the end, a negative one counted from the end
        # (J105-NGX M2: a fraction or -Infinity is a valid option, not a Python slice bound).
        remaining = length - ctx.max_string
        end = ctx.max_string
        end = -_js_math.inf if end == -_js_math.inf else int(end)
        end = max(length + end, 0) if end < 0 else min(end, length)
        value = _js_from_units(_js_code_units(value)[:end])
        trailer = f"... {_js_num_str(remaining)} more character{'s' if remaining > 1 else ''}"
        length = end
    if length > 16 and length > ctx.breaks - ctx.indent - 4:
        pieces = _js_re.split("(?<=\n)", value)
        if len(pieces) > 1 and pieces[-1] == "":
            pieces.pop()
        joiner = " +\n" + " " * (ctx.indent + 2)
        return joiner.join(_js_insp_style(ctx, _js_insp_quote(piece), "string") for piece in pieces) + trailer
    return _js_insp_style(ctx, _js_insp_quote(value), "string") + trailer


# Node's `inspect.styles.regexp.colors` (green, red, yellow, cyan, magenta), each `[open, close]`.
_JS_INSP_REGEXP_PALETTE: _Final = (
    ("\x1b[32m", "\x1b[39m"),
    ("\x1b[31m", "\x1b[39m"),
    ("\x1b[33m", "\x1b[39m"),
    ("\x1b[36m", "\x1b[39m"),
    ("\x1b[35m", "\x1b[39m"),
)


def _js_insp_regexp_colors(text):
    """J105-NGX (NGR L6): Node's `highlightRegExp` (lib/internal/util/inspect.js, v26.13.0), a tolerant single pass
    over `/pattern/flags` in UTF-16 code units: groups, assertions, classes, escapes, quantifiers and alternation
    colored by nesting depth from the palette (JS's `depth % 5`: a negative depth takes the first color)."""
    r = _js_code_units(text)
    n = len(r)
    out = []
    # i, depth
    st = [0, 0]

    def write(piece):
        depth = st[1]
        idx = depth % 5 if depth >= 0 else -((-depth) % 5)
        color = _JS_INSP_REGEXP_PALETTE[idx] if idx >= 0 else _JS_INSP_REGEXP_PALETTE[0]
        out.append(color[0] + piece + color[1])

    def write_depth(piece, inc_depth, inc_i):
        st[1] += inc_depth
        write(piece)
        st[1] -= inc_depth
        st[0] += inc_i

    def write_group(start, end, decrease=1):
        seq = ""
        st[0] += 1
        while st[0] < n and r[st[0]] != end:
            seq += r[st[0]]
            st[0] += 1
        if st[0] < n:
            st[1] -= decrease
            write(start)
            write_depth(seq, 1, 1)
            write(end)
            st[1] += decrease
        else:
            write_depth(start, 1, -len(seq))

    write("/")
    st[1] += 1
    st[0] = 1
    in_class = False
    while st[0] < n:
        i = st[0]
        ch = r[i]
        if in_class:
            if ch == "\\":
                seq = "\\"
                st[0] += 1
                if st[0] < n:
                    seq += r[st[0]]
                    st[0] += 1
                    nxt = seq[1]
                    if nxt == "u" and st[0] < n and r[st[0]] == "{":
                        write_group(seq + "{", "}", 0)
                        continue
                    elif (nxt == "p" or nxt == "P") and st[0] < n and r[st[0]] == "{":
                        write_group(seq + "{", "}", 0)
                        continue
                    elif nxt == "x":
                        seq += r[st[0] : st[0] + 2]
                        st[0] += 2
                write(seq)
            elif ch == "]":
                st[1] -= 1
                write("]")
                st[0] += 1
                in_class = False
            elif ch == "-" and r[i - 1] != "[" and i + 1 < n and r[i + 1] != "]":
                write_depth("-", 1, 1)
            else:
                write(ch)
                st[0] += 1
        elif ch == "[":
            write("[")
            st[1] += 1
            st[0] += 1
            in_class = True
        elif ch == "(":
            write("(")
            st[1] += 1
            st[0] += 1
            if st[0] < n and r[st[0]] == "?":
                st[0] += 1
                a = r[st[0]] if st[0] < n else ""
                if a == ":" or a == "=" or a == "!":
                    write_depth("?" + a, -1, 1)
                else:
                    b = r[st[0] + 1] if st[0] + 1 < n else ""
                    if a == "<" and (b == "=" or b == "!"):
                        write_depth("?<" + b, -1, 2)
                    elif a == "<":
                        st[0] += 1
                        start = st[0]
                        while st[0] < n and r[st[0]] != ">":
                            st[0] += 1
                        name = r[start : st[0]]
                        if st[0] < n and r[st[0]] == ">":
                            st[1] -= 1
                            write("?<")
                            write_depth(name, 1, 0)
                            write(">")
                            st[1] += 1
                            st[0] += 1
                        else:
                            write_depth("?<", -1, 0)
                            write(name)
                    else:
                        write("?")
        elif ch == ")":
            st[1] -= 1
            write(")")
            st[0] += 1
        elif ch == "\\":
            seq = "\\"
            st[0] += 1
            if st[0] < n:
                seq += r[st[0]]
                st[0] += 1
                nxt = seq[1]
                if st[0] < n:
                    if nxt == "u" and r[st[0]] == "{":
                        write_group(seq + "{", "}", 0)
                        continue
                    elif nxt == "x":
                        seq += r[st[0] : st[0] + 2]
                        st[0] += 2
                    elif "0" <= nxt <= "9":
                        while st[0] < n and "0" <= r[st[0]] <= "9":
                            seq += r[st[0]]
                            st[0] += 1
                    elif nxt == "k" and r[st[0]] == "<":
                        write_group(seq + "<", ">")
                        continue
                    elif (nxt == "p" or nxt == "P") and r[st[0]] == "{":
                        write_group(seq + "{", "}", 0)
                        continue
            write_depth(seq, 1, 0)
        elif ch in "|+*?,^$":
            write_depth(ch, 3, 1)
        elif ch == "{":
            st[0] += 1
            digits = ""
            while st[0] < n and "0" <= r[st[0]] <= "9":
                digits += r[st[0]]
                st[0] += 1
            if digits:
                write("{")
                st[1] += 1
                write_depth(digits, 1, 0)
            if st[0] < n:
                if r[st[0]] == ",":
                    if not digits:
                        write("{")
                        st[1] += 1
                    write(",")
                    st[0] += 1
                elif not digits:
                    st[1] += 1
                    write("{")
                    st[1] -= 1
                    continue
            digits2 = ""
            while st[0] < n and "0" <= r[st[0]] <= "9":
                digits2 += r[st[0]]
                st[0] += 1
            if digits2:
                write_depth(digits2, 1, 0)
            if st[0] < n and r[st[0]] == "}":
                st[1] -= 1
                write("}")
                st[0] += 1
            if st[0] < n and r[st[0]] == "?":
                write_depth("?", 3, 1)
        elif ch == ".":
            write_depth(ch, 2, 1)
        elif ch == "/":
            break
        else:
            write_depth(ch, 1, 1)
    write_depth("/", -1, 1)
    if st[0] < n:
        write(r[st[0] :])
    return _js_from_units("".join(out))


def _js_insp_number(value):
    """`formatNumber`: `-0` as `-0`, else `String(value)`."""
    if value == 0 and _js_math.copysign(1.0, value) < 0:
        return "-0"
    return _js_num_str(value)


def _js_insp_value(ctx, value, recurse):
    """`formatValue`."""
    if type(value) is str:
        return _js_insp_string(ctx, value)
    text = _js_insp_prim(ctx, value)
    if text is not None:
        return text
    if getattr(type(value), "_js_record", False):
        # J105-NGX: `process.versions` / `process.release` (`_node`'s `_JsNodeRecord`) print as the plain object
        # of their properties.
        value = value._js_data
    for seen in ctx.seen:
        if seen is value:
            for known, number in ctx.circular:
                if known is value:
                    break
            else:
                number = len(ctx.circular) + 1
                ctx.circular.append((value, number))
            return _js_insp_style(ctx, f"[Circular *{number}]", "special")
    return _js_insp_raw(ctx, value, recurse)


def _js_insp_as_dict(value):
    """J105-G1C: a promoted plain object (rule P, `_JsObj`) with no side record and its first prototype: exactly a
    dict (docs/compiler/object-model.md 2.2), printed as one. Any other `_JsObj` keeps the loud stop."""
    return type(value) is _JsObj and value._js_side is None and value._js_proto is _JS_OBJECT_PROTOTYPE


def _js_insp_side_object(value):
    """J105-G1CY (G1CR M2): a promoted plain object (rule P, `_JsObj`) with its first prototype and a side record
    (frozen, sealed, not extensible, or a property defined non-enumerable, read-only or as an accessor). Node prints
    it as any plain object: its enumerable own string keys in `Object.keys` order, an accessor as `[Getter]`,
    `[Setter]` or `[Getter/Setter]` (`formatProperty`, `getters` off); a non-enumerable property is not shown. An
    enumerable symbol key keeps the loud stop (`_js_insp_raw`)."""
    return type(value) is _JsObj and value._js_side is not None and value._js_proto is _JS_OBJECT_PROTOTYPE


def _js_insp_raw(ctx, value, recurse):
    """`formatRaw` for the values of the subset."""
    base = ""
    keys = []
    array = False
    kind = None
    if isinstance(value, list):
        if type(value) is _JS_MATCH_ARRAY_CLASS:
            keys = ["index", "input", "groups"]
            if getattr(value, "indices", _JS_UNDEFINED) is not _JS_UNDEFINED:
                keys.append("indices")
        elif _JS_ARRAY_PROPS:
            keys = list(_js_helper("_js_xp_props")(value))
        if not value and not keys:
            return "[]"
        open_, close = "[", "]"
        style = "Array "
        array = True
        kind = "array"
    elif type(value) is _JsSet or type(value) is _JsMap:
        name = "Set" if type(value) is _JsSet else "Map"
        size = len(value)
        if size == 0:
            return f"{name}({size}) {{}}"
        open_, close = f"{name}({size}) {{", "}"
        style = f"{name} "
        kind = name
    elif type(value) is dict or _js_insp_as_dict(value):
        keys = _js_own_keys(value)
        if not keys:
            return "{}"
        open_, close = "{", "}"
        style = "Object "
        kind = "object"
    elif _js_insp_side_object(value):
        props = value._js_side.props
        keys = _js_object_keys(value)
        keys = keys + [k for k in value._js_side.order if type(k) is _JsSymbol and k in props and props[k].enumerable]
        if not keys:
            return "{}"
        open_, close = "{", "}"
        style = "Object "
        kind = "side"
    elif type(value) is _JsNullProto:
        keys = _js_own_keys(value)
        style = "[Object: null prototype] "
        if not keys:
            return style + "{}"
        open_, close = style + "{", "}"
        kind = "object"
    elif isinstance(value, _JS_OBJECT_CLASS) and not isinstance(value, BaseException):
        name = type(value)._js_name
        keys = _js_object_keys(value)
        if name == "Object":
            if not keys:
                return "{}"
            open_ = "{"
        else:
            if not keys:
                return f"{name} {{}}"
            open_ = f"{name} {{"
        close = "}"
        style = f"{name} "
        kind = "object"
    elif type(value) is _JsRegExp:
        _js_module_getattr("_js_regexp_bare")(value, "inspect")
        text = _js_module_getattr("_js_regexp_to_string")(value)
        return _js_insp_regexp_colors(text) if ctx.colors else text
    elif isinstance(value, _JsTimeBase) and type(value).__name__ == "_JsDate":
        time = value._js_time()
        return _js_insp_style(ctx, "Invalid Date" if time != time else _js_date_to_iso(time), "date")
    elif type(value) is _JsWeakSet or type(value) is _JsWeakMap:
        name = "WeakSet" if type(value) is _JsWeakSet else "WeakMap"
        open_, close = f"{name} {{", "}"
        style = f"{name} "
        kind = "weak"
    else:
        if isinstance(value, _JS_ERROR_CLASS) or isinstance(value, BaseException):
            raise _js_insp_outside("an Error (its stack)")
        if callable(value):
            raise _js_insp_outside("a function or a class")
        raise _js_insp_outside(f"a {type(value).__name__}")
    if ctx.depth is not None and recurse > ctx.depth:
        name = style[:-1]
        return _js_insp_style(ctx, name if name.startswith("[") else f"[{name}]", "special")
    recurse += 1
    ctx.seen.append(value)
    ctx.current = recurse
    if kind == "array":
        output = _js_insp_array(ctx, value, recurse)
    elif kind == "Set" or kind == "Map":
        # `formatSet` / `formatMap`: `maxLength = min(max(0, maxArrayLength), size)` first (J105-NGX B2: a negative
        # or fractional option), then the entries below it.
        size = len(value)
        max_length = min(max(0, ctx.max_array), size)
        output = []
        ctx.indent += 2
        for count, entry in enumerate(value):
            if count >= max_length:
                break
            if kind == "Set":
                output.append(_js_insp_value(ctx, entry, recurse))
            else:
                key, item = entry
                output.append(f"{_js_insp_value(ctx, key, recurse)} => {_js_insp_value(ctx, item, recurse)}")
        if size - max_length > 0:
            output.append(_js_insp_more(size - max_length))
        ctx.indent -= 2
    elif kind == "weak":
        output = [_js_insp_style(ctx, "<items unknown>", "special")]
    else:
        output = []
    for key in keys:
        if kind == "side":
            output.append(_js_insp_side_property(ctx, value._js_side.props.get(key), value, recurse, key))
            continue
        output.append(_js_insp_property(ctx, _js_get(value, key), recurse, key))
    for known, index in ctx.circular:
        if known is value:
            reference = _js_insp_style(ctx, f"<ref *{index}>", "special")
            base = reference if base == "" else f"{reference} {base}"
            break
    ctx.seen.pop()
    return _js_insp_reduce(ctx, output, base, open_, close, array, recurse, value)


def _js_insp_array(ctx, value, recurse):
    """`formatArray`: the first `maxArrayLength` elements; a hole starts `formatSpecialArray`."""
    length = len(value)
    shown = min(max(0, ctx.max_array), length)
    output = []
    holey = type(value) is _JS_HOLEY_CLASS and value._js_holes
    i = 0
    # `shown` may be a fraction (J105-NGX M2): Node's `for (let i = 0; i < len; i++)`
    while i < shown:
        if holey and _js_is_hole(value, i):
            return _js_insp_holes(ctx, value, recurse, shown, output, i)
        ctx.indent += 2
        output.append(_js_insp_value(ctx, value[i], recurse))
        ctx.indent -= 2
        i += 1
    if length > shown:
        output.append(_js_insp_more(length - shown))
    return output


def _js_insp_holes(ctx, value, recurse, max_length, output, i):
    """`formatSpecialArray`: a run of holes is one `<n empty items>` entry."""
    keys = [k for k in range(len(value)) if not _js_is_hole(value, k)]
    index = i
    while i < len(keys) and len(output) < max_length:
        key = keys[i]
        if key != index:
            empty = key - index
            output.append(_js_insp_style(ctx, f"<{empty} empty item{'s' if empty > 1 else ''}>", "undefined"))
            index = key
            if len(output) == max_length:
                break
        ctx.indent += 2
        output.append(_js_insp_value(ctx, value[key], recurse))
        ctx.indent -= 2
        index += 1
        i += 1
    remaining = len(value) - index
    if len(output) != max_length:
        if remaining > 0:
            output.append(_js_insp_style(ctx, f"<{remaining} empty item{'s' if remaining > 1 else ''}>", "undefined"))
    elif remaining > 0:
        output.append(_js_insp_more(remaining))
    return output


def _js_insp_more(remaining):
    """`remainingText`: the count as JS writes a number (`1.5`, never `2.0`)."""
    return f"... {_js_num_str(remaining)} more item{'s' if remaining > 1 else ''}"


def _js_insp_property(ctx, item, recurse, key):
    """`formatProperty` of an own data property: `name: value`."""
    ctx.indent += 2
    text = _js_insp_value(ctx, item, recurse)
    ctx.indent -= 2
    return f"{_js_insp_key(ctx, key)}: {text}"


def _js_insp_side_property(ctx, prop, value, recurse, key):
    """J105-G1CY (G1CR M2): `formatProperty` of an own enumerable property of a `_js_insp_side_object`: an accessor
    is `[Getter]`, `[Setter]` or `[Getter/Setter]` (its getter not run); a symbol key is its `Symbol(description)`
    text in the symbol style, which a description Node would escape (a control character, `'`, `\\`) stops loudly."""
    if type(key) is _JsSymbol:
        text = _js_symbol_text(key)
        if any(c < " " or c == "'" or c == "\\" or "\x7f" <= c <= "\x9f" for c in text):
            raise _js_insp_outside("a symbol key whose description Node escapes")
        name = _js_insp_style(ctx, text, "symbol")
    else:
        name = _js_insp_key(ctx, key)
    if prop is not None and prop.accessor:
        both = prop.get is not _JS_UNDEFINED and prop.set is not _JS_UNDEFINED
        label = "Getter/Setter" if both else "Getter" if prop.get is not _JS_UNDEFINED else "Setter"
        return f"{name}: {_js_insp_style(ctx, f'[{label}]', 'special')}"
    item = prop.value if prop is not None else _js_get(value, key)
    ctx.indent += 2
    text = _js_insp_value(ctx, item, recurse)
    ctx.indent -= 2
    return f"{name}: {text}"


def _js_insp_key(ctx, key):
    """`formatProperty`'s name of a string key: bare when it is an identifier, else quoted."""
    if _JS_INSP_KEY.match(key):
        return "['__proto__']" if key == "__proto__" else key
    return _js_insp_style(ctx, _js_insp_quote(key), "string")


_JS_INSP_WIDTHS: _Final = []


def _js_insp_width(ctx, text):
    """`getStringWidth(text, ctx.colors)`: an ASCII character below a space is 0 columns, any other 1; from the first
    character at U+007F on, the rest of the text in NFC (`normalize()`, Node's) is measured as ICU 78.3 does (J105-NGX,
    NGR L4: `_unidata`'s column widths, 0 for a control, format or nonspacing / enclosing mark except U+00AD, 2 for
    East_Asian_Width W / F and the regional indicators, 1 otherwise, a lone surrogate included)."""
    text = _js_insp_plain(ctx, text)
    if text.isascii():
        return _js_b_sum(1 for char in text if char >= " ")
    width = 0
    for i, char in enumerate(text):
        if char < "\x7f":
            width += char >= " "
            continue
        if not _JS_INSP_WIDTHS:
            table = _js_module_getattr("_js_unidata_table")
            _JS_INSP_WIDTHS.extend((table(8), table(9)))
        zero, wide = _JS_INSP_WIDTHS
        for ch in _js_m_normalize(text[i:]):
            code = ord(ch)
            if code < 0x7F:
                width += code >= 0x20
            elif _js_bisect.bisect_right(wide, code) & 1:
                width += 2
            elif not _js_bisect.bisect_right(zero, code) & 1:
                width += 1
        break
    return width


def _js_insp_group(ctx, output, value):
    """`groupArrayElements`: more than six short entries in columns."""
    total = 0
    longest = 0
    count = len(output)
    if ctx.max_array < len(output):
        count -= 1
    data = []
    for i in range(count):
        width = _js_insp_width(ctx, output[i])
        data.append(width)
        total += width + 2
        longest = max(longest, width)
    actual = longest + 2
    if actual * 3 + ctx.indent < ctx.breaks and (total / actual > 5 or longest <= 6):
        bias = _js_math.sqrt(actual - total / len(output))
        biased = max(actual - 3 - bias, 1)
        columns = min(
            _js_math.floor(_js_math.sqrt(2.5 * biased * count) / biased + 0.5),
            _js_math.floor((ctx.breaks - ctx.indent) / actual),
            ctx.compact * 4,
            15,
        )
        if columns <= 1:
            return output
        widths = []
        for i in range(columns):
            line = 0
            for j in range(i, count, columns):
                line = max(line, data[j])
            widths.append(line + 2)
        pad_start = True
        for i in range(len(output)):
            item = value[i] if i < len(value) and not _js_is_hole(value, i) else _JS_UNDEFINED
            if type(item) not in (int, float, _JsBigInt):
                pad_start = False
                break
        grouped = []
        for i in range(0, count, columns):
            last = min(i + columns, count)
            line = ""
            j = i
            while j < last - 1:
                # `padStart` / `padEnd` count UTF-16 code units (J105-NGX: an astral character is two).
                length = _js_insp_len(output[j])
                cell = output[j] + ", "
                fill = " " * max(0, widths[j - i] + length - data[j] - length - 2)
                line += fill + cell if pad_start else cell + fill
                j += 1
            if pad_start:
                length = _js_insp_len(output[j])
                line += " " * max(0, widths[j - i] + length - data[j] - 2 - length) + output[j]
            else:
                line += output[j]
            grouped.append(line)
        if ctx.max_array < len(output):
            grouped.append(output[count])
        output = grouped
    return output


def _js_insp_below(ctx, output, start, base):
    """`isBelowBreakLength`."""
    if ctx.breaks == _js_math.inf:
        return "\n" not in base and not any("\n" in item for item in output)
    total = len(output) + start
    if total + len(output) > ctx.breaks:
        return False
    for item in output:
        total += _js_insp_len(_js_insp_plain(ctx, item))
        if total > ctx.breaks:
            return False
    return base == "" or "\n" not in base


def _js_insp_reduce(ctx, output, base, open_, close, array, recurse, value):
    """`reduceToSingleString` (a numeric `compact`)."""
    entries = len(output)
    if array and entries > 6:
        output = _js_insp_group(ctx, output, value)
    head = f"{base} " if base else ""
    if ctx.current - recurse < ctx.compact and entries == len(output):
        start = len(output) + ctx.indent + _js_insp_len(open_) + _js_insp_len(base) + 10
        if _js_insp_below(ctx, output, start, base):
            joined = ", ".join(output)
            if "\n" not in joined:
                return f"{head}{open_} {joined} {close}"
    indentation = "\n" + " " * ctx.indent
    return f"{head}{open_}{indentation}  " + f",{indentation}  ".join(output) + f"{indentation}{close}"


def _js_insp_builtin_to_string(value):
    """`hasBuiltInToString`: whether `%s` inspects `value` (its `toString` is a built-in's) or calls `String`."""
    if type(value) is dict or type(value) is _JsNullProto or _js_insp_as_dict(value):
        method = value.get("toString", _JS_UNDEFINED)
        return not callable(method)
    if isinstance(value, _JS_OBJECT_CLASS) or _js_insp_side_object(value):
        return _js_own_callable(value, "toString") is None
    return True


def _js_insp_circular(value, path=None):
    """Whether `JSON.stringify(value)` would meet `value` inside itself (`%j` prints `[Circular]` then)."""
    path = path or []
    side = _js_insp_side_object(value)
    if type(value) not in (dict, list, _JsNullProto) and not _js_insp_as_dict(value) and not side:
        return False
    if any(seen is value for seen in path):
        return True
    path.append(value)
    # J105-G1CY: a side record's enumerable string-keyed data properties too, the ones JSON.stringify reads (an
    # accessor's value is its getter's, not run here, as for a class instance).
    items = (
        [*value.values(), *(p.value for k, p in value._js_side.props.items() if type(k) is str and p.enumerable and not p.accessor)]
        if side
        else value.values() if isinstance(value, dict) else value
    )
    found = any(_js_insp_circular(item, path) for item in items)
    path.pop()
    return found


def _js_insp_format(args, colors):
    """`util.formatWithOptions({ colors }, ...args)`, Node's `formatWithOptionsInternal`."""
    first = args[0] if args else _JS_UNDEFINED
    a = 0
    out = ""
    join = ""

    def inspected(value):
        return _js_insp_value(_JsInspCtx(colors), value, 0)

    if type(first) is str:
        if len(args) == 1:
            return first
        last = 0
        i = 0
        while i < len(first) - 1:
            if first[i] == "%":
                i += 1
                directive = first[i]
                if a + 1 != len(args):
                    if directive == "s":
                        a += 1
                        item = args[a]
                        if type(item) is str:
                            text = item
                        elif type(item) in (int, float):
                            text = _js_insp_number(item)
                        elif type(item) is _JsBigInt:
                            text = _js_int_to_radix(item.value, 10) + "n"
                        elif type(item) is _JsSymbol:
                            text = _js_symbol_text(item)
                        elif (
                            _js_insp_prim(_JsInspCtx(), item) is not None
                            or callable(item)
                            or not _js_insp_builtin_to_string(item)
                        ):
                            text = _js_str(item)
                        else:
                            ctx = _JsInspCtx()
                            ctx.depth = 0
                            text = _js_insp_value(ctx, item, 0)
                    elif directive == "j":
                        a += 1
                        item = args[a]
                        if _js_insp_circular(item):
                            text = "[Circular]"
                        else:
                            text = _js_json_stringify(item)
                            text = "undefined" if text is _JS_UNDEFINED else text
                    elif directive in "dif":
                        a += 1
                        item = args[a]
                        if type(item) is _JsBigInt and directive != "f":
                            text = _js_int_to_radix(item.value, 10) + "n"
                        elif type(item) is _JsSymbol:
                            text = "NaN"
                        elif directive == "d":
                            if type(item) is _JsBigInt:
                                text = _js_int_to_radix(item.value, 10) + "n"
                            else:
                                text = _js_insp_number(_js_to_number(_js_to_primitive(item)))
                        elif directive == "i":
                            text = _js_insp_number(_js_parse_int(item))
                        else:
                            text = _js_insp_number(_js_parse_float(item))
                    elif directive == "O":
                        a += 1
                        text = inspected(args[a])
                    elif directive == "o":
                        a += 1
                        item = args[a]
                        if type(item) is not str and _js_insp_prim(_JsInspCtx(), item) is None:
                            raise _js_insp_outside("%o of an object (showHidden)")
                        text = inspected(item)
                    elif directive == "c":
                        a += 1
                        text = ""
                    elif directive == "%":
                        out += first[last:i]
                        last = i + 1
                        i += 1
                        continue
                    else:
                        i += 1
                        continue
                    if last != i - 1:
                        out += first[last : i - 1]
                    out += text
                    last = i + 1
                elif directive == "%":
                    out += first[last:i]
                    last = i + 1
            i += 1
        if last != 0:
            a += 1
            join = " "
            if last < len(first):
                out += first[last:]
    while a < len(args):
        value = args[a]
        out += join
        out += value if type(value) is str else inspected(value)
        join = " "
        a += 1
    return out


# `inspect`'s options `console.dir` may pass, with the values the port reproduces.
def _js_insp_thrown(value):
    """The line Node prints for a thrown `value`, no Error, that nothing caught (`_JsThrownValue`)."""
    if value is None or _js_typeof(value) not in ("object", "function", "symbol"):
        return _js_str(value)
    return _js_insp_format([value], False)


def _js_insp_dir(value, options, colors):
    """`console.dir(value, options)`: `util.inspect(value, { customInspect: false, colors, ...options })`. `depth`
    (a number, `null` or `Infinity`; `undefined` is no limit, as Node reads it), `breakLength`, `compact` (a number of
    at least 1), `maxArrayLength`, `maxStringLength` (a number or `null`) and `colors` are followed;
    `showHidden: true`, `sorted`, `getters` and `numericSeparator` other than false are outside the subset."""
    ctx = _JsInspCtx()
    # `{ ...options }`: a primitive spreads nothing, a string or an array only index keys, no option of inspect's.
    if type(options) is not dict:
        if not (type(options) in (str, list) or _js_insp_prim(ctx, options) is not None):
            raise _js_insp_outside("with options that are not a plain object")
    else:
        for key, item in options.items():
            if key == "depth":
                if item is None or item is _JS_UNDEFINED or item == _js_math.inf:
                    ctx.depth = None
                elif type(item) in (int, float):
                    ctx.depth = item
                else:
                    raise _js_insp_outside("with a depth that is not a number")
            elif key == "colors":
                if type(item) is bool:
                    colors = item
                elif item is None or item is _JS_UNDEFINED:
                    colors = False
                else:
                    raise _js_insp_outside("with colors that are not a boolean")
            elif key in ("breakLength", "maxArrayLength", "maxStringLength"):
                if item is None and key != "breakLength":
                    item = _js_math.inf
                if type(item) not in (int, float) or item != item:
                    raise _js_insp_outside(f"with a {key} that is not a number")
                if key == "breakLength":
                    ctx.breaks = item
                elif key == "maxArrayLength":
                    ctx.max_array = item
                else:
                    ctx.max_string = item
            elif key == "compact":
                if type(item) is not int or item < 1:
                    raise _js_insp_outside("with compact other than a whole number of at least 1")
                ctx.compact = item
            elif key in ("showHidden", "sorted", "getters", "numericSeparator"):
                if item is not False and item is not _JS_UNDEFINED:
                    raise _js_insp_outside(f"with {key}")
    ctx.colors = colors
    return _js_insp_value(ctx, value, 0)

# crabpot runtime submodule `_console` (J105-RTS): `console.log` and its siblings as Node v26.13.0 writes them (format, colors on a

# TTY, `console.dir`), and the program's exit status.
# Moved out of the core unchanged (owner ruling 2026-12-22 "core limit": core <= 455,000 B source); a program loads
# this file only when one of these helpers runs. Every name here is also a name of the core (`__all__`).
from .runtime import (  # noqa: F401
    _Final,
    _JS_UNDEFINED,
    _JsBigInt,
    _JsSymbol,
    _js_int_to_radix,
    _js_math,
    _js_module_getattr,
    _js_call_this,
    _js_num_str,
    _js_os,
    _js_symbol_text,
    _js_sys,
)

__all__ = [
    "_JS_CONSOLE_TTY",
    "_js_console_tty",
    "_JS_ENV_DATA",
    "_JS_FORCE_COLOR_KEY",
    "_JS_ENV_LOOKUP",
    "_js_console_colors",
    "_js_console_prim",
    "_js_console_format",
    "_js_console_write",
    "_JS_CONSOLE_OWN",
    "_js_console_own",
    "_js_console_log",
    "_js_console_info",
    "_js_console_debug",
    "_js_console_error",
    "_js_console_warn",
    "_js_console_raw_log",
    "_js_console_raw_info",
    "_js_console_raw_debug",
    "_js_console_raw_error",
    "_js_console_raw_warn",
    "_js_console_dir",
    "_JS_PROGRAM_STATUS",
    "_js_program_end",
]


_JS_CONSOLE_TTY: dict = {}


def _js_console_tty(stream):
    """Whether `stream` is a terminal (`isatty()`); a stream without one, or a closed one, is not. Asked once per
    stream object, as Node fixes `isTTY` when it creates `process.stdout` (the console asks at every call)."""
    key = id(stream)
    hit = _JS_CONSOLE_TTY.get(key)
    if hit is not None and hit[0] is stream:
        return hit[1]
    try:
        tty = stream is not None and bool(stream.isatty())
    except (AttributeError, ValueError, OSError):
        tty = False
    if len(_JS_CONSOLE_TTY) > 8:
        _JS_CONSOLE_TTY.clear()
    _JS_CONSOLE_TTY[key] = (stream, tty)
    return tty


# `"FORCE_COLOR" in os.environ` as os.environ itself answers it (its own key encoding, its own live mapping), without
# the encoding at each console call.
_JS_ENV_DATA: _Final = getattr(_js_os.environ, "_data", None)


_JS_FORCE_COLOR_KEY: _Final = (
    _js_os.environ.encodekey("FORCE_COLOR")
    if _JS_ENV_DATA is not None and hasattr(_js_os.environ, "encodekey")
    else "FORCE_COLOR"
)


# The mapping `_JS_FORCE_COLOR_KEY` is looked up in: os.environ's own data, else os.environ itself.
_JS_ENV_LOOKUP: _Final = _JS_ENV_DATA if _JS_ENV_DATA is not None else _js_os.environ


def _js_console_colors(stream):
    """Node's `shouldColorize(stream)`: whether the console prints `util.inspect` text in color (`FORCE_COLOR` set,
    or a terminal, and more than 4 colors). `FORCE_COLOR` beside `NO_COLOR` or `NODE_DISABLE_COLORS` makes Node print
    a warning at start-up, which a Python program does not: refused."""
    env = _js_os.environ
    if _JS_FORCE_COLOR_KEY in _JS_ENV_LOOKUP:
        depth = _js_module_getattr("_js_node_color_depth")(env)
        if depth > 1 and (env.get("NO_COLOR", "") != "" or env.get("NODE_DISABLE_COLORS", "") != ""):
            # J105-NGX (NGR L5): Node prints its warning once, on a later tick; `_node` schedules it when the event
            # loop's tick queue is there (AS's `_js_p_next_tick`), else this stays a refusal.
            if not _js_module_getattr("_js_node_force_color_warning")(env):
                raise TypeError("crabpot: FORCE_COLOR beside NO_COLOR (Node's start-up warning) is outside the subset")
        return depth > 2
    return _js_console_tty(stream) and _js_module_getattr("_js_node_color_depth")(env) > 2


def _js_console_prim(item):
    """`util.inspect`'s text of an argument that is a primitive other than a string, or None for anything else."""
    if item is None:
        return "null"
    if item is _JS_UNDEFINED:
        return "undefined"
    kind = type(item)
    if kind is bool:
        return "true" if item else "false"
    if kind is int or kind is float:
        return "-0" if item == 0 and _js_math.copysign(1.0, item) < 0 else _js_num_str(item)
    if kind is _JsBigInt:
        # J105-BI1: base 10 past CPython's `str(int)` digit cap, as JS prints any BigInt.
        return _js_int_to_radix(item.value, 10) + "n"
    if kind is _JsSymbol:
        return _js_symbol_text(item)
    return None


def _js_console_format(args, stream):
    """The line `console.log(...args)` writes on `stream`: Node's `formatWithOptions`. A lone string is itself;
    strings and primitives without a format string are joined here; anything else is `_inspect`'s."""
    if _JS_FORCE_COLOR_KEY in _JS_ENV_LOOKUP:
        # J105-NGX (B3): Node decides the colors at every call, a lone string included, and FORCE_COLOR beside
        # NO_COLOR is its warning then (`_js_console_colors` refuses it).
        colors = _js_console_colors(stream)
    else:
        colors = None
    if len(args) == 1 and type(args[0]) is str:
        return args[0]
    if not (len(args) > 1 and type(args[0]) is str and "%" in args[0]):
        # J105-NGX (m5): strings only are joined as they are, without building a list. (Its loop
        # name is `arg`: j94_9p mutates `_js_every_string`'s walk, which must be in the runtime once.)
        for arg in args:
            if type(arg) is not str:
                break
        else:
            return " ".join(args)
        parts = []
        for item in args:
            kind = type(item)
            if kind is str:
                parts.append(item)
                continue
            # J105-NGX (m5): the common primitives inline; `_js_console_prim` for the rest.
            if item is None:
                text = "null"
            elif kind is bool:
                text = "true" if item else "false"
            elif kind is int and -9007199254740992 <= item <= 9007199254740992:
                text = str(item)
            elif kind is float and item:
                # Not zero, so not -0: Number::toString.
                text = _js_num_str(item)
            else:
                text = _js_console_prim(item)
                if text is None:
                    break
            if colors is None:
                # J105-NGX (m5): without FORCE_COLOR, a stream already known not to be a terminal prints no
                # colors; asked inline, without a call.
                hit = _JS_CONSOLE_TTY.get(id(stream))
                if hit is not None and hit[0] is stream and not hit[1]:
                    colors = False
                else:
                    colors = _js_console_colors(stream)
            if colors:
                break
            parts.append(text)
        else:
            return " ".join(parts)
    if colors is None:
        colors = _js_console_colors(stream)
    return _js_module_getattr("_js_insp_format")(args, colors)


def _js_console_write(stream, text):
    """Write `text` and a newline to `stream` as Node does: UTF-8, a lone surrogate as U+FFFD."""
    text = (text + "\n").encode("utf-16-le", "surrogatepass").decode("utf-16-le", "replace")
    buffer = getattr(stream, "buffer", None)
    if buffer is None:
        stream.write(text)
        stream.flush()
        return
    stream.flush()
    buffer.write(text.encode("utf-8"))
    buffer.flush()


# J105-G1C row 5: what `console.<method> = fn` assigned (`_node`'s `_JsNodeConsole`), by method name: each
# method below calls it first, so a static `console.warn(...)` meets the assignment.
_JS_CONSOLE_OWN: _Final = {}


def _js_console_own(key, args):
    """`console.<key>(...args)` after `console.<key> = fn`: `fn` called with `console` as `this`."""
    return _js_call_this(_JS_CONSOLE_OWN[key], _js_module_getattr("_JS_NODE_CONSOLE"), list(args))


def _js_console_log(*args):
    """`console.log(...)`: one line on stdout (`_js_console_format`)."""
    if _JS_CONSOLE_OWN and "log" in _JS_CONSOLE_OWN:
        return _js_console_own("log", args)
    stream = _js_sys.stdout
    _js_console_write(stream, _js_console_format(args, stream))
    return _JS_UNDEFINED


def _js_console_info(*args):
    """`console.info(...)`: `console.log`'s line on stdout."""
    if _JS_CONSOLE_OWN and "info" in _JS_CONSOLE_OWN:
        return _js_console_own("info", args)
    stream = _js_sys.stdout
    _js_console_write(stream, _js_console_format(args, stream))
    return _JS_UNDEFINED


def _js_console_debug(*args):
    """`console.debug(...)`: `console.log`'s line on stdout."""
    if _JS_CONSOLE_OWN and "debug" in _JS_CONSOLE_OWN:
        return _js_console_own("debug", args)
    stream = _js_sys.stdout
    _js_console_write(stream, _js_console_format(args, stream))
    return _JS_UNDEFINED


def _js_console_error(*args):
    """`console.error(...)`: one line on stderr (`_js_console_format`)."""
    if _JS_CONSOLE_OWN and "error" in _JS_CONSOLE_OWN:
        return _js_console_own("error", args)
    stream = _js_sys.stderr
    _js_console_write(stream, _js_console_format(args, stream))
    return _JS_UNDEFINED


def _js_console_warn(*args):
    """`console.warn(...)`: `console.error`'s line on stderr."""
    if _JS_CONSOLE_OWN and "warn" in _JS_CONSOLE_OWN:
        return _js_console_own("warn", args)
    stream = _js_sys.stderr
    _js_console_write(stream, _js_console_format(args, stream))
    return _JS_UNDEFINED


# J105-G1CY (G1CR B3): the methods `console.<method>` read as a value hands out (`_node`'s `_JsNodeConsole`): the
# original methods, which never call an assignment, so `const orig = console.warn; console.warn = function () {
# ...; orig.apply(console, arguments) }` prints once, as in Node. The static calls above keep the assignment check.


def _js_console_raw_log(*args):
    """`console.log` read as a value: its line on stdout, whatever `console.log` holds now."""
    stream = _js_sys.stdout
    _js_console_write(stream, _js_console_format(args, stream))
    return _JS_UNDEFINED


def _js_console_raw_info(*args):
    """`console.info` read as a value: its line on stdout, whatever `console.info` holds now."""
    stream = _js_sys.stdout
    _js_console_write(stream, _js_console_format(args, stream))
    return _JS_UNDEFINED


def _js_console_raw_debug(*args):
    """`console.debug` read as a value: its line on stdout, whatever `console.debug` holds now."""
    stream = _js_sys.stdout
    _js_console_write(stream, _js_console_format(args, stream))
    return _JS_UNDEFINED


def _js_console_raw_error(*args):
    """`console.error` read as a value: its line on stderr, whatever `console.error` holds now."""
    stream = _js_sys.stderr
    _js_console_write(stream, _js_console_format(args, stream))
    return _JS_UNDEFINED


def _js_console_raw_warn(*args):
    """`console.warn` read as a value: its line on stderr, whatever `console.warn` holds now."""
    stream = _js_sys.stderr
    _js_console_write(stream, _js_console_format(args, stream))
    return _JS_UNDEFINED


def _js_console_dir(value=_JS_UNDEFINED, options=_JS_UNDEFINED, *_rest):
    """`console.dir(value, options)`: `util.inspect(value, { customInspect: false, ...options })` on stdout."""
    stream = _js_sys.stdout
    text = _js_module_getattr("_js_insp_dir")(value, options, _js_console_colors(stream))
    _js_console_write(stream, text)
    return _JS_UNDEFINED


# J105-NGX (Q-NGR-1 = A): the exit status `process.exitCode` set in a compiled program entry (`_node`), which the
# entry's trailer applies.
_JS_PROGRAM_STATUS: _Final = [0]


def _js_program_end():
    """The end of a compiled program entry (`if __name__ == "__main__":`, after the module ran): Node exits with
    `process.exitCode` (modulo 256) when its loop ends; an uncaught exception never reaches here (status 1)."""
    status = _JS_PROGRAM_STATUS[0]
    if status:
        _js_sys.stdout.flush()
        _js_sys.stderr.flush()
        raise SystemExit(status)

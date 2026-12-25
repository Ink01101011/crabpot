# crabpot runtime submodule `_node` (J105-NG1, C12c): the Node host globals. Values that describe the host (the

# environment, the platform, a terminal, the process id) are read from the running Python process, as Node reads its
# own; values that name Node itself are the pinned Node v26.13.0's (owner ruling Q-P6-4). Each object answers through
# `_JsHostObject`'s protocol (`_js_read`, `_js_write`, `_js_method`, `_js_text`, `_js_keys`, `_js_json_text`), so
# `_js_get`, `_js_set`, `_js_call_member` and the rest reach it as they reach a `_binary` value; what it does not
# model is a loud refusal. Here too: Node's `getColorDepth`, Annex B `escape` / `unescape` and `crypto.randomUUID`.
# A program loads this file only when it reads one of these names, so the core's import stays as it was. Every name
# here is also a name of the core (`__all__`).
from .runtime import (  # noqa: F401
    _Final, _js_b_bytearray, _js_b_bytes, _js_b_memoryview, _js_code_units, _js_console_dir, _js_console_raw_debug,
    _js_console_raw_error, _js_console_raw_info, _js_console_raw_log, _js_console_raw_warn, _js_console_tty,
    _JS_CONSOLE_OWN, _js_freeze, _js_from_units, _js_inherited, _JS_HEX_DIGITS, _js_json, _js_loosen, _js_math,
    _js_module_getattr, _js_num_str, _JS_OBJECT_CLASS, _JS_OBJECT_PROTO_NAMES, _JS_PROGRAM_STATUS, _js_program_end,
    _js_to_number, _js_typeof, _js_throw, _js_os, _js_re, _js_str, _js_symbol_text, _js_sys, _JS_UNDEFINED, _JsError,
    _JsHostObject, _JsRangeError, _JsViewBase, _JsReferenceError, _JsSymbol, _JsTypeError, _mypyc_attr,
)

__all__ = [
    "_JS_NODE_TERM_DEPTHS", "_JS_NODE_CI_DEPTHS", "_js_node_color_depth", "_js_node_host_text", "_JsNodeEnv",
    "_JS_NODE_ENV", "_JsNodeStream", "_JS_NODE_STDOUT", "_JS_NODE_STDERR", "_js_node_platform", "_js_node_pid",
    "_JS_NODE_WARNED", "_js_node_warning_text", "_js_node_warning_write", "_js_node_next_tick", "_js_node_defer",
    "_js_node_force_color_warning", "_js_node_emit_warning", "_JS_NODE_PROCESS_REFUSED", "_JsNodeRecord",
    "_JS_NODE_VERSIONS", "_JS_NODE_RELEASE", "_js_node_program", "_JS_NODE_ARGV", "_JS_NODE_EXIT_CODE",
    "_js_node_argv", "_js_node_specific_type", "_js_node_stream_write", "_js_node_coded", "_js_node_exit_code_set",
    "_JsNodeProcess", "_JS_NODE_PROCESS", "_JsNodeNavigator", "_JS_NODE_NAVIGATOR", "_JS_NODE_LOCALES",
    "_JS_NODE_LOCALE_ENV", "_JS_NODE_LANGUAGES", "_JS_NODE_LOCALE_RE", "_js_node_ships", "_js_node_default_locale",
    "_js_node_languages", "_JS_NODE_CONSOLE_METHODS", "_JsNodeConsole", "_JS_NODE_CONSOLE",
    "_js_node_not_defined_self", "_JS_NODE_ESCAPE_KEEP", "_js_node_escape", "_js_node_unescape",
    "_js_node_random_uuid", "_js_node_random_uuid_detached", "_js_node_crypto_member", "_JsNodeDOMException",
    "_JsNodeAbortError", "_JsNodeAbortSignal", "_js_node_abort_signal_abort",
]


# Node's `getColorDepth` (lib/internal/tty.js): the colors a terminal shows, read from the environment.
_JS_NODE_TERM_DEPTHS: _Final = {
    "eterm": 4, "cons25": 4, "console": 4, "cygwin": 4, "dtterm": 4, "gnome": 4, "hurd": 4, "jfbterm": 4,
    "konsole": 4, "kterm": 4, "mlterm": 4, "mosh": 24, "putty": 4, "st": 4, "rxvt-unicode-24bit": 24,
    "terminator": 24, "xterm-kitty": 24,
}
_JS_NODE_CI_DEPTHS: _Final = {
    "APPVEYOR": 8, "BUILDKITE": 8, "CIRCLECI": 24, "DRONE": 8, "GITEA_ACTIONS": 24, "GITHUB_ACTIONS": 24,
    "GITLAB_CI": 8, "TRAVIS": 8,
}


def _js_node_color_depth(env):
    """`getColorDepth(env)`: 1, 4, 8 or 24, as Node 26.13 answers it on macOS and Linux (Windows: refused)."""
    force = env.get("FORCE_COLOR")
    if force is not None:
        return {"": 4, "1": 4, "true": 4, "2": 8, "3": 24}.get(force, 1)
    if env.get("NODE_DISABLE_COLORS", "") != "" or env.get("NO_COLOR", "") != "" or env.get("TERM") == "dumb":
        return 1
    if _js_sys.platform == "win32":
        raise TypeError("crabpot: the console's colors on Windows (the OS build) are outside the subset")
    if env.get("TMUX"):
        return 24
    if "TF_BUILD" in env and "AGENT_NAME" in env:
        return 4
    if "CI" in env:
        for name, depth in _JS_NODE_CI_DEPTHS.items():
            if name in env:
                return depth
        return 8 if env.get("CI_NAME") == "codeship" else 1
    if "TEAMCITY_VERSION" in env:
        return 4 if _js_re.match(r"(9\.(0*[1-9]\d*)\.|\d{2,}\.)", env["TEAMCITY_VERSION"]) else 1
    program = env.get("TERM_PROGRAM")
    if program == "iTerm.app":
        version = env.get("TERM_PROGRAM_VERSION")
        return 8 if not version or _js_re.match(r"[0-2]\.", version) else 24
    if program in ("HyperTerm", "MacTerm"):
        return 24
    if program == "Apple_Terminal":
        return 8
    if env.get("COLORTERM") in ("truecolor", "24bit"):
        return 24
    term = env.get("TERM")
    if term:
        if "truecolor" in term:
            return 24
        if term.startswith("xterm-256"):
            return 8
        lower = term.lower()
        if lower in _JS_NODE_TERM_DEPTHS:
            return _JS_NODE_TERM_DEPTHS[lower]
        if _js_re.search(r"ansi|color|linux|direct|^con[0-9]*x[0-9]|^rxvt|^screen|^xterm|^vt100|^vt220", lower):
            return 4
    if env.get("COLORTERM"):
        return 4
    return 1


def _js_node_host_text(text):
    """A string the operating system gave Python: refused when it holds bytes that are not UTF-8 (Python keeps them
    as lone surrogates, `surrogateescape`; Node reads them as U+FFFD)."""
    if not text.isascii() and _js_re.search("[\udc80-\udcff]", text):
        raise TypeError("crabpot: an environment string that is not UTF-8 is outside the subset")
    return text


@_mypyc_attr(native_class=False)
class _JsNodeEnv(_JsHostObject):
    """`process.env`: a live view of `os.environ`. A missing name reads `undefined`; a write stores ToString of any
    value (`undefined` is 'undefined', an object its `toString`; a Symbol throws V8's TypeError, as ToString does; no
    warning: DEP0104 is documentation-only without `--pending-deprecation`); `in`, `delete`, `Object.keys` (the
    environment's order) and `JSON.stringify` see the environment as it is now."""

    __slots__ = ()
    _js_kind = "process.env"

    def _js_name(self, key):
        if type(key) is _JsSymbol:
            return None
        return key if type(key) is str else _js_str(key)

    def _js_read(self, key):
        name = self._js_name(key)
        if name is None:
            return _JS_UNDEFINED
        value = _js_os.environ.get(name)
        if value is None:
            if name in _JS_OBJECT_PROTO_NAMES:
                # J105-NGX (B1): Node's env interceptor falls through to Object.prototype for a name the
                # environment does not hold (`typeof process.env.toString` is 'function'), as a plain object does.
                raise _js_inherited(name)
            return _JS_UNDEFINED
        return _js_node_host_text(value)

    def _js_write(self, key, value):
        name = self._js_name(key)
        if name is None:
            raise self._js_outside("assigning to a Symbol key")
        if type(value) is _JsSymbol:
            # J105-NGX (NGR m1): ToString of a Symbol throws (String(symbol) does not, but Node's setter is ToString).
            raise _JsTypeError("Cannot convert a Symbol value to a string")
        text = value if type(value) is str else _js_str(value)
        try:
            _js_os.environ[name] = text
        except ValueError as error:
            raise self._js_outside(f"assigning {name!r} ({error})") from None

    def _js_has(self, key):
        name = self._js_name(key)
        return name is not None and (name in _js_os.environ or name in _JS_OBJECT_PROTO_NAMES)

    def _js_has_own(self, key):
        # J105-NGX (NGR m3): an own key is a name the environment holds; Object.prototype's names are inherited.
        name = self._js_name(key)
        return name is not None and name in _js_os.environ

    def _js_remove(self, key):
        name = self._js_name(key)
        if name is not None:
            _js_os.environ.pop(name, None)
        return True

    def _js_keys(self):
        return [_js_node_host_text(name) for name in _js_os.environ]

    def _js_entries(self):
        return {_js_node_host_text(k): _js_node_host_text(v) for k, v in _js_os.environ.items()}

    def _js_json_text(self):
        return _js_json(self._js_entries())


_JS_NODE_ENV: _Final = _JsNodeEnv()


@_mypyc_attr(native_class=False)
class _JsNodeStream(_JsHostObject):
    """`process.stdout` / `process.stderr`: `isTTY` is `true` on a terminal and `undefined` otherwise, as Node's
    stream is a `tty.WriteStream` only on a terminal; `fd` is 1 or 2. Writing (`write` answers whether the data was
    flushed, which the subset does not know) and every other member are outside the subset."""

    __slots__ = ("_js_fd",)
    _js_kind = "a process stream"

    def __init__(self, fd):
        self._js_fd = fd

    def _js_read(self, key):
        if key == "isTTY":
            stream = _js_sys.stdout if self._js_fd == 1 else _js_sys.stderr
            return True if _js_console_tty(stream) else _JS_UNDEFINED
        if key == "fd":
            return self._js_fd
        raise self._js_outside(f"reading {_js_str(key)!r}")


_JS_NODE_STDOUT: _Final = _JsNodeStream(1)
_JS_NODE_STDERR: _Final = _JsNodeStream(2)


def _js_node_platform():
    """`process.platform`: Node's name of the operating system Python runs on."""
    name = _js_sys.platform
    for prefix in ("freebsd", "openbsd", "sunos"):
        if name.startswith(prefix):
            return prefix
    if name in ("darwin", "linux", "win32", "aix", "android"):
        return name
    raise TypeError(f"crabpot: process.platform on {name} is outside the subset")


def _js_node_pid():
    """`process.pid`: the running process's id."""
    return _js_os.getpid()


# Whether Node's one-time hint after the first warning was printed, and whether the FORCE_COLOR warning was.
_JS_NODE_WARNED: _Final = [False, False]


def _js_node_warning_text(message, kind="Warning", code=None, detail=None):
    """The lines Node's default `warning` listener writes on stderr (lib/internal/process/warning.js `onWarning`):
    `(node:<pid>) [<code>] <type>: <message>`, the detail on its own line, and after the first warning of the process
    the `--trace-warnings` hint."""
    text = f"(node:{_js_os.getpid()}) " + (f"[{code}] " if code is not None else "") + f"{kind}: {message}"
    if detail is not None:
        text += "\n" + detail
    if not _JS_NODE_WARNED[0]:
        _JS_NODE_WARNED[0] = True
        text += "\n(Use `node --trace-warnings ...` to show where the warning was created)"
    return text + "\n"


def _js_node_warning_write(text, _unused=None):
    _js_sys.stdout.flush()
    _js_sys.stderr.write(_js_node_warning_text(*text))
    _js_sys.stderr.flush()


def _js_node_next_tick():
    """AS2's tick queue (`_async`'s `_js_p_next_tick(callback, a, b)`, process.nextTick's) where a later tick will
    run, or None (J105-ASX, merge of NG: `_js_p_tick_queue`; a synchronous call from Python has none)."""
    try:
        queue = _js_module_getattr("_js_p_tick_queue")
    except AttributeError:
        return None
    return queue()


def _js_node_defer(callback=_JS_UNDEFINED, *args):
    """`process.nextTick(callback, ...args)`: on the tick queue, where a later tick will run."""
    tick = _js_node_next_tick()
    if tick is None or _js_typeof(callback) != "function":
        raise TypeError("crabpot: process.nextTick outside an event loop, or of no function, is outside the subset")
    callback = _js_loosen(callback, len(args))
    tick(lambda *_: callback(*args), None, None)
    return _JS_UNDEFINED


def _js_node_force_color_warning(env):
    """FORCE_COLOR beside NO_COLOR / NODE_DISABLE_COLORS: Node's warning, once, on a later tick. True when it is
    scheduled (or was), False when there is no tick queue (the caller refuses)."""
    if _JS_NODE_WARNED[1]:
        return True
    tick = _js_node_next_tick()
    if tick is None:
        return False
    _JS_NODE_WARNED[1] = True
    name = "NO_COLOR" if env.get("NO_COLOR", "") != "" else "NODE_DISABLE_COLORS"
    tick(_js_node_warning_write, (f"The '{name}' env is ignored due to the 'FORCE_COLOR' env being set.",), None)
    return True


def _js_node_emit_warning(warning=_JS_UNDEFINED, kind=_JS_UNDEFINED, code=_JS_UNDEFINED, *_rest):
    """`process.emitWarning(message[, type[, code]])` / `(message, { type, code, detail })`: Node prints the warning
    on a later tick (`process.nextTick`), after the code running now. With the event loop's tick queue (AS) it is
    scheduled so; without it a synchronous Python call has no later tick, so the call is refused."""
    if type(warning) is not str:
        raise TypeError("crabpot: process.emitWarning of anything but a string message is outside the subset")
    detail = None
    if type(kind) is dict:
        options = kind
        kind = options.get("type", _JS_UNDEFINED)
        code = options.get("code", _JS_UNDEFINED)
        detail = options.get("detail", _JS_UNDEFINED)
        detail = None if detail is _JS_UNDEFINED else detail
        if detail is not None and type(detail) is not str or set(options) - {"type", "code", "detail"}:
            raise TypeError("crabpot: process.emitWarning options other than type, code and detail are outside the subset")
    kind = "Warning" if kind is _JS_UNDEFINED else kind
    code = None if code is _JS_UNDEFINED else code
    if type(kind) is not str or (code is not None and type(code) is not str):
        raise TypeError("crabpot: process.emitWarning with a type or code that is not a string is outside the subset")
    tick = _js_node_next_tick()
    if tick is None:
        raise TypeError(
            "crabpot: process.emitWarning is outside the subset (Node prints the warning on a later tick, which a"
            " synchronous Python call does not have)"
        )
    tick(_js_node_warning_write, (warning, kind, code, detail), None)
    return _JS_UNDEFINED


_JS_NODE_PROCESS_REFUSED: _Final = {
    "argv": "process.argv outside a compiled program entry (a package imported by Python has no Node command line;"
    " a host file may declare process.argv)",
    "exitCode": "process.exitCode outside a compiled program entry (a package imported by Python has no exit"
    " status of its own)",
}


@_mypyc_attr(native_class=False)
class _JsNodeRecord(_JsHostObject):
    """`process.versions` / `process.release`: an ordinary object (extensible) whose pinned Node v26.13.0
    properties are read-only data properties (enumerable, configurable): assigning one is V8's strict-mode
    TypeError, a new name is stored, `delete` removes; keys in Node's order; JSON and inspect as a plain object."""

    __slots__ = ("_js_data", "_js_fixed")
    _js_kind = "a process record"
    _js_record = True

    def __init__(self, data):
        self._js_data = dict(data)
        self._js_fixed = set(data)

    def _js_name(self, key):
        if type(key) is _JsSymbol:
            raise self._js_outside("a Symbol key")
        return key if type(key) is str else _js_str(key)

    def _js_read(self, key):
        name = self._js_name(key)
        value = self._js_data.get(name, _JS_UNDEFINED)
        if value is _JS_UNDEFINED and name in _JS_OBJECT_PROTO_NAMES:
            raise _js_inherited(name)
        return value

    def _js_write(self, key, value):
        name = self._js_name(key)
        if name in self._js_fixed and name in self._js_data:
            raise _JsTypeError(f"Cannot assign to read only property '{name}' of object '#<Object>'")
        self._js_data[name] = value

    def _js_has(self, key):
        name = self._js_name(key)
        return name in self._js_data or name in _JS_OBJECT_PROTO_NAMES

    def _js_has_own(self, key):
        return self._js_name(key) in self._js_data

    def _js_remove(self, key):
        self._js_data.pop(self._js_name(key), None)
        return True

    def _js_keys(self):
        return list(self._js_data)

    def _js_entries(self):
        return dict(self._js_data)

    def _js_json_text(self):
        return _js_json(self._js_data)


# `process.versions` and `process.release` of the pinned Node v26.13.0 (Q-P6-4), recorded from it
# (`J105-NGX-scripts/versions.txt`).
_JS_NODE_VERSIONS: _Final = _JsNodeRecord({
    "node": "26.13.0", "acorn": "8.19.0", "ada": "4.0.0", "amaro": "1.1.11", "ares": "1.34.9", "brotli": "1.2.0",
    "cldr": "48.0", "icu": "78.3", "libffi": "3.8.0", "lief": "1.0.0", "llhttp": "9.4.3", "merve": "1.2.2",
    "modules": "147", "napi": "10", "nbytes": "0.1.4", "ncrypto": "0.0.1", "nghttp2": "1.70.0", "nghttp3": "",
    "ngtcp2": "", "openssl": "3.5.9", "simdjson": "5.0.3", "simdutf": "7.7.0", "sqlite": "3.54.0", "tz": "2026e",
    "undici": "8.12.2", "unicode": "17.0", "uv": "1.52.1", "uvwasi": "0.0.23", "v8": "14.6.202.34-node.40",
    "zlib": "1.3.2.1-motley-456ae73", "zstd": "1.5.7",
})
_JS_NODE_RELEASE: _Final = _JsNodeRecord({
    "name": "node",
    "lts": "Lithium",
    "sourceUrl": "https://nodejs.org/download/release/v26.13.0/node-v26.13.0.tar.gz",
    "headersUrl": "https://nodejs.org/download/release/v26.13.0/node-v26.13.0-headers.tar.gz",
})


def _js_node_program():
    """A compiled program entry is running: `__main__` is a compiled module that ends with the program trailer (its
    globals hold the runtime's `_js_program_end`, `lib.rs`), so the exit status can be applied."""
    main = _js_sys.modules.get("__main__")
    return main is not None and getattr(main, "_js_program_end", None) is _js_program_end


_JS_NODE_ARGV: _Final = []
_JS_NODE_EXIT_CODE: _Final = [_JS_UNDEFINED]


def _js_node_argv():
    """`process.argv` in a compiled program entry: Node's `[execPath, scriptPath, ...args]`, from `sys.executable`,
    the absolute path of `sys.argv[0]` and the rest of `sys.argv`; one array, as Node's (`argv === argv`)."""
    if not _js_node_program():
        raise TypeError(f"crabpot: {_JS_NODE_PROCESS_REFUSED['argv']} is outside the subset")
    if not _JS_NODE_ARGV:
        script = _js_sys.argv[0] if _js_sys.argv else ""
        _JS_NODE_ARGV.extend([_js_sys.executable, _js_os.path.abspath(script), *_js_sys.argv[1:]])
    return _JS_NODE_ARGV


def _js_node_specific_type(value):
    """Node's `determineSpecificType` (lib/internal/errors.js), the `Received ...` of ERR_INVALID_ARG_TYPE."""
    if value is None:
        return "null"
    if value is _JS_UNDEFINED:
        return "undefined"
    if type(value) is bool:
        return f"type boolean ({'true' if value else 'false'})"
    if type(value) is str:
        if len(_js_code_units(value)) > 28:
            value = _js_from_units(_js_code_units(value)[:25]) + "..."
        return f"type string ('{value}')" if "'" not in value else f"type string ({_js_json(value)})"
    if type(value) is _JsSymbol:
        return f"type symbol ({_js_symbol_text(value)})"
    if type(value) is int or type(value) is float:
        if value == 0 and _js_math.copysign(1.0, value) < 0:
            return "type number (-0)"
        return f"type number ({_js_num_str(value)})"
    if type(value) is dict:
        return "an instance of Object"
    if type(value) is list:
        return "an instance of Array"
    if isinstance(value, _JS_OBJECT_CLASS) and not isinstance(value, BaseException):
        return f"an instance of {type(value)._js_name}"
    raise TypeError("crabpot: Node's ERR_INVALID_ARG_TYPE text for this value is outside the subset")


def _js_node_stream_write(fd, chunk=_JS_UNDEFINED, *rest):
    """`process.stdout.write(chunk)` / `process.stderr.write(chunk)` as a whole statement (J105-NGX, NGR L1): a
    string's UTF-8 (a lone surrogate as U+FFFD), a Buffer's or a Uint8Array's / Uint32Array's bytes, in order with
    `console.log`'s lines; `null` and any other chunk throw Node's TypeErrors (ERR_STREAM_NULL_VALUES,
    ERR_INVALID_ARG_TYPE). An encoding or a callback, and a DataView, are outside the subset."""
    if rest:
        raise TypeError("crabpot: process.stdout.write with an encoding or a callback is outside the subset")
    if type(chunk) is str:
        data = chunk.encode("utf-16-le", "surrogatepass").decode("utf-16-le", "replace").encode("utf-8")
    elif isinstance(chunk, (_js_b_bytes, _js_b_bytearray, _js_b_memoryview)):
        data = _js_b_bytes(chunk)
    elif isinstance(getattr(chunk, "_js_view", None), _js_b_memoryview):
        data = _js_b_bytes(chunk._js_view.cast("B"))
    elif chunk is None:
        raise _js_node_coded(_JsTypeError("May not write null values to stream"), "ERR_STREAM_NULL_VALUES")
    elif type(chunk).__name__ == "_JsBinDataView" or isinstance(chunk, _JsViewBase):
        raise TypeError("crabpot: process.stdout.write of a DataView or a view other than a typed array is outside"
                        " the subset")
    else:
        raise _js_node_coded(
            _JsTypeError(
                'The "chunk" argument must be of type string or an instance of Buffer, TypedArray, or DataView.'
                f" Received {_js_node_specific_type(chunk)}"
            ),
            "ERR_INVALID_ARG_TYPE",
        )
    stream = _js_sys.stdout if fd == 1 else _js_sys.stderr
    buffer = getattr(stream, "buffer", None)
    stream.flush()
    if buffer is None:
        stream.write(data.decode("utf-8", "replace"))
        stream.flush()
    else:
        buffer.write(data)
        buffer.flush()
    return _JS_UNDEFINED


def _js_node_coded(error, code):
    error.code = code
    return error


def _js_node_exit_code_set(value):
    """`process.exitCode = value` in a compiled program entry, as Node's setter: `null` / `undefined` clear it, a
    string of an integer is that number, anything else must be a safe integer (ERR_INVALID_ARG_TYPE /
    ERR_OUT_OF_RANGE, Node's texts); the exit status is the value modulo 256."""
    if not _js_node_program():
        raise TypeError(f"crabpot: {_JS_NODE_PROCESS_REFUSED['exitCode']} is outside the subset")
    if value is None or value is _JS_UNDEFINED:
        _JS_NODE_EXIT_CODE[0] = _JS_UNDEFINED
        _JS_PROGRAM_STATUS[0] = 0
        return
    number = value
    if type(value) is str and value != "":
        converted = _js_to_number(value)
        if converted == converted and converted not in (_js_math.inf, -_js_math.inf) and converted == int(converted):
            number = converted
    if type(number) is bool or not isinstance(number, (int, float)):
        raise _js_node_coded(
            _JsTypeError(f'The "code" argument must be of type number. Received {_js_node_specific_type(number)}'),
            "ERR_INVALID_ARG_TYPE",
        )
    if number != number or number in (_js_math.inf, -_js_math.inf) or number != int(number):
        raise _js_node_coded(
            _JsRangeError(f'The value of "code" is out of range. It must be an integer. Received {_js_num_str(number)}'),
            "ERR_OUT_OF_RANGE",
        )
    if not -9007199254740991 <= number <= 9007199254740991:
        text = _js_num_str(number)
        start = 1 if text.startswith("-") else 0
        i = len(text)
        grouped = ""
        while i >= start + 4:
            grouped = "_" + text[i - 3 : i] + grouped
            i -= 3
        raise _js_node_coded(
            _JsRangeError(
                'The value of "code" is out of range. It must be >= -9007199254740991 && <= 9007199254740991.'
                f" Received {text[:i]}{grouped}"
            ),
            "ERR_OUT_OF_RANGE",
        )
    stored = int(number) if type(number) is float and number != 0 else number
    _JS_NODE_EXIT_CODE[0] = stored
    _JS_PROGRAM_STATUS[0] = int(number) & 0xFF


@_mypyc_attr(native_class=False)
class _JsNodeProcess(_JsHostObject):
    """`process`: `env`, `platform`, `stdout`, `stderr`, `pid` of the running process; `version`, `versions` and
    `release` are the pinned Node's (`v26.13.0`); `argv` and `exitCode` by mode (Q-NGR-1 = A): a compiled program
    entry's, refused in a package; `emitWarning` is a function whose call is refused (`_js_node_emit_warning`)."""

    __slots__ = ()
    _js_kind = "process"
    _js_tag = "process"

    def _js_read(self, key):
        if key == "env":
            return _JS_NODE_ENV
        if key == "platform":
            return _js_node_platform()
        if key == "stdout":
            return _JS_NODE_STDOUT
        if key == "stderr":
            return _JS_NODE_STDERR
        if key == "pid":
            return _js_node_pid()
        if key == "version":
            return "v26.13.0"
        if key == "emitWarning":
            return _js_node_emit_warning
        if key == "versions":
            return _JS_NODE_VERSIONS
        if key == "release":
            return _JS_NODE_RELEASE
        if key == "argv":
            return _js_node_argv()
        if key == "exitCode":
            if not _js_node_program():
                raise TypeError(f"crabpot: {_JS_NODE_PROCESS_REFUSED['exitCode']} is outside the subset")
            return _JS_NODE_EXIT_CODE[0]
        raise self._js_outside(f"reading {_js_str(key)!r}")

    def _js_write(self, key, value):
        if key == "exitCode":
            _js_node_exit_code_set(value)
            return
        if key in ("versions", "release", "version", "pid", "platform"):
            # Accessors or read-only data properties of `process`: a strict-mode assignment throws.
            raise _JsTypeError(f"Cannot assign to read only property '{key}' of object '#<process>'")
        raise self._js_outside(f"assigning {_js_str(key)!r}")


_JS_NODE_PROCESS: _Final = _JsNodeProcess()


@_mypyc_attr(native_class=False)
class _JsNodeNavigator(_JsHostObject):
    """`navigator` (Node 21+): `platform` as Node maps the operating system (`MacIntel`, `Win32`, `Linux x86_64`),
    `userAgent` the pinned Node's (`Node.js/26`), `hardwareConcurrency` the processors online (macOS; elsewhere libuv
    also reads CPU affinity and cgroup quotas: outside the subset). `language` / `languages` are ICU's default locale
    (`_js_node_default_locale`, Q-NGR-2 = A); `locks` (a lock manager) is outside the subset. Any other name reads
    `undefined`."""

    __slots__ = ()
    _js_kind = "navigator"

    def _js_read(self, key):
        if key == "userAgent":
            return "Node.js/26"
        if key == "platform":
            platform = _js_node_platform()
            if platform == "darwin":
                return "MacIntel"
            if platform == "win32":
                return "Win32"
            machine = _js_os.uname().machine if platform == "linux" else ""
            if machine in ("x86_64", "aarch64"):
                return "Linux x86_64" if machine == "x86_64" else "Linux arm64"
            raise TypeError(f"crabpot: navigator.platform on {platform} {machine} is outside the subset")
        if key == "hardwareConcurrency":
            if _js_sys.platform == "darwin":
                # J105-NGX (B4): libuv's `uv_available_parallelism` on macOS, `sysconf(_SC_NPROCESSORS_ONLN)`;
                # `os.cpu_count()` answers Python's own override since 3.13 (`-X cpu_count`, PYTHON_CPU_COUNT).
                return _js_os.sysconf("SC_NPROCESSORS_ONLN")
            raise TypeError("crabpot: navigator.hardwareConcurrency outside macOS is outside the subset")
        if key == "language":
            return _js_node_languages()[0]
        if key == "languages":
            return _js_node_languages()
        if key in _JS_OBJECT_PROTO_NAMES:
            raise _js_inherited(key)
        if key == "locks":
            raise self._js_outside(f"reading {_js_str(key)!r}")
        return _JS_UNDEFINED


_JS_NODE_NAVIGATOR: _Final = _JsNodeNavigator()

# J105-NGX (Q-NGR-2 = A): the locales ICU 78.3 of Node v26.13.0 ships, as BCP 47 tags (each a tag
# `new Intl.DateTimeFormat(tag, { localeMatcher: 'lookup' })` resolves to itself; `J105-NGX-scripts/icu/table.mjs`), grouped
# by language: `az AZ Cyrl AZ` is `az`, `az-AZ`, `az-Cyrl` and `az-Cyrl-AZ`; a language alone keeps its
# space (`_js_node_ships`).
_JS_NODE_LOCALES: _Final = (
    "af NA ZA,agq CM,ak GH,am ET,ar 001 AE BH DJ DZ EG EH ER IL IQ JO KM KW LB LY MA MR OM PS QA SA SD SO SS SY TD TN "
    "YE,ars ,as IN,asa TZ,ast ES,az AZ Cyrl AZ Latn AZ,ba RU,bas CM,be BY,bem ZM,bez TZ,bg BG,bgc IN,bho IN,blo BJ,bm "
    "ML,bn BD IN,bo CN IN,br FR,brx IN,bs BA Cyrl BA Latn BA,bua RU,ca AD ES FR IT,ccp BD IN,ce RU,ceb PH,cgg UG,chr "
    "US,ckb IQ IR,cs CZ,csw CA,cv RU,cy GB,da DK GL,dav KE,de AT BE CH DE IT LI LU,dje NE,doi IN,dsb DE,dua CM,dyo SN,"
    "dz BT,ebu KE,ee GH TG,el CY GR,en 001 150 AE AG AI AS AT AU BB BE BI BM BS BW BZ CA CC CH CK CM CX CY CZ DE DG DK "
    "DM EE ER ES FI FJ FK FM FR GB GD GE GG GH GI GM GS GU GY HK HU ID IE IL IM IN IO IT JE JM JP KE KI KN KY LC LR LS "
    "LT LV MG MH MO MP MS MT MU MV MW MY NA NF NG NL NO NR NU NZ PG PH PK PL PN PR PT PW RO RW SB SC SD SE SG SH SI SK "
    "SL SS SX SZ TC TK TO TT TV TZ UA UG UM US VC VG VI VU WS ZA ZM ZW,eo 001,es 419 AR BO BR BZ CL CO CR CU DO EA EC "
    "ES GQ GT HN IC MX NI PA PE PH PR PY SV US UY VE,et EE,eu ES,ewo CM,fa AF IR,ff BF CM GH GM GN GW LR MR NE NG SL "
    "SN Adlm BF CM GH GM GN GW LR MR NE NG SL SN Latn BF CM GH GM GN GW LR MR NE NG SL SN,fi FI,fil PH,fo DK FO,fr BE "
    "BF BI BJ BL CA CD CF CG CH CI CM DJ DZ FR GA GF GN GP GQ HT KM LU MA MC MF MG ML MQ MR MU NC NE PF PM RE RW SC SN "
    "SY TD TG TN VU WF YT,fur IT,fy NL,ga GB IE,gaa GH,gd GB,gl ES,gsw CH FR LI,gu IN,guz KE,gv IM,ha GH NE NG,haw US,"
    "he IL,hi IN Latn IN,hr BA HR,hsb DE,hu HU,hy AM,ia 001,id ID,ie EE,ig NG,ii CN,is IS,it CH IT SM VA,ja JP,jgo CM,"
    "jmc TZ,jv ID,ka GE,kab DZ,kam KE,kde TZ,kea CV,kgp BR,khq ML,ki KE,kk CN KZ Arab CN Cyrl KZ,kkj CM,kl GL,kln KE,"
    "km KH,kn IN,ko CN KP KR,kok IN Deva IN Latn IN,ks IN Arab IN Deva IN,ksb TZ,ksf CM,ksh DE,ku IQ SY TR Latn IQ SY "
    "TR,kw GB,kxv IN Deva IN Latn IN Orya IN Telu IN,ky KG,lag TZ,lb LU,lg UG,lij IT,lkt US,lmo IT,ln AO CD CF CG,lo "
    "LA,lrc IQ IR,lt LT,lu CD,luo KE,luy KE,lv LV,mai IN,mas KE TZ,mer KE,mfe MU,mg MG,mgh MZ,mgo CM,mi NZ,mk MK,ml IN,"
    "mn MN,mni IN Beng IN,mr IN,ms BN ID MY SG,mt MT,mua CM,my MM,mzn IR,naq NA,nb ,nd ZW,nds DE NL,ne IN NP,nl AW BE "
    "BQ CW NL SR SX,nmg CM,nn NO,nnh CM,no NO,nqo GN,nso ZA,nus SS,nyn UG,oc ES FR,om ET KE,or IN,os GE RU,pa IN PK "
    "Arab PK Guru IN,pcm NG,pl PL,pms IT,prg PL,ps AF PK,pt AO BR CH CV GQ GW LU MO MZ PT ST TL,qu BO EC PE,raj IN,rm "
    "CH,rn BI,ro MD RO,rof TZ,ru BY KG KZ MD RU UA,rw RW,rwk TZ,sa IN,sah RU,saq KE,sat IN Olck IN,sbp TZ,sc IT,scn IT,"
    "sd IN PK Arab PK Deva IN,se FI NO SE,seh MZ,ses ML,sg CF,shi MA Latn MA Tfng MA,shn MM TH,si LK,sk SK,sl SI,smn "
    "FI,sn ZW,so DJ ET KE SO,sq AL MK XK,sr BA ME RS XK Cyrl BA ME RS XK Latn BA ME RS XK,st LS ZA,su ID Latn ID,sv AX "
    "FI SE,sw CD KE TZ UG,syr IQ SY,szl PL,ta IN LK MY SG,te IN,teo KE UG,tg TJ,th TH,ti ER ET,tk TM,tn BW ZA,to TO,"
    "tok 001,tr CY TR,tt RU,twq NE,tyv RU,tzm MA,ug CN,uk UA,ur IN PK,uz AF UZ Arab AF Cyrl UZ Latn UZ,vai LR Latn LR "
    "Vaii LR,vec IT,vi VN,vmw MZ,vun TZ,wae CH,wo SN,xh ZA,xnr IN,xog UG,yav CM,yi UA,yo BJ NG,yrl BR CO VE,yue CN HK "
    "MO Hans CN Hant CN HK MO,za CN,zgh MA,zh CN HK MO MY SG TW Hans CN HK MO MY SG Hant HK MO MY TW,zu ZA"
)
# The environment ICU reads its default locale from, as the process started (Node fixes it at startup: a later
# `process.env.LANG = ...` does not move `navigator.language`).
_JS_NODE_LOCALE_ENV: _Final = {
    name: _js_os.environ.get(name) for name in ("LC_ALL", "LC_MESSAGES", "LANG")
}
_JS_NODE_LANGUAGES: _Final = []
_JS_NODE_LOCALE_RE: _Final = _js_re.compile(r"([A-Za-z]{2,3})(?:_([A-Za-z]{4}))?(?:_([A-Za-z]{2}|[0-9]{3}))?")


def _js_node_ships(language, script, region):
    """`_JS_NODE_LOCALES` has the tag of these parts (`script`, `region`: None for none)."""
    _, found, rest = ("," + _JS_NODE_LOCALES).partition("," + language + " ")
    words = rest.partition(",")[0].split()
    if script:
        if script not in words:
            return False
        words = words[words.index(script) + 1 :]
    if region:
        for word in words:
            if word == region or len(word) == 4:
                return word == region
        return False
    return found != ""


def _js_node_default_locale(env):
    """ICU's default locale as V8 tags it (`navigator.language`), from `env` (LC_ALL, LC_MESSAGES, LANG): the first
    of them that is set, even empty (`uprv_getPOSIXIDForCategory`); none, `C` / `c` / `POSIX` (any codeset) is
    `en-US` (ICU's `en_US_POSIX`, which V8 names `en-US`); empty is `und`. Otherwise the codeset (`.UTF-8`) and an
    empty `@` are dropped and `language[_Script][_REGION]`, in any case, is the tag when it is one of the locales ICU
    ships. Anything else (an `@modifier`, an alias ICU rewrites such as `iw` or `de_DD`, a locale it does not ship)
    is outside the subset. Proven against Node under 1,969 environments (`tests/fixtures/ngx/q2_locale_matrix.jsonl`)."""
    for name in ("LC_ALL", "LC_MESSAGES", "LANG"):
        value = env.get(name)
        if value is not None:
            break
    else:
        return "en-US"
    if value == "":
        return "und"
    posix = value.split("@", 1)
    modifier = posix[1] if len(posix) > 1 else ""
    base = posix[0].split(".", 1)[0]
    if base in ("C", "c", "POSIX"):
        return "en-US"
    match = _JS_NODE_LOCALE_RE.fullmatch(base)
    if match is not None and "." not in modifier and modifier == "":
        language, script, region = match.groups()
        language, script, region = language.lower(), script and script.title(), region and region.upper()
        if _js_node_ships(language, script, region):
            return "-".join([part for part in (language, script, region) if part])
    raise TypeError(
        f"crabpot: navigator.language for the locale {value!r} is outside the subset (crabpot answers"
        " language[_Script][_REGION] of a locale ICU ships)"
    )


def _js_node_languages():
    """`navigator.languages`: one frozen array of the default locale, the same every read."""
    if not _JS_NODE_LANGUAGES:
        if _js_sys.platform == "win32":
            # ICU reads the Windows user locale (GetUserDefaultLocaleName), not the POSIX environment.
            raise TypeError("crabpot: navigator.language on Windows is outside the subset")
        _JS_NODE_LANGUAGES.append(_js_node_default_locale(_JS_NODE_LOCALE_ENV))
        _js_freeze(_JS_NODE_LANGUAGES)
    return _JS_NODE_LANGUAGES

# J105-G1CY (G1CR B3): the original methods (`_console`'s `_js_console_raw_*`), not the static calls' entries, which
# call an assignment first: a method saved before `console.<method> = fn` and called from `fn` must not re-enter it.
_JS_NODE_CONSOLE_METHODS: _Final = {
    "log": _js_console_raw_log,
    "info": _js_console_raw_info,
    "debug": _js_console_raw_debug,
    "error": _js_console_raw_error,
    "warn": _js_console_raw_warn,
    "dir": _js_console_dir,
}


@_mypyc_attr(native_class=False)
class _JsNodeConsole(_JsHostObject):
    """`console` read as a value (`console && console.warn`): its `log`, `info`, `debug`, `error`, `warn` and `dir`
    are the functions the calls run; any other member is outside the subset."""

    __slots__ = ()
    _js_kind = "console"
    _js_tag = "console"

    def _js_read(self, key):
        method = _JS_NODE_CONSOLE_METHODS.get(key) if type(key) is str else None
        if method is None:
            raise self._js_outside(f"reading {_js_str(key)!r}")
        return _JS_CONSOLE_OWN.get(key, method)

    def _js_write(self, key, value):
        """J105-G1C row 5: `console.<method> = fn` for `log`, `info`, `debug`, `error` and `warn` (`_console`'s
        `_JS_CONSOLE_OWN`, which those methods call first); the original method assigned back is no override.
        Any other key (`dir` too: its call pads its arguments) or a value that is no function stays loud."""
        method = _JS_NODE_CONSOLE_METHODS.get(key) if type(key) is str and key != "dir" else None
        if method is None or _js_typeof(value) != "function":
            raise self._js_outside(f"assigning {_js_str(key)!r}")
        if value is method:
            _JS_CONSOLE_OWN.pop(key, None)
        else:
            _JS_CONSOLE_OWN[key] = value


_JS_NODE_CONSOLE: _Final = _JsNodeConsole()


def _js_node_not_defined_self():
    """`self` read in Node, which defines no such global: the ReferenceError Node throws (`typeof self` is
    `'undefined'`, which the lowering answers without reading it)."""
    raise _JsReferenceError("self is not defined")


_JS_NODE_ESCAPE_KEEP: _Final = frozenset("ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789@*_+-./")


def _js_node_escape(value=_JS_UNDEFINED, *_rest):
    """`escape(value)` (ECMA-262 Annex B.2.1.1): ToString, then each UTF-16 code unit outside `A-Za-z0-9@*_+-./`
    as `%XX` below 256 and `%uXXXX` above (upper-case hex)."""
    text = _js_str(value)
    out = []
    for unit in _js_code_units(text):
        if unit in _JS_NODE_ESCAPE_KEEP:
            out.append(unit)
        else:
            code = ord(unit)
            out.append(f"%{code:02X}" if code < 256 else f"%u{code:04X}")
    return "".join(out)


def _js_node_unescape(value=_JS_UNDEFINED, *_rest):
    """`unescape(value)` (Annex B.2.1.2): ToString, then `%uXXXX` and `%XX` of hex digits become that code unit;
    any other `%` stays. Two halves of a pair join into one character, as in JS."""
    text = _js_str(value)
    if "%" not in text:
        return text
    units = _js_code_units(text)
    n = len(units)
    out = []
    k = 0
    while k < n:
        unit = units[k]
        if unit == "%":
            if k + 6 <= n and units[k + 1] == "u" and all(u in _JS_HEX_DIGITS for u in units[k + 2 : k + 6]):
                out.append(chr(int(units[k + 2 : k + 6], 16)))
                k += 6
                continue
            if k + 3 <= n and all(u in _JS_HEX_DIGITS for u in units[k + 1 : k + 3]):
                out.append(chr(int(units[k + 1 : k + 3], 16)))
                k += 3
                continue
        out.append(unit)
        k += 1
    return _js_from_units("".join(out))


def _js_node_random_uuid(*_args):
    """`crypto.randomUUID()`: a version 4 UUID of 16 bytes from the operating system's random source
    (`os.urandom`), in RFC 9562's lower-case 8-4-4-4-12 form, as Node's is. The global `crypto` is Web Crypto's,
    whose `randomUUID` reads no argument (`node:crypto`'s validates an options object; a module never sees that
    one through the global)."""
    data = _js_b_bytearray(_js_os.urandom(16))
    data[6] = (data[6] & 0x0F) | 0x40
    data[8] = (data[8] & 0x3F) | 0x80
    h = data.hex()
    return f"{h[:8]}-{h[8:12]}-{h[12:16]}-{h[16:20]}-{h[20:]}"


def _js_node_random_uuid_detached(*_args):
    """`crypto.randomUUID` read apart from `crypto` and called: Node's ERR_INVALID_THIS."""
    raise _JsTypeError('Value of "this" must be of type Crypto')


def _js_node_crypto_member(key, called):
    """J105-NGX (NGR m2): the hook `_binary`'s Crypto object asks for a member it does not hold itself, so `crypto`
    held in a variable answers as the global does: `c.randomUUID()` (`called`) is `_js_node_random_uuid`, the
    member read as a value is the detached function (calling it is Node's ERR_INVALID_THIS). None for any other
    member (the caller refuses it). Integration item for BYX: `_JsBinCrypto._js_method` / `_js_read` call this
    through `_js_module_getattr("_js_node_crypto_member")` before refusing."""
    if key == "randomUUID":
        return _js_node_random_uuid if called else _js_node_random_uuid_detached
    return None


# ---------------------------------------------------------------- J105-G1B (row 4): `AbortSignal.abort(reason)`
# (lib/internal/abort_controller.js of Node v26.13.0): an already aborted signal. Its `reason` is the reason given,
# else a new DOMException named AbortError (code 20, "This operation was aborted"). Every value below was MEASURED
# on v26.13.0: a DOMException is `instanceof Error`, its `name`, `message` and `code` are inherited (no own key, JSON
# `{}`), `String(e)` is `AbortError: This operation was aborted`, its tag `[object DOMException]`; the signal is
# `[object AbortSignal]`, `aborted` true, `onabort` null, and a listener added after the abort is never called.
@_mypyc_attr(native_class=False)
class _JsNodeDOMException(_JsError):
    """A `DOMException`: an Error whose `name` and `code` its kind says (here only AbortError's)."""

    _js_name = "DOMException"
    _js_own = frozenset({"code"})
    code = 0

    def _js_wrapper_tag(self):
        return "DOMException"


@_mypyc_attr(native_class=False)
class _JsNodeAbortError(_JsNodeDOMException):
    """`new DOMException('This operation was aborted', 'AbortError')`, the reason of a signal aborted without one."""

    name = "AbortError"
    message = "This operation was aborted"
    code = 20

    def __init__(self):
        # `name`, `message` and `code` are DOMException.prototype getters: none is an own property.
        Exception.__init__(self, "This operation was aborted")


@_mypyc_attr(native_class=False)
class _JsNodeAbortSignal(_JsHostObject):
    """An aborted `AbortSignal`: `aborted`, `reason`, `onabort`, `throwIfAborted()` (throws the reason), and
    `addEventListener` / `removeEventListener`, which on a signal already aborted never call the listener. Any other
    member is a loud stop."""

    __slots__ = ("_js_reason",)
    _js_kind = "an AbortSignal"
    _js_tag = "AbortSignal"

    def __init__(self, reason):
        self._js_reason = reason

    def _js_wrapper_tag(self):
        return "AbortSignal"

    def _js_read(self, key):
        if key == "aborted":
            return True
        if key == "reason":
            return self._js_reason
        if key == "onabort":
            return None
        if key in _JS_OBJECT_PROTO_NAMES:
            raise _js_inherited(key)
        raise self._js_outside(f"reading {_js_str(key)!r}")

    def _js_method(self, key):
        if key == "throwIfAborted":
            return self._js_throw_if_aborted
        if key == "addEventListener" or key == "removeEventListener":
            return self._js_listener
        raise self._js_outside(f"calling {_js_str(key)!r}")

    def _js_throw_if_aborted(self, *_args):
        raise _js_throw(self._js_reason)

    def _js_listener(self, kind=_JS_UNDEFINED, listener=_JS_UNDEFINED, *_rest):
        # The `abort` event was dispatched when the signal was made, before any listener could be added.
        if listener is not None and listener is not _JS_UNDEFINED and _js_typeof(listener) != "function":
            raise TypeError("crabpot: an event listener that is not a function is outside the subset")
        return _JS_UNDEFINED


def _js_node_abort_signal_abort(reason=_JS_UNDEFINED, *_rest):
    """`AbortSignal.abort(reason)`: a signal aborted now, with `reason` or a new AbortError DOMException."""
    return _JsNodeAbortSignal(_JsNodeAbortError() if reason is _JS_UNDEFINED else reason)

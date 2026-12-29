# crabpot runtime submodule `_regex`: the JavaScript RegExp engine. The core (`runtime.py`)

# imports it on first use, so a program without a regex never loads it; docs/compiler/architecture.md,
# "The runtime's submodules". Every name here is also a name of the core (`__all__`).
from .runtime import (  # noqa: F401
    _JS_FROZEN, _JS_LEAD_MAX, _JS_LEAD_MIN, _JS_REGEXP_METHODS, _JS_REGEXP_PROPS, _JS_SAFE_MAX, _JS_SMI_MAX,
    _JS_SURROGATE, _JS_TRAIL_MAX, _JS_TRAIL_MIN, _JS_UNDEFINED, _Final, _js_arraylib, _js_b_format, _js_b_map,
    _js_b_next, _js_b_RecursionError, _js_b_tuple, _js_bisect, _js_code_units, _js_from_units, _js_is_number,
    _js_lacks_surrogate, _js_math, _js_method_value, _js_module_getattr, _js_num, _js_re, _js_replace_build, _js_replacement_plan, _js_str,
    _JsLiveIter, _JsMatchArray, _JsNullProto, _JsRegExp, _JsSyntaxError, _JsTypeError, _mypyc_attr,
)

__all__ = [
    "_JsRegExpProgram", "_JS_REGEXP_PROGRAMS", "_JS_REGEXP_PROGRAM_ENTRIES", "_JS_REGEXP_PROGRAMS_LOCK",
    "_js_regexp_program", "_JS_RE_BMP", "_js_regexp_re", "_js_regexp_sticky", "_js_regexp_memo", "_JsRegExpRefusal",
    "_js_regexp_fresh", "_js_regexp_program_literal", "_js_regexp_build", "_js_regexp_share", "_js_regexp_waits",
    "_js_regexp_marks", "_js_regexp_rejected",
    "_js_regexp_new", "_js_regexp_to_length", "_JS_REGEXP_LINE_ESCAPES", "_js_regexp_source", "_js_regexp_to_string",
    "_JS_REGEXP_FLAG_PROPS", "_js_regexp_get", "_js_regexp_bare", "_js_regexp_delete", "_js_regexp_put",
    "_js_regexp_smi", "_js_regexp_match", "_js_regexp_span", "_js_regexp_advance", "_js_regexp_pairs",
    "_js_regexp_exec", "_js_regexp_array", "_js_regexp_test", "_js_regexp_all", "_js_regexp_matches",
    "_js_regexp_each", "_js_regexp_each_walk", "_js_regexp_hit", "_js_regexp_replace", "_js_regexp_split",
    "_js_regexp_dynamic", "_JS_RE_MESSAGES", "_JS_RE_FLAG_ORDER", "_JS_RE_MAX_DEPTH", "_JS_RE_MAX_CAPTURES",
    "_JS_RE_INFINITY", "_JS_RE_OTHER_ID_START", "_JS_RE_OTHER_ID_CONTINUE", "_JS_RE_ID_START_CATEGORIES",
    "_JS_RE_ID_CONTINUE_CATEGORIES", "_JS_RE_PATTERN_SYNTAX", "_JS_RE_SYNTAX_CHARS", "_JS_RE_CLASS_ESCAPES",
    "_JsRegExpSyntaxError", "_js_regexp_flags", "_JsReNode", "_JsReRoot", "_JsReDisj", "_JsReAlt", "_JsReChar",
    "_JsReDot", "_JsReClass", "_JsReEsc", "_JsReAssert", "_JsReGroup", "_JsReLook", "_JsReBackref", "_JsReQuant",
    "_JsReMods", "_JsReFrame", "_js_re_id_start", "_js_re_id_continue", "_js_re_hex", "_js_re_scan", "_JsReParser",
    "_js_regexp_parse", "_JS_RE_FAST_SPACE", "_JS_RE_FAST_NON_SPACE", "_JS_RE_FAST_HOLE", "_JS_RE_FAST_MAX_DEPTH",
    "_JS_RE_FAST_MAX_REPEAT", "_JS_RE_FAST_PUNCT", "_JS_RE_FAST_HEX", "_JS_RE_FAST_DIGITS", "_JsReFastWidth",
    "_js_re_fast_hex", "_js_regex_ascii_pattern", "_js_re_fast_term", "_js_re_fast_repeat", "_js_re_fast_unit_text",
    "_js_re_fast_class", "_js_regex_fast", "_js_re_fast_atoms", "_js_re_negated_capture",
    "_js_regexp_fast_plan",
    "_JS_RE_STACK_CAP", "_JS_RE_MEMO_MODE", "_JS_RE_MEMO_MAX", "_JS_RE_SET_MEMO", "_js_re_refuse", "_JsReSet",
    "_js_re_is_word", "_js_re_is_word_x", "_JS_RE_FOLD_FIX", "_JS_RE_CANON_N", "_JS_RE_CANON_U", "_JS_RE_CANON_MEMO",
    "_JS_RE_INVERSE", "_JS_RE_UNI", "_js_re_uni", "_js_re_canon_raw", "_js_re_canon", "_js_re_members",
    "_js_re_fold_eq", "_js_re_is_space", "_js_re_escape_has", "_js_re_set_raw", "_js_re_set_has", "_js_re_step",
    "_js_re_step_back", "_JsReCompiler", "_js_re_empty", "_js_re_literal", "_js_re_stale", "_js_re_plain_literal",
    "_js_re_tiers", "_js_re_scope", "_js_re_v8_longest", "_js_re_v8_anchored", "_js_re_v8_from_end", "_js_re_compile",
    "_JS_RE_DATA_LAST", "_js_re_data", "_js_re_span", "_js_re_run", "_js_re_attempt", "_js_re_vm", "_JS_RE_LINE_END",
]


@_mypyc_attr(native_class=False)
class _JsRegExpProgram:
    """DR1/DR10: what `new RegExp(source, flags)` compiles to, shared by every object of the same
    `(source, flags)`. `flags` are in `dgimsuvy` order; `ast` is the `_JsReRoot` the parser made of
    `source` (of `pattern`, a literal's `\\p` written out, if set), `ncaps` and `names` its capture count and group names; `fast` is the compiled `re`
    pattern of the fast path (`_js_regexp_fast_plan`) or `None`; `engine` is the ECMAScript engine's
    program (`_js_re_compile`) when `fast` is `None`; `quick` is `fast` when the flags have no `g`
    and no `y` (a search from 0 that leaves `lastIndex` alone; a sticky search reads it), else `None`. `step` is the bound `re` call that makes one `exec` at `lastIndex`:
    `fast.search` under `g`; for a sticky program, which the engine holds, `False` until its first
    `exec` or `test` plans it (`_js_regexp_sticky`); `None` where `_js_regexp_match` must do it.
    `narrow` is the `re` pattern of a `u` program the engine holds, for a subject without a
    surrogate (`_js_regexp_re`): until it is planned, the units the engine may still
    read first; `None` where there is none.
    A literal's program may be made without them (`_js_regexp_program_literal`): the first read of an empty slot
    comes to `__getattr__`, which builds and fills them all; later reads take the slot."""

    __slots__ = ("source", "flags", "ast", "ncaps", "names", "fast", "engine", "quick", "step", "pattern", "narrow")

    def __init__(self, source, flags, pattern=None):
        self.source = source
        self.pattern = pattern
        self.flags = flags

    def __getattr__(self, name):
        if name not in ("ast", "ncaps", "names", "fast", "engine", "quick", "step", "narrow"):
            raise AttributeError(name)
        try:
            self._fill(*_js_regexp_build(self.source, self.flags, False, self.pattern))
        except _JsRegExpSyntaxError:
            raise _js_regexp_rejected(self.source, self.flags) from None
        except TypeError:
            # `_js_regexp_waits` lets no pattern through that is refused: the call stack is all but full here.
            raise _js_b_RecursionError("maximum recursion depth exceeded") from None
        return getattr(self, name)

    def _fill(self, ast, fast, engine):
        """Two threads may each fill a program: they write the same, but for a plan that `step` or `narrow`
        already holds, which is then made once more."""
        source, flags = self.source, self.flags
        self.ast = ast
        self.ncaps = ast.ncaps
        self.names = ast.names
        self.fast = fast
        self.engine = engine
        self.narrow = len(source) if engine and "u" in flags else None
        self.quick = fast if "g" not in flags and "y" not in flags else None
        if "y" in flags:
            self.step = None if engine is None else False
        else:
            self.step = fast.search if fast is not None and "g" in flags else None


_JS_REGEXP_PROGRAMS: dict = {}


_JS_REGEXP_PROGRAM_ENTRIES: _Final = 512


# One thread at a time evicts and inserts. Two threads that
# both found the cache full picked the same oldest key, and the second `del` raised KeyError (or the
# bound was passed). A read (`get`) takes no lock: it is one dict operation.
_JS_REGEXP_PROGRAMS_LOCK: _Final = __import__("_thread").allocate_lock()


def _js_regexp_program(source, flags, force_engine=False, pattern=None):
    """DR1: the shared program of `(source, flags)` (`flags` as `_js_regexp_flags` answers them):
    parsed once (a `SyntaxError` for an invalid pattern, a refusal for what DR4 defers), then planned
    from that same tree; a pattern the fast path does not take is compiled for the engine. The cache holds 512 entries and drops the oldest insertion. `force_engine`
    (test-only) skips the fast path and is never cached."""
    read = "u" in flags and pattern or source
    key = (source, flags, pattern)
    if not force_engine:
        program = _JS_REGEXP_PROGRAMS.get(key)
        if program is not None:
            return program
    program = _JsRegExpProgram(source, flags, pattern)
    program._fill(*_js_regexp_build(source, flags, force_engine, pattern))
    if force_engine:
        program.step = program.narrow = None
        return program
    return _js_regexp_share(key, program)


def _js_regexp_build(source, flags, force_engine, pattern):
    """`(ast, fast, engine)` of `_JsRegExpProgram`."""
    read = "u" in flags and pattern or source
    # The tree and the plan come from one parse: `_js_regexp_fast_plan` trusts that `ast` is the
    # tree of `read`.
    ast = _js_regexp_parse(read, flags)
    text = None if force_engine else _js_regexp_fast_plan(read, flags, ast)
    fast = None if text is None else _js_re.compile(text, _js_re.ASCII)
    wide = not read.isascii() and max(_js_b_map(ord, read)) > 0xFF
    return ast, fast, _js_re_compile(ast, flags, wide) if fast is None else None


def _js_regexp_share(key, program):
    """`program` put in the cache, or the one that is there."""
    with _JS_REGEXP_PROGRAMS_LOCK:
        # A racing thread may have built and cached the same key first: that program is the
        # shared one, and the key is not inserted twice.
        cached = _JS_REGEXP_PROGRAMS.get(key)
        if cached is not None:
            return cached
        if len(_JS_REGEXP_PROGRAMS) >= _JS_REGEXP_PROGRAM_ENTRIES:
            del _JS_REGEXP_PROGRAMS[_js_b_next(iter(_JS_REGEXP_PROGRAMS))]
        _JS_REGEXP_PROGRAMS[key] = program
    return program


def _js_regexp_waits(source, flags):
    """Whether a literal can wait for its first use: one that the runtime never refuses. What it may refuse (DR4,
    DR5) needs `u` or `v`, a named back reference, a modifier group, deep nesting or a character beyond ASCII."""
    return (
        source.isascii()
        and "u" not in flags
        and "v" not in flags
        and "\\k" not in source
        and source.count("(") <= 32
        and all(source[at + 2 : at + 3] in (":", "=", "!", "<") for at in _js_regexp_marks(source))
    )


def _js_regexp_marks(source):
    """Where `(?` stands in `source`."""
    at = source.find("(?")
    while at >= 0:
        yield at
        at = source.find("(?", at + 1)


def _js_regexp_rejected(source, flags):
    return TypeError("crabpot: regex literal /" + source + "/" + flags + " rejected")


_JS_RE_BMP: _Final = [None]


def _js_regexp_re(program, units):
    """The `re` pattern that answers a program the engine holds over `units`, or `None`. Under `u`
    a subject without a surrogate has one code point per unit, so there `re` reads what JS reads, a negated
    class and an astral range included; any other subject is the engine's. The plan is made once the
    engine has read as many units as the pattern has: compiling a long class costs about that. The last
    subject without a surrogate is kept, so an `exec` loop does not check it again."""
    fast = program.narrow
    if type(fast) is int:
        program.narrow = fast = fast - len(units)
        if fast > 0:
            return None
        # A scan the engine keeps linear (`[^x]+y`: a failed attempt skips its first run) is quadratic in
        # `re`: it stays, unless nothing after the run can fail.
        head, *ops = program.engine
        text = (not head[4] or {op[0] for op in ops[head[4] : -1]} <= {6, 20}) and _js_regexp_fast_plan(
            program.pattern or program.source, program.flags, program.ast, True
        )
        fast = program.narrow = _js_re.compile(text, _js_re.ASCII) if text else None
    if fast is None or units.isascii() or units is _JS_RE_BMP[0]:
        return fast
    if not _js_lacks_surrogate(units):
        return None
    _JS_RE_BMP[0] = units
    return fast


def _js_regexp_sticky(program):
    """Plans `step` of a sticky program: a pattern the fast path takes without the `y` is
    tried at `lastIndex` alone by `re`'s `match`, which reads what stands before the position (`^`,
    `\\b`, a lookbehind) as `search` does; any other stays the engine's (`None`)."""
    read = "u" in program.flags and program.pattern or program.source
    text = _js_regexp_fast_plan(read, program.flags.replace("y", ""), program.ast)
    # Answered from here: another thread may still be filling the program (`_fill`) and write `step` once more.
    program.step = step = None if text is None else _js_re.compile(text, _js_re.ASCII).match
    return step


def _js_regexp_memo(r):
    """DR19.1 (test-only): `"on"` when the object's pattern runs on the engine with memoization in
    scope (no back reference, no lookaround), else `"off"`. It does not run a match."""
    engine = r.program.engine
    return "on" if engine is not None and engine[0][6] is not None else "off"


class _JsRegExpRefusal:
    """DR8.2: a literal's program the runtime refuses to build (a deferred feature, raised as a
    `crabpot:` TypeError): kept so that the refusal happens where the literal is evaluated, not
    when the module loads."""

    __slots__ = ("message",)

    def __init__(self, message):
        self.message = message


def _js_regexp_fresh(program):
    """A new `_JsRegExp` over `program`, `lastIndex` 0 (the refusal a literal's program holds is
    raised here)."""
    if type(program) is _JsRegExpRefusal:
        raise TypeError(program.message)
    return _JsRegExp(program)


def _js_regexp_program_literal(source, flags, pattern=None):
    """DR8.2: the shared program of a regex literal, made when the module loads and built at its first use, or at
    once where the runtime may refuse it (`_js_regexp_waits`). The compiler has
    checked the literal with oxc, so a SyntaxError here is a disagreement between oxc and the
    runtime parser (AT2 keeps it empty); it becomes a loud refusal. A pattern the runtime defers
    (a `crabpot:` refusal) is refused where the literal is
    evaluated (`_js_regexp_fresh`), so one such literal does not stop a module from loading."""
    try:
        flags = _js_regexp_flags(flags)
        if _js_regexp_waits(source, flags):
            key = (source, flags, pattern)
            return _JS_REGEXP_PROGRAMS.get(key) or _js_regexp_share(key, _JsRegExpProgram(source, flags, pattern))
        return _js_regexp_program(source, flags, 0, pattern)
    except _JsRegExpSyntaxError:
        raise _js_regexp_rejected(source, flags) from None
    except TypeError as refusal:
        if str(refusal).startswith("crabpot:"):
            return _JsRegExpRefusal(str(refusal))
        raise


def _js_regexp_new(pattern=_JS_UNDEFINED, flags=_JS_UNDEFINED):
    """DR1: `new RegExp(pattern, flags)`. `undefined` is the empty pattern and no flags; a `_JsRegExp`
    pattern gives its source (and its flags when `flags` is `undefined`); anything else goes through
    `_js_str`."""
    read = None
    if isinstance(pattern, _JsRegExp):
        source, read = pattern.program.source, pattern.program.pattern
        if flags is _JS_UNDEFINED:
            flag_text = pattern.program.flags
        else:
            flag_text = _js_regexp_flags(flags)
    else:
        source = "" if pattern is _JS_UNDEFINED else _js_str(pattern)
        flag_text = _js_regexp_flags(flags)
    return _JsRegExp(_js_regexp_program(source, flag_text, 0, read))


def _js_regexp_to_length(value):
    """ToLength of a `lastIndex` that is a number; any other value is outside the subset (DR4)."""
    if type(value) is int and 0 <= value < _JS_SAFE_MAX:
        return value
    if not _js_is_number(value):
        raise TypeError("crabpot: a RegExp lastIndex that is not a number is outside the subset")
    if value != value or value <= 0:
        return 0
    if value >= _JS_SAFE_MAX:
        return _JS_SAFE_MAX - 1
    return int(value)


_JS_REGEXP_LINE_ESCAPES: _Final = {
    "\n": "n",
    "\r": "r",
    "\u2028": "u2028",
    "\u2029": "u2029",
}


def _js_regexp_source(source):
    """DR12: the `source` of a RegExp (EscapeRegExpPattern as V8 writes it): empty is `(?:)`; a
    slash outside a class gets a backslash before it (one already escaped stays); a line
    terminator is written as the backslash escape of `n`, `r`, `u2028` or `u2029` (after a
    backslash only the letter part follows it)."""
    if source == "":
        return "(?:)"
    out = []
    escaped = False
    in_class = False
    for char in source:
        if escaped:
            escaped = False
            out.append(_JS_REGEXP_LINE_ESCAPES.get(char, char))
        elif char == "\\":
            escaped = True
            out.append(char)
        elif char == "/" and not in_class:
            out.append("\\/")
        elif char in _JS_REGEXP_LINE_ESCAPES:
            out.append("\\" + _JS_REGEXP_LINE_ESCAPES[char])
        else:
            if char == "[":
                in_class = True
            elif char == "]":
                in_class = False
            out.append(char)
    return "".join(out)


def _js_regexp_to_string(r):
    """`String(re)` / `re.toString()`: `/source/flags` (RegExp.prototype.toString)."""
    return "/" + _js_regexp_source(r.program.source) + "/" + r.program.flags


# DR12: the flag each boolean property of a RegExp tests.
_JS_REGEXP_FLAG_PROPS: _Final = {
    "global": "g",
    "ignoreCase": "i",
    "multiline": "m",
    "dotAll": "s",
    "unicode": "u",
    "unicodeSets": "v",
    "sticky": "y",
    "hasIndices": "d",
}


def _js_regexp_get(r, key):
    """DR12: `re.key` for a `_JsRegExp`: `source`, `flags`, the flag booleans and `lastIndex` as
    written; a method name is the refusal every method read as a value is; any other key is
    `undefined`, as on an object."""
    if not isinstance(key, str):
        key = _js_str(key)
    if key == "lastIndex":
        return r.last_index
    if key == "source":
        return _js_regexp_source(r.program.source)
    if key == "flags":
        return r.program.flags
    flag = _JS_REGEXP_FLAG_PROPS.get(key)
    if flag is not None:
        return flag in r.program.flags
    props = r.props
    if props is not None and key in props:
        return props[key]
    if key in _JS_REGEXP_METHODS:
        raise _js_method_value(key)
    return _JS_UNDEFINED


def _js_regexp_bare(r, what):
    """A RegExp's expandos are read, written and deleted by name only; anything that
    lists or serialises its own keys (`Object.keys`, `JSON.stringify`, `Object.hasOwn`, inspect)
    while it holds one stops loudly. Without one, the answer the caller had (`[]`, `"{}"`, False)."""
    if r.props:
        raise TypeError(f"crabpot: {what} of a RegExp with an expando property is outside the subset")
    return [] if what == "the keys" else False


def _js_regexp_delete(r, key):
    """`delete re.key` removes an expando; `lastIndex` (non-configurable) stops loudly."""
    if not isinstance(key, str):
        key = _js_str(key)
    if key == "lastIndex":
        raise TypeError("crabpot: deleting a RegExp's lastIndex is outside the subset")
    if r.props:
        r.props.pop(key, None)
    return True


def _js_regexp_put(r, key, value):
    """DR12 / DR10: `re.lastIndex = value` stores a number as written (ToLength runs where `exec`
    reads it). A value that is not a number (JS would run ToLength on it later, its `valueOf`
    included) is outside the subset, and so is a write of an accessor (`source`, `flags`, the flag
    names) or a method name, or on a frozen RegExp. Any other key is an expando (`props`;
    picomatch's `regex.state = state`)."""
    if not isinstance(key, str):
        key = _js_str(key)
    if key != "lastIndex":
        if key in _JS_REGEXP_PROPS or key in _JS_REGEXP_METHODS or (_JS_FROZEN and id(r) in _JS_FROZEN):
            raise TypeError(
                f"crabpot: assigning {key!r} on a RegExp (an accessor, a method or frozen) is outside the subset"
            )
        if r.props is None:
            r.props = {}
        r.props[key] = value
        return
    if not _js_is_number(value):
        raise TypeError("crabpot: a RegExp lastIndex that is not a number is outside the subset")
    number = _js_num(value)
    # A whole number is held as an int (so V8's Smi test below sees `4 / 2` as the 2 it is); `-0`
    # and anything past 2**53 stay doubles.
    if type(number) is float and number.is_integer() and -(2**53) < number < 2**53:
        if number != 0 or _js_math.copysign(1.0, number) > 0:
            number = int(number)
    r.last_index = number


def _js_regexp_smi(value):
    return type(value) is int and 0 <= value <= _JS_SMI_MAX


def _js_regexp_match(r, units):
    """RegExpBuiltinExec over the subject's code units: the `re` match or `None`, with `lastIndex`
    read and written as DR10 says."""
    program = r.program
    flags = program.flags
    moves = "g" in flags or "y" in flags
    start = _js_regexp_to_length(r.last_index) if moves else 0
    size = len(units)
    if start > size:
        r.last_index = 0
        return None
    if (
        program.engine is None
        and "u" in flags
        and 0 < start < size
        and _JS_TRAIL_MIN <= units[start] <= _JS_TRAIL_MAX
        and _JS_LEAD_MIN <= units[start - 1] <= _JS_LEAD_MAX
    ):
        start -= 1
    fast = program.fast if program.engine is None else _js_regexp_re(program, units)
    if fast is not None:
        found = fast.match(units, start) if "y" in flags else fast.search(units, start)
    else:
        found = _js_re_run(program.engine, units, start, "y" in flags, "u" in flags)
    if found is None:
        if moves:
            r.last_index = 0
        return None
    if moves:
        r.last_index = found[1] if type(found) is list else found.end()
    return found


def _js_regexp_span(program, found):
    """The `(start, end)` of a match `_js_regexp_match` answered."""
    if type(found) is list:
        return found[0], found[1]
    return found.span()


def _js_regexp_advance(units, index, unicode):
    """AdvanceStringIndex: the next position after `index`, over a whole code point under `u`."""
    if (
        unicode
        and index + 1 < len(units)
        and _JS_LEAD_MIN <= units[index] <= _JS_LEAD_MAX
        and _JS_TRAIL_MIN <= units[index + 1] <= _JS_TRAIL_MAX
    ):
        return index + 2
    return index + 1


def _js_regexp_pairs(program, found, units):
    """DR10 (`d`): the `indices` array of a match, an array of `[start, end]` or `undefined` per
    capture, with `groups` (a plain object of those by name, or `undefined`); it has no `index`
    and no `input`."""
    out = _JsMatchArray(
        _JS_UNDEFINED if found[at] < 0 else [found[at], found[at + 1]]
        for at in range(0, len(found), 2)
    )
    out.index = _JS_UNDEFINED
    out.input = _JS_UNDEFINED
    out.indices = _JS_UNDEFINED
    names = program.names
    if not names:
        out.groups = _JS_UNDEFINED
    else:
        groups = _JsNullProto()
        for name, caps in names.items():
            value = _JS_UNDEFINED
            for at in caps:
                if out[at] is not _JS_UNDEFINED:
                    value = out[at]
                    break
            groups[name] = value
        out.groups = groups
    return out


def _js_regexp_exec(r, text):
    """`re.exec(s)` on a `_JsRegExp` (RegExpBuiltinExec): a `_JsMatchArray` with `index`, `input`
    and `groups` (and `indices` under `d`), or `null`."""
    subject = text if type(text) is str else _js_str(text)
    ascii_ = subject.isascii()
    units = subject if ascii_ else _js_code_units(subject)
    program = r.program
    quick = program.quick
    if quick is not None:
        found = quick.search(units)
    else:
        step = program.step
        if step is False:
            step = _js_regexp_sticky(program)
        at = r.last_index
        # What `_js_regexp_match` does, for an index inside the subject; under `u` only where no
        # position can stand inside a pair.
        if step is not None and type(at) is int and 0 <= at <= len(units) and (ascii_ or "u" not in program.flags):
            found = step(units, at)
            r.last_index = 0 if found is None else found.end()
        else:
            found = _js_regexp_match(r, units)
    return None if found is None else _js_regexp_array(program, found, units, subject)


def _js_regexp_array(program, found, units, subject):
    """The match array of a match `_js_regexp_match` answered over `units` (of `subject`)."""
    if type(found) is not list:
        if len(units) == len(subject):
            # No astral character in the subject, so no half of one in a capture.
            out = _JsMatchArray([found[0], *found.groups(_JS_UNDEFINED)])
        else:
            out = _JsMatchArray(
                [
                    _JS_UNDEFINED if one is None else one if one.isascii() else _js_from_units(one)
                    for one in (found[0], *found.groups())
                ]
            )
        out.index = found.start()
    else:
        out = _JsMatchArray(
            _JS_UNDEFINED if found[at] < 0 else _js_from_units(units[found[at] : found[at + 1]])
            for at in range(0, len(found), 2)
        )
        out.index = found[0]
    out.input = subject
    names = program.names
    if not names:
        out.groups = _JS_UNDEFINED
    else:
        groups = _JsNullProto()
        for name, indices in names.items():
            value = _JS_UNDEFINED
            for at in indices:
                if out[at] is not _JS_UNDEFINED:
                    value = out[at]
                    break
            groups[name] = value
        out.groups = groups
    out.indices = _js_regexp_pairs(program, found, units) if "d" in program.flags else _JS_UNDEFINED
    return out


def _js_regexp_test(r, text):
    """`re.test(s)` on a `_JsRegExp`."""
    quick = r.program.quick
    units = _js_code_units(_js_str(text))
    if quick is not None:
        return quick.search(units) is not None
    step = r.program.step
    if step is False:
        step = _js_regexp_sticky(r.program)
    at = r.last_index
    if step is not None and type(at) is int and 0 <= at <= len(units) and (units.isascii() or "u" not in r.program.flags):
        found = step(units, at)
        r.last_index = 0 if found is None else found.end()
        return found is not None
    return _js_regexp_match(r, units) is not None


def _js_regexp_all(r, units):
    """The matches of `@@match` / `@@replace` with `g`: `lastIndex` is set to 0, each exec reads and
    writes it as `_js_regexp_match` does, an empty match moves it on by AdvanceStringIndex, and the
    failing exec that ends the loop leaves it at 0."""
    program = r.program
    unicode = "u" in program.flags
    r.last_index = 0
    out = []
    fast = program.fast if program.engine is None or "y" in program.flags else _js_regexp_re(program, units)
    if fast is not None:
        # Up to its first empty match `finditer` searches where the last match ended, as
        # the loop below does; from there (or where `u` would step back into a pair) the loop goes on.
        for found in fast.finditer(units):
            out.append(found)
            start, end = found.span()
            if start == end:
                r.last_index = _js_regexp_advance(units, end, unicode)
                break
            if unicode and _JS_TRAIL_MIN <= units[end : end + 1] <= _JS_TRAIL_MAX:
                r.last_index = end
                break
        else:
            return out
    while True:
        found = _js_regexp_match(r, units)
        if found is None:
            return out
        out.append(found)
        start, end = _js_regexp_span(r.program, found)
        if start == end:
            r.last_index = _js_regexp_advance(units, end, unicode)


def _js_regexp_matches(r, text):
    """`s.match(re)` on a `_JsRegExp`: without `g` what `exec` answers; with `g` every match's
    text, or `null` when there is none."""
    if "g" not in r.program.flags:
        return _js_regexp_exec(r, text)
    units = _js_code_units(text)
    program = r.program
    if program.engine is None:
        if program.fast.groups == 0 and "u" not in program.flags:
            # `findall` is `finditer`'s texts; with no empty one among them every search
            # started where the last match ended, as the step loop's would. It answers whole matches
            # only for a compiled pattern without a group (its own count, not `ncaps`).
            found = program.fast.findall(units)
            if "" not in found:
                r.last_index = 0
                if not units.isascii():
                    found = [_js_from_units(one) for one in found]
                return found if found else None
    found = _js_regexp_all(r, units)
    if program.engine is None:
        found = [one.group() for one in found]
    else:
        # After the engine's matches (lists) `re`'s may follow, never before them.
        found = [units[one[0] : one[1]] if type(one) is list else one[0] for one in found]
    if not units.isascii():
        found = [_js_from_units(one) for one in found]
    return found if found else None


def _js_regexp_each(r, text):
    """`s.matchAll(re)` on a `_JsRegExp`: at the call, a clone (its own `lastIndex`, the original's
    read once) is made; the iterator it answers runs `exec` on it one step at a time, an empty
    match moving it on by AdvanceStringIndex. Without `g` it throws at the call, as JS does."""
    program = r.program
    if "g" not in program.flags:
        raise _JsTypeError("String.prototype.matchAll called with a non-global RegExp argument")
    clone = _JsRegExp(program)
    clone.last_index = _js_regexp_to_length(r.last_index)
    return _JsLiveIter(_js_regexp_each_walk(clone, _js_code_units(text), text))


def _js_regexp_each_walk(clone, units, text):
    program = clone.program
    unicode = "u" in program.flags
    at = clone.last_index
    fast = program.fast if program.engine is None or "y" in program.flags else _js_regexp_re(program, units)
    if fast is not None and at <= len(units) and (not unicode or fast is not program.fast or units.isascii()):
        # `finditer` up to the first empty match, as in `_js_regexp_all`. Where no name and no astral
        # character is in play the array is `_js_regexp_array`'s, built here without the call.
        plain = not program.names and len(units) == len(text)
        for found in fast.finditer(units, at):
            if plain:
                out = _JsMatchArray([found[0], *found.groups(_JS_UNDEFINED)])
                out.index = found.start()
                out.input = text
                out.groups = out.indices = _JS_UNDEFINED
            else:
                out = _js_regexp_array(program, found, units, text)
            yield out
            if not found[0]:
                clone.last_index = _js_regexp_advance(units, found.end(), unicode)
                break
        else:
            return
    while True:
        found = _js_regexp_match(clone, units)
        if found is None:
            return
        start, end = _js_regexp_span(program, found)
        if start == end:
            clone.last_index = _js_regexp_advance(units, end, unicode)
        yield _js_regexp_array(program, found, units, text)


def _js_regexp_hit(program, found, units):
    """DR-TX1: a match as `_js_replace_build` reads it: `(start, end, caps, groups)`, `caps` the
    code units of each capture (`None` for one that did not take part), `groups` the named ones
    by name (`None` when the pattern has no named group)."""
    if type(found) is not list:
        start, end = found.span()
        caps = list(found.groups())
    else:
        start, end = found[0], found[1]
        caps = [
            None if found[at] < 0 else units[found[at] : found[at + 1]]
            for at in range(2, len(found), 2)
        ]
    names = program.names
    if not names:
        return (start, end, caps, None)
    groups = _JsNullProto()
    for name, indices in names.items():
        value = None
        for at in indices:
            if caps[at - 1] is not None:
                value = caps[at - 1]
                break
        groups[name] = value
    return (start, end, caps, groups)


def _js_regexp_replace(r, text, replacement):
    """`s.replace(re, replacement)` (and `replaceAll`) on a `_JsRegExp`: the first match, or with
    `g` every match, found first and then replaced where it stands (DR-TX1: a function, or a string
    with its `$` patterns)."""
    program = r.program
    # A str replacement has no ToString to run, so the search may come first and a text
    # with no match is answered before the plan is made.
    plain = type(replacement) is str
    plan = None if plain else _js_replacement_plan(replacement, program.ncaps, bool(program.names))
    units = _js_code_units(text)
    if "g" in program.flags:
        matches = _js_regexp_all(r, units)
    else:
        quick = program.quick
        one = _js_regexp_match(r, units) if quick is None else quick.search(units)
        matches = [] if one is None else [one]
    if not matches:
        return text
    if plain:
        plan = _js_replacement_plan(replacement, program.ncaps, bool(program.names))
        if plan[0] == "lit" and type(matches[0]) is not list:
            pieces = []
            at = 0
            for one in matches:
                start, end = one.span()
                if start >= at:
                    pieces.append(units[at:start])
                    pieces.append(plan[1])
                    at = end
            pieces.append(units[at:])
            return _js_from_units("".join(pieces))
    return _js_replace_build(
        text, units, [_js_regexp_hit(program, one, units) for one in matches], plan
    )


def _js_regexp_split(text, r):
    """`s.split(re)` on a `_JsRegExp`, no limit. With `y` it is `@@split` of the spec: a sticky
    copy is tried at each position `q`; a failure, or a match ending where the last piece ended,
    moves `q` on by AdvanceStringIndex. Without `y` it is what V8 does (the answers of Node 26.13
    where it differs from the spec): a plain search from `q`, which under `u` tries every code
    unit as a start (a zero-width match inside a surrogate pair splits it) and starts a `$`
    pattern late as `exec` does; a match ending where the last piece ended moves the search on one
    unit. Each capture joins the result after its piece. The original's `lastIndex` is never
    touched."""
    program = r.program
    flags = program.flags
    sticky = "y" in flags
    if not sticky and not _js_regexp_smi(r.last_index):
        # DR10 (DR-T10R I1): V8 leaves its plain-search path unless the regex's own `lastIndex` is
        # a Smi >= 0, and the spec's sticky splitter (the flags plus `y`) answers.
        sticky = True
        flags += "y"
    elif not sticky and "g" not in flags:
        flags = "g" + flags if "d" not in flags else "dg" + flags[1:]
    splitter = _JsRegExp(_js_regexp_program(program.source, flags, 0, program.pattern))
    unicode = "u" in flags
    units = _js_code_units(text)
    size = len(units)
    if size == 0:
        return [] if _js_regexp_match(splitter, units) is not None else [text]
    out = []
    p = q = 0
    while q < size:
        splitter.last_index = q
        found = _js_regexp_match(splitter, units)
        if found is None:
            if not sticky:
                break
            q = _js_regexp_advance(units, q, unicode)
            continue
        start, end = _js_regexp_span(splitter.program, found)
        if not sticky and start >= size:
            break
        end = min(end, size)
        if end == p:
            q = _js_regexp_advance(units, q, unicode) if sticky else max(q, start) + 1
            continue
        out.append(_js_from_units(units[p:start]))
        if type(found) is not list:
            out.extend(_JS_UNDEFINED if g is None else _js_from_units(g) for g in found.groups())
        else:
            for at in range(2, len(found), 2):
                out.append(
                    _JS_UNDEFINED
                    if found[at] < 0
                    else _js_from_units(units[found[at] : found[at + 1]])
                )
        p = q = end
    out.append(_js_from_units(units[p:]))
    return out


def _js_regexp_dynamic(*parts):
    """`new RegExp(`...${n}...`)` where every substitution is a whole `{n}` repeat count: the even
    parts are the JS pattern text, each odd part the count, which must be an integer in 0..65535
    (anything else would spell a different pattern in JS). The answer is a fresh `_JsRegExp`, as
    `new RegExp(source)` makes it."""
    pieces = []
    for index, part in enumerate(parts):
        if index % 2 == 0:
            pieces.append(part)
            continue
        number = part
        if not (
            _js_is_number(number)
            and 0 <= number <= 65535
            and number == int(number)
        ):
            raise TypeError(
                "crabpot: a RegExp repeat count that is not an integer in 0..65535"
                " is outside the subset"
            )
        pieces.append(str(int(number)))
    return _JsRegExp(_js_regexp_program("".join(pieces), ""))


# ---------------------------------------------------------------- DR (#48): RegExp parser
# The runtime parser of a dynamic `new RegExp(pattern, flags)`: ECMA-262 2025 Pattern grammar,
# error order and wording as V8 (Node 26.13). One left-to-right pass with an explicit frame stack
# (no recursion per nesting level); a named reference is checked after the pass.

# Table M: the `<reason>` of V8's `Invalid regular expression: /src/flags: <reason>` sentences the
# runtime reproduces. A reason outside it still throws the SyntaxError; reading its message refuses.
_JS_RE_MESSAGES: _Final = frozenset(
    {
        "Unterminated group",
        "Unmatched ')'",
        "Nothing to repeat",
        "Invalid quantifier",
        "Incomplete quantifier",
        "numbers out of order in {} quantifier",
        "Lone quantifier brackets",
        "Range out of order in character class",
        "Unterminated character class",
        "Invalid character class",
        "Invalid escape",
        "Invalid Unicode escape",
        "Invalid decimal escape",
        "Invalid capture group name",
        "Duplicate capture group name",
        "Invalid named reference",
        "Invalid named capture referenced",
        "Invalid group",
        "Invalid flag group",
        "Repeated flag in flag group",
        "\\ at end of pattern",
    }
)


_JS_RE_FLAG_ORDER: _Final = "dgimsuvy"


_JS_RE_MAX_DEPTH: _Final = 256


# V8 refuses the 32768th capture group
_JS_RE_MAX_CAPTURES: _Final = 32767


# V8's `RegExpTree::kInfinity`: a quantifier bound saturates
_JS_RE_INFINITY: _Final = 2147483647


_JS_RE_OTHER_ID_START: _Final = frozenset({0x1885, 0x1886, 0x2118, 0x212E, 0x309B, 0x309C})


_JS_RE_OTHER_ID_CONTINUE: _Final = frozenset(
    {0xB7, 0x387, 0x19DA, 0x30FB, 0xFF65} | set(range(0x1369, 0x1372))
)


_JS_RE_ID_START_CATEGORIES: _Final = frozenset({"Lu", "Ll", "Lt", "Lm", "Lo", "Nl"})


_JS_RE_ID_CONTINUE_CATEGORIES: _Final = _JS_RE_ID_START_CATEGORIES | {"Mn", "Mc", "Nd", "Pc"}


_JS_RE_PATTERN_SYNTAX: _Final = frozenset({0x2E2F})


_JS_RE_SYNTAX_CHARS: _Final = frozenset(ord(ch) for ch in "^$\\.*+?()[]{}|")


_JS_RE_CLASS_ESCAPES: _Final = frozenset(ord(ch) for ch in "dDsSwW")


@_mypyc_attr(native_class=False)
class _JsRegExpSyntaxError(_JsSyntaxError):
    """The SyntaxError a RegExp construction throws. `message` is V8's sentence when `reason` is one
    of table M (`_JS_RE_MESSAGES`); for any other reason V8's wording is not reproduced, so reading
    the message (or `str()`) refuses, as `_JsJsonParseError` does. The three fields are slots, so
    they are not properties a reflective JS read could see."""

    __slots__ = ("reason", "source", "flags", "_js_re_text")
    _js_re_text: "str | None"

    def __init__(self, reason, source="", flags="", text=None):
        if text is None and reason in _JS_RE_MESSAGES:
            text = "Invalid regular expression: /" + source + "/" + flags + ": " + reason
        Exception.__init__(self, reason if text is None else text)
        object.__setattr__(self, "reason", reason)
        object.__setattr__(self, "source", source)
        object.__setattr__(self, "flags", flags)
        object.__setattr__(self, "_js_re_text", text)

    @property
    def message(self) -> str:  # type: ignore[override]
        text = self._js_re_text
        if text is None:
            raise TypeError(
                "crabpot: the message of this RegExp SyntaxError is outside the subset"
            )
        return text

    def __str__(self):
        return self.message


def _js_regexp_flags(value):
    """DR2: the flag string of `new RegExp(p, value)` validated as ECMA-262 does (every character
    in `dgimsuvy`, no repeat, not both `u` and `v`) and answered in `.flags` order. `undefined` is
    `""`; anything else goes through `_js_str`."""
    text = "" if value is _JS_UNDEFINED else _js_str(value)
    seen = ""
    for ch in text:
        if ch not in _JS_RE_FLAG_ORDER or ch in seen:
            break
        seen += ch
    else:
        if not ("u" in seen and "v" in seen):
            return "".join([ch for ch in _JS_RE_FLAG_ORDER if ch in seen])
    raise _JsRegExpSyntaxError(
        "Invalid flags",
        "",
        text,
        "Invalid flags supplied to RegExp constructor '" + text + "'",
    )


class _JsReNode:
    """The base of the pattern tree. Every node has `__slots__` and no behaviour."""

    __slots__ = ()


class _JsReRoot(_JsReNode):
    """The parsed pattern: `body` (a `_JsReDisj`), `ncaps` capture groups, `names` (a group name
    to its capture indices, in source order), `unicode` (the `u` flag)."""

    __slots__ = ("body", "ncaps", "names", "unicode")

    def __init__(self, body, ncaps, names, unicode):
        self.body = body
        self.ncaps = ncaps
        self.names = names
        self.unicode = unicode


class _JsReDisj(_JsReNode):
    """`alts`: the `_JsReAlt` alternatives, at least one."""

    __slots__ = ("alts",)

    def __init__(self, alts):
        self.alts = alts


class _JsReAlt(_JsReNode):
    """`terms`: the nodes of one alternative, in order."""

    __slots__ = ("terms",)

    def __init__(self, terms):
        self.terms = terms


class _JsReChar(_JsReNode):
    """One character: `cp`, a code point under `u`, a UTF-16 code unit otherwise."""

    __slots__ = ("cp",)

    def __init__(self, cp):
        self.cp = cp


class _JsReDot(_JsReNode):
    __slots__ = ()


class _JsReClass(_JsReNode):
    """`[...]`: `ranges` is a list of `(lo, hi)` code points, `escapes` the class escapes
    (`"d" "D" "w" "W" "s" "S"`) written inside."""

    __slots__ = ("negated", "ranges", "escapes")

    def __init__(self, negated, ranges, escapes):
        self.negated = negated
        self.ranges = ranges
        self.escapes = escapes


class _JsReEsc(_JsReNode):
    """A class escape outside a class: `kind` is `"d" "D" "w" "W" "s"` or `"S"`."""

    __slots__ = ("kind",)

    def __init__(self, kind):
        self.kind = kind


class _JsReAssert(_JsReNode):
    """`kind` is `"^"`, `"$"`, `"b"` or `"B"`."""

    __slots__ = ("kind",)

    def __init__(self, kind):
        self.kind = kind


class _JsReGroup(_JsReNode):
    """`(...)` (a capture: `index` from 1, `name` or `None`) or `(?:...)` (`index` is `None`)."""

    __slots__ = ("index", "name", "body")

    def __init__(self, index, name, body):
        self.index = index
        self.name = name
        self.body = body


class _JsReLook(_JsReNode):
    __slots__ = ("behind", "negate", "body")

    def __init__(self, behind, negate, body):
        self.behind = behind
        self.negate = negate
        self.body = body


class _JsReBackref(_JsReNode):
    """`\\N` (`index`) or `\\k<name>` (`name`, resolved through the root's `names`)."""

    __slots__ = ("index", "name")

    def __init__(self, index, name):
        self.index = index
        self.name = name


class _JsReQuant(_JsReNode):
    """`body{min,max}`; `max` is `None` when unbounded (a bound saturates at V8's 2^31-1). The
    captures numbered `cap_lo <= i < cap_hi` are those inside `body`: each iteration clears them."""

    __slots__ = ("min", "max", "greedy", "body", "cap_lo", "cap_hi")

    def __init__(self, min, max, greedy, body, cap_lo, cap_hi):
        self.min = min
        self.max = max
        self.greedy = greedy
        self.body = body
        self.cap_lo = cap_lo
        self.cap_hi = cap_hi


class _JsReMods(_JsReNode):
    """`(?add-remove:body)`: `add` and `remove` are strings of the flags `i`, `m`, `s`."""

    __slots__ = ("add", "remove", "body")

    def __init__(self, add, remove, body):
        self.add = add
        self.remove = remove
        self.body = body


class _JsReFrame:
    """The parser's state for one open group (the first frame is the pattern itself)."""

    __slots__ = (
        "kind",
        "alts",
        "terms",
        "disj",
        "alt",
        "index",
        "name",
        "behind",
        "negate",
        "add",
        "remove",
        "caps_before",
        "dup",
    )

    def __init__(self, kind, disj, caps_before):
        # "root" "cap" "nc" "look" "mods"
        self.kind = kind
        self.alts = []
        self.terms = []
        self.disj = disj
        self.alt = 0
        self.index = 0
        self.name = None
        self.behind = False
        self.negate = False
        self.add = ""
        self.remove = ""
        self.caps_before = caps_before
        # a named capture whose name a group that can match with it already has
        self.dup = False


def _js_re_id_start(cp):
    """`IdentifierStart` of a capture group name: `$`, `_` or an ID_Start character."""
    if cp < 128:
        return (65 <= cp <= 90) or (97 <= cp <= 122) or cp == 36 or cp == 95
    if cp in _JS_RE_PATTERN_SYNTAX or 0xD800 <= cp <= 0xDFFF:
        return False
    return (_js_bisect.bisect_right(_js_re_uni(2), cp) & 1) == 1 or cp in _JS_RE_OTHER_ID_START


def _js_re_id_continue(cp):
    """ID_Continue (the Unicode property)."""
    if cp < 128:
        return (48 <= cp <= 57) or (65 <= cp <= 90) or (97 <= cp <= 122) or cp == 95
    if cp in _JS_RE_PATTERN_SYNTAX or 0xD800 <= cp <= 0xDFFF:
        return False
    return (
        (_js_bisect.bisect_right(_js_re_uni(3), cp) & 1) == 1
        or cp in _JS_RE_OTHER_ID_START
        or cp in _JS_RE_OTHER_ID_CONTINUE
    )


def _js_re_hex(cp):
    if 48 <= cp <= 57:
        return cp - 48
    if 97 <= cp <= 102:
        return cp - 87
    if 65 <= cp <= 70:
        return cp - 55
    return -1


def _js_re_scan(src):
    """V8's `ScanForCaptures`: the number of capturing groups, and whether a `(?<` that is not a
    lookbehind occurs."""
    count = 0
    named = False
    i = 0
    n = len(src)
    while i < n:
        c = src[i]
        i += 1
        if c == 92:
            i += 1
        elif c == 91:
            while i < n:
                d = src[i]
                i += 1
                if d == 92:
                    i += 1
                elif d == 93:
                    break
        elif c == 40:
            if i < n and src[i] == 63:
                i += 1
                if not (i < n and src[i] == 60):
                    continue
                i += 1
                if i < n and (src[i] == 61 or src[i] == 33):
                    continue
                named = True
            count += 1
    return count, named


class _JsReParser:
    """One parse of `(source, flags)`. `src` is the pattern as numbers: code points under `u`,
    UTF-16 code units otherwise."""

    __slots__ = (
        "source",
        "flags",
        "unicode",
        "src",
        "n",
        "pos",
        "total_caps",
        "has_named",
        "started",
        "frames",
        "disjs",
        "names",
        "name_paths",
        "refs",
    )

    def __init__(self, source, flags):
        self.source = source
        self.flags = "".join([ch for ch in _JS_RE_FLAG_ORDER if ch in flags])
        self.unicode = "u" in flags
        if self.unicode:
            text = _js_from_units(source)
        else:
            text = _js_code_units(source)
        self.src = [ord(ch) for ch in text]
        self.n = len(self.src)
        self.pos = 0
        counted = _js_re_scan(self.src)
        self.total_caps = counted[0]
        self.has_named = counted[1]
        self.started = 0
        self.frames = [_JsReFrame("root", 0, 0)]
        self.disjs = 1
        self.names = {}
        self.name_paths = {}
        self.refs = []

    def fail(self, reason):
        raise _JsRegExpSyntaxError(reason, self.source, self.flags)

    def property_escape(self):
        raise TypeError("crabpot: a RegExp property escape \\p{...} is outside the subset")

    def peek(self, ahead=0):
        at = self.pos + ahead
        return self.src[at] if at < self.n else -1

    # -- numbers and escapes

    def hex_fixed(self, count):
        """`count` hex digits at `pos`, or -1 with `pos` unchanged."""
        if self.pos + count > self.n:
            return -1
        value = 0
        for k in range(count):
            d = _js_re_hex(self.src[self.pos + k])
            if d < 0:
                return -1
            value = value * 16 + d
        self.pos += count
        return value

    def unicode_escape(self, forced):
        """After `\\u`: a code point, or -1 with `pos` unchanged. `forced` is the capture group
        name context, which reads `\\u{...}` and surrogate pairs in every mode."""
        uni = self.unicode or forced
        if uni and self.peek() == 123:
            start = self.pos
            self.pos += 1
            d = _js_re_hex(self.peek())
            value = 0
            ok = d >= 0
            while d >= 0:
                value = value * 16 + d
                if value > 0x10FFFF:
                    ok = False
                    break
                self.pos += 1
                d = _js_re_hex(self.peek())
            if ok and self.peek() == 125:
                self.pos += 1
                return value
            self.pos = start
            return -1
        value = self.hex_fixed(4)
        if value < 0:
            return -1
        if uni and 0xD800 <= value <= 0xDBFF and self.peek() == 92 and self.peek(1) == 117:
            start = self.pos
            self.pos += 2
            trail = self.hex_fixed(4)
            if 0xDC00 <= trail <= 0xDFFF:
                return 0x10000 + ((value - 0xD800) << 10) + (trail - 0xDC00)
            self.pos = start
        return value

    def character_escape(self, in_class):
        """At the `\\` of a character escape (not a class escape, `\\b`, a reference or `\\k`):
        the code point it stands for."""
        self.pos += 1
        c = self.src[self.pos]
        uni = self.unicode
        if c == 102:
            self.pos += 1
            return 12
        if c == 110:
            self.pos += 1
            return 10
        if c == 114:
            self.pos += 1
            return 13
        if c == 116:
            self.pos += 1
            return 9
        if c == 118:
            self.pos += 1
            return 11
        if c == 99:
            ctl = self.peek(1)
            letter = ctl & ~0x20
            if 65 <= letter <= 90:
                self.pos += 2
                return ctl & 0x1F
            if uni:
                self.fail("Invalid Unicode escape")
            # Annex B: a `\c` without a control letter is a literal backslash, and the `c` is read
            # next. In a class, a digit or `_` is a ClassControlLetter.
            if in_class and (48 <= ctl <= 57 or ctl == 95):
                self.pos += 2
                return ctl & 0x1F
            return 92
        if c == 48 and not (48 <= self.peek(1) <= 57):
            self.pos += 1
            return 0
        if 48 <= c <= 55:
            if uni:
                self.fail("Invalid decimal escape")
            return self.legacy_octal()
        if c == 120:
            self.pos += 1
            value = self.hex_fixed(2)
            if value >= 0:
                return value
            if uni:
                self.fail("Invalid escape")
            return 120
        if c == 117:
            self.pos += 1
            value = self.unicode_escape(False)
            if value >= 0:
                return value
            if uni:
                self.fail("Invalid Unicode escape")
            return 117
        if c == 107 and self.has_named:
            # `\k` in a pattern with group names is a reference, never an identity escape (in a
            # class there is no reference to make)
            self.fail("Invalid escape")
        # identity escape (Annex B: any character in a non-u pattern)
        if uni and not (c in _JS_RE_SYNTAX_CHARS or c == 47):
            self.fail("Invalid escape")
        self.pos += 1
        return c

    def legacy_octal(self):
        """Annex B LegacyOctalEscapeSequence at its first digit: one to three octal digits, a
        third only after a value below 32 (so below 256 in all)."""
        value = self.src[self.pos] - 48
        self.pos += 1
        if 48 <= self.peek() <= 55:
            value = value * 8 + self.peek() - 48
            self.pos += 1
            if value < 32 and 48 <= self.peek() <= 55:
                value = value * 8 + self.peek() - 48
                self.pos += 1
        return value

    # -- groups

    def interval(self):
        """At `{`: `(min, max)` of a complete `{n}`, `{n,}` or `{n,m}` quantifier (`max` `None`
        when unbounded), or `None` with `pos` unchanged. Bounds saturate as V8's do."""
        start = self.pos
        self.pos += 1
        if not (48 <= self.peek() <= 57):
            self.pos = start
            return None
        low = self.interval_number()
        if self.peek() == 125:
            high = low
            self.pos += 1
        elif self.peek() == 44:
            self.pos += 1
            if self.peek() == 125:
                high = _JS_RE_INFINITY
                self.pos += 1
            else:
                high = self.interval_number()
                if self.peek() != 125:
                    self.pos = start
                    return None
                self.pos += 1
        else:
            self.pos = start
            return None
        return low, (None if high == _JS_RE_INFINITY else high)

    def interval_number(self):
        value = 0
        while 48 <= self.peek() <= 57:
            digit = self.peek() - 48
            if value > (_JS_RE_INFINITY - digit) // 10:
                while 48 <= self.peek() <= 57:
                    self.pos += 1
                return _JS_RE_INFINITY
            value = value * 10 + digit
            self.pos += 1
        return value

    def group_name(self):
        """After `(?<` or `\\k<`: the name up to `>`, read in unicode mode in every pattern."""
        name = ""
        first = True
        while True:
            c = self.peek()
            if (
                c >= 0
                and not self.unicode
                and 0xD800 <= c <= 0xDBFF
                and 0xDC00 <= self.peek(1) <= 0xDFFF
            ):
                c = 0x10000 + ((c - 0xD800) << 10) + (self.peek(1) - 0xDC00)
                self.pos += 2
            elif c == 92 and self.peek(1) == 117:
                self.pos += 2
                c = self.unicode_escape(True)
                if c < 0:
                    self.fail("Invalid Unicode escape")
            elif c >= 0:
                self.pos += 1
            if c < 0 or c == 92:
                self.fail("Invalid capture group name")
            if first:
                if not (c == 36 or _js_re_id_start(c)):
                    self.fail("Invalid capture group name")
                first = False
            elif c == 62:
                return name
            elif not (c == 36 or c == 0x200C or c == 0x200D or _js_re_id_continue(c)):
                self.fail("Invalid capture group name")
            name += chr(c)

    def open_group(self):
        """At `(`: push the frame of the group it opens."""
        frames = self.frames
        if len(frames) > _JS_RE_MAX_DEPTH:
            raise TypeError(
                "crabpot: a RegExp nested deeper than 256 groups is outside the subset"
            )
        self.pos += 1
        kind = "cap"
        behind = False
        negate = False
        add = ""
        remove = ""
        named = False
        if self.peek() == 63:
            seen = ""
            plus = True
            parsing = False
            while True:
                nxt = self.peek(1)
                if nxt == 45:
                    self.pos += 1
                    parsing = True
                    if not plus:
                        self.fail("Multiple dashes in flag group")
                    plus = False
                elif nxt == 109 or nxt == 105 or nxt == 115:
                    self.pos += 1
                    parsing = True
                    flag = chr(nxt)
                    if flag in seen:
                        self.fail("Repeated flag in flag group")
                    seen += flag
                    if plus:
                        add += flag
                    else:
                        remove += flag
                elif nxt == 58:
                    self.pos += 2
                    parsing = False
                    kind = "nc"
                elif (nxt == 61 or nxt == 33) and not parsing:
                    self.pos += 2
                    parsing = False
                    kind = "look"
                    negate = nxt == 33
                elif nxt == 60 and not parsing:
                    self.pos += 1
                    after = self.peek(1)
                    if after == 61 or after == 33:
                        self.pos += 2
                        kind = "look"
                        behind = True
                        negate = after == 33
                    else:
                        named = True
                        self.pos += 1
                else:
                    self.fail("Invalid group")
                if not parsing:
                    break
            if not plus and seen == "":
                self.fail("Invalid flag group")
            if add != "" or remove != "":
                kind = "mods"
        frame = _JsReFrame(kind, self.disjs, self.started)
        self.disjs += 1
        if kind == "cap":
            if self.started >= _JS_RE_MAX_CAPTURES:
                self.fail("Too many captures")
            self.started += 1
            frame.index = self.started
            if named:
                frame.name = self.group_name()
                self.register_name(frame)
        frame.behind = behind
        frame.negate = negate
        frame.add = add
        frame.remove = remove
        frames.append(frame)

    def register_name(self, frame):
        """When a named capture opens, its name and place are recorded; the clash is reported when
        it closes (`close_group`), as V8 does. A name used twice is allowed only when no match can
        take both groups (they sit in different alternatives of a shared disjunction). Each name
        keeps the places of its groups as a trie of `(disjunction, alternative)` steps, a node
        `[disjunction its children share, children by alternative, a group ends here]`: the new
        place is walked once, so the check is linear in the pattern. The groups opened before this
        one are compared, closed or not."""
        names = self.name_paths
        node = names.get(frame.name)
        if node is None:
            node = names[frame.name] = [0, {}, False]
            self.names[frame.name] = [frame.index]
        else:
            self.names[frame.name].append(frame.index)
        for f in self.frames:
            if node[2] or (node[1] and node[0] != f.disj):
                frame.dup = True
                return
            node[0] = f.disj
            kids = node[1]
            node = kids.get(f.alt)
            if node is None:
                node = kids[f.alt] = [0, {}, False]
        frame.dup = node[2] or bool(node[1])
        node[2] = True

    def close_group(self):
        frames = self.frames
        frame = frames.pop()
        body = _JsReDisj(frame.alts + [_JsReAlt(frame.terms)])
        if frame.kind == "cap":
            if frame.dup:
                self.fail("Duplicate capture group name")
            return _JsReGroup(frame.index, frame.name, body)
        if frame.kind == "nc":
            return _JsReGroup(None, None, body)
        if frame.kind == "look":
            return _JsReLook(frame.behind, frame.negate, body)
        return _JsReMods(frame.add, frame.remove, body)

    # -- character classes

    def class_atom(self):
        """One atom of a class: `(False, code point)` or `(True, class escape letter)`."""
        c = self.src[self.pos]
        if c != 92:
            self.pos += 1
            return False, c
        nxt = self.peek(1)
        if nxt == 98:
            self.pos += 2
            return False, 8
        if nxt == 45 and self.unicode:
            self.pos += 2
            return False, 45
        if nxt < 0:
            self.fail("\\ at end of pattern")
        if nxt in _JS_RE_CLASS_ESCAPES:
            self.pos += 2
            return True, chr(nxt)
        if (nxt == 112 or nxt == 80) and self.unicode:
            self.property_escape()
        return False, self.character_escape(True)

    def parse_class(self):
        self.pos += 1
        negated = False
        if self.peek() == 94:
            negated = True
            self.pos += 1
        ranges = []
        escapes = []
        while self.pos < self.n and self.src[self.pos] != 93:
            is_class_1, first = self.class_atom()
            if self.peek() == 45:
                self.pos += 1
                if self.pos >= self.n:
                    break
                if self.src[self.pos] == 93:
                    if is_class_1:
                        escapes.append(first)
                    else:
                        ranges.append((first, first))
                    ranges.append((45, 45))
                    break
                is_class_2, second = self.class_atom()
                if is_class_1 or is_class_2:
                    if self.unicode:
                        self.fail("Invalid character class")
                    # Annex B: a class escape at either end makes the `-` a member of its own.
                    if is_class_1:
                        escapes.append(first)
                    else:
                        ranges.append((first, first))
                    ranges.append((45, 45))
                    if is_class_2:
                        escapes.append(second)
                    else:
                        ranges.append((second, second))
                    continue
                if first > second:
                    self.fail("Range out of order in character class")
                ranges.append((first, second))
            elif is_class_1:
                escapes.append(first)
            else:
                ranges.append((first, first))
        if self.pos >= self.n:
            self.fail("Unterminated character class")
        self.pos += 1
        return _JsReClass(negated, ranges, escapes)

    # -- the pass

    def parse(self):
        frames = self.frames
        src = self.src
        n = self.n
        unicode = self.unicode
        while True:
            frame = frames[-1]
            if self.pos >= n:
                if len(frames) > 1:
                    self.fail("Unterminated group")
                break
            c = src[self.pos]
            caps_before = self.started
            if c == 124:
                self.pos += 1
                frame.alts.append(_JsReAlt(frame.terms))
                frame.terms = []
                frame.alt += 1
                continue
            if c == 41:
                if len(frames) == 1:
                    self.fail("Unmatched ')'")
                self.pos += 1
                caps_before = frame.caps_before
                atom = self.close_group()
                frame = frames[-1]
            elif c == 40:
                self.open_group()
                continue
            elif c == 42 or c == 43 or c == 63:
                self.fail("Nothing to repeat")
            elif c == 94 or c == 36:
                self.pos += 1
                frame.terms.append(_JsReAssert(chr(c)))
                continue
            elif c == 91:
                atom = self.parse_class()
            elif c == 46:
                self.pos += 1
                atom = _JsReDot()
            elif c == 92:
                nxt = self.peek(1)
                if nxt < 0:
                    self.fail("\\ at end of pattern")
                if nxt == 98 or nxt == 66:
                    self.pos += 2
                    frame.terms.append(_JsReAssert(chr(nxt)))
                    continue
                if nxt in _JS_RE_CLASS_ESCAPES:
                    self.pos += 2
                    atom = _JsReEsc(chr(nxt))
                elif (nxt == 112 or nxt == 80) and unicode:
                    self.property_escape()
                elif nxt == 107 and (unicode or self.has_named):
                    self.pos += 2
                    if self.peek() != 60:
                        self.fail("Invalid named reference")
                    self.pos += 1
                    name = self.group_name()
                    self.refs.append(name)
                    atom = _JsReBackref(None, name)
                elif 49 <= nxt <= 57:
                    start = self.pos
                    self.pos += 2
                    value = nxt - 48
                    while 48 <= self.peek() <= 57 and value <= 65535:
                        value = value * 10 + self.peek() - 48
                        self.pos += 1
                    if value > 65535 or value > self.total_caps:
                        self.pos = start
                        if unicode:
                            self.fail("Invalid escape")
                        # Annex B: not a reference, so a legacy octal escape (`\8` and `\9`
                        # are identity escapes)
                        atom = _JsReChar(self.character_escape(False))
                    else:
                        atom = _JsReBackref(value, None)
                else:
                    atom = _JsReChar(self.character_escape(False))
            elif c == 123:
                if self.interval() is not None:
                    self.fail("Nothing to repeat")
                if unicode:
                    self.fail("Lone quantifier brackets")
                self.pos += 1
                atom = _JsReChar(123)
            elif c == 125 or c == 93:
                if unicode:
                    self.fail("Lone quantifier brackets")
                self.pos += 1
                atom = _JsReChar(c)
            else:
                self.pos += 1
                atom = _JsReChar(c)
            # a quantifier on the atom
            q = self.peek()
            if q == 42:
                low = 0
                high = None
                self.pos += 1
            elif q == 43:
                low = 1
                high = None
                self.pos += 1
            elif q == 63:
                low = 0
                high = 1
                self.pos += 1
            elif q == 123:
                bounds = self.interval()
                if bounds is None:
                    if unicode:
                        self.fail("Incomplete quantifier")
                    frame.terms.append(atom)
                    continue
                low = bounds[0]
                high = bounds[1]
                if high is not None and high < low:
                    self.fail("numbers out of order in {} quantifier")
            else:
                frame.terms.append(atom)
                continue
            greedy = True
            if self.peek() == 63:
                greedy = False
                self.pos += 1
            if type(atom) is _JsReLook:
                if unicode or atom.behind:
                    self.fail("Invalid quantifier")
                # Annex B QuantifiableAssertion: a lookahead takes a quantifier. It matches only the
                # empty string, so V8 drops it at a minimum of 0 and keeps it once otherwise (its
                # captures stay numbered, and are unset when dropped).
                if low > 0:
                    frame.terms.append(atom)
                continue
            frame.terms.append(
                _JsReQuant(low, high, greedy, atom, caps_before + 1, self.started + 1)
            )
        for name in self.refs:
            if name not in self.names:
                self.fail("Invalid named capture referenced")
        root = frames[0]
        body = _JsReDisj(root.alts + [_JsReAlt(root.terms)])
        return _JsReRoot(body, self.started, self.names, unicode)


def _js_regexp_parse(source, flags):
    """DR3: `source` parsed under `flags` (as `_js_regexp_flags` answers them) into a `_JsReRoot`.
    An invalid pattern raises `_JsRegExpSyntaxError`. Without `u` the Annex B grammar applies (DR3).
    The flag `v`, a property escape under `u`, and a pattern nested deeper than 256 groups refuse
    (DR4)."""
    if "v" in flags:
        raise TypeError("crabpot: the RegExp flag v is outside the subset")
    return _JsReParser(source, flags).parse()


_JS_RE_FAST_SPACE: _Final = (
    "[\\t\\n\\u000b\\u000c\\r \\u00a0\\u1680\\u2000-\\u200a\\u2028\\u2029\\u202f\\u205f\\u3000\\ufeff]"
)


_JS_RE_FAST_NON_SPACE: _Final = (
    "[^\\t\\n\\u000b\\u000c\\r \\u00a0\\u1680\\u2000-\\u200a\\u2028\\u2029\\u202f\\u205f\\u3000\\ufeff]"
)


_JS_RE_FAST_HOLE: _Final = "\U000f0000"


_JS_RE_FAST_MAX_DEPTH: _Final = 64


_JS_RE_FAST_MAX_REPEAT: _Final = 65535


_JS_RE_FAST_PUNCT: _Final = "^$\\.*+?()[]{}|-"


_JS_RE_FAST_HEX: _Final = frozenset("0123456789abcdefABCDEF")


_JS_RE_FAST_DIGITS: _Final = frozenset("0123456789")


class _JsReFastWidth:
    """The least-width state of one open group (a port of `RegexWidth` in the compiler)."""

    __slots__ = ("least", "cur", "capture", "own", "cur_some", "some", "empty_alt", "empty_first")

    def __init__(self, own):
        self.least = -1
        self.cur = 0
        self.capture = False
        self.own = own
        self.cur_some = False
        self.some = False
        self.empty_alt = False
        self.empty_first = False

    def alternative(self):
        if self.empty_alt and self.cur_some:
            self.empty_first = True
        if self.cur == 0:
            self.empty_alt = True
        if self.least < 0 or self.cur < self.least:
            self.least = self.cur
        self.some = self.some or self.cur_some
        self.cur = 0
        self.cur_some = False


def _js_re_fast_hex(text, at):
    """The code unit of the `\\xHH` or `\\uHHHH` whose letter is `text[at]`, or -1."""
    width = 2 if text[at] == "x" else 4
    digits = text[at + 1 : at + 1 + width]
    if len(digits) != width:
        return -1
    for ch in digits:
        if ch not in _JS_RE_FAST_HEX:
            return -1
    return int(digits, 16)


def _js_regex_ascii_pattern(source):
    """Every literal of `source` is ASCII: no character past U+007F, and no `\\xHH` or `\\uHHHH`
    escape naming one (a port of the compiler's `ascii_pattern`)."""
    i = 0
    n = len(source)
    while i < n:
        ch = source[i]
        if ord(ch) >= 0x80:
            return False
        if ch == "\\":
            if i + 1 < n and (source[i + 1] == "x" or source[i + 1] == "u"):
                unit = _js_re_fast_hex(source, i + 1)
                if unit < 0 or unit >= 0x80:
                    return False
            i += 1
        i += 1
    return True


def _js_re_fast_term(widths, width, some):
    top = widths[-1]
    top.cur += width
    top.cur_some = top.cur_some or some


def _js_re_fast_repeat(widths, width, least):
    top = widths[-1]
    top.cur = max(top.cur - width, 0) + width * least


def _js_re_fast_unit_text(unit):
    return "\\u" + _js_b_format(unit, "04x")


def _js_re_fast_class(chars, open_at, out, narrow=False):
    """A port of `regex_class`: the class at `chars[open_at]` is written to `out`; returns the
    index of its `]`, or -1 where the compiler refuses. `narrow`: an astral character is one
    character, and what no subject without a surrogate holds is written `\\ud800`."""
    i = open_at + 1
    n = len(chars)
    out.append("[")
    if i < n and chars[i] == "^":
        out.append("^")
        i += 1
    if i < n and chars[i] == "]":
        return -1
    texts = []
    units = []
    dashes = []
    while True:
        if i >= n:
            return -1
        ch = chars[i]
        if ch == "]":
            break
        if (ch == "&" or ch == "~" or ch == "|" or ch == "-") and i + 1 < n and chars[i + 1] == ch:
            return -1
        if ch == "\\":
            if i + 1 >= n:
                return -1
            nxt = chars[i + 1]
            i += 1
            if nxt == "d":
                text, unit = "0-9", -1
            elif nxt == "w":
                text, unit = "A-Za-z0-9_", -1
            elif nxt == "s" and narrow:
                text, unit = _JS_RE_FAST_SPACE[1:-1], -1
            elif nxt == "b":
                text, unit = "\\b", 0x08
            elif nxt == "n":
                text, unit = "\\n", 0x0A
            elif nxt == "r":
                text, unit = "\\r", 0x0D
            elif nxt == "t":
                text, unit = "\\t", 0x09
            elif nxt == "x" or nxt == "u":
                unit = _js_re_fast_hex(chars, i)
                if unit < 0:
                    return -1
                i += 2 if nxt == "x" else 4
                text = _js_re_fast_unit_text(unit)
            elif nxt == "/":
                text, unit = "/", 0x2F
            elif nxt in _JS_RE_FAST_PUNCT:
                text, unit = "\\" + nxt, ord(nxt)
            else:
                return -1
            texts.append(text)
            units.append(unit)
            dashes.append(False)
        elif ch == "[":
            texts.append("\\[")
            units.append(0x5B)
            dashes.append(False)
        elif ch == _JS_RE_FAST_HOLE:
            return -1
        else:
            code = ord(ch)
            if 0xD800 <= code <= 0xDFFF:
                return -1
            if code >= 0x10000 and not narrow:
                code -= 0x10000
                for unit in (0xD800 + (code >> 10), 0xDC00 + (code & 0x3FF)):
                    texts.append(_js_re_fast_unit_text(unit))
                    units.append(unit)
                    dashes.append(False)
            else:
                texts.append(ch)
                units.append(code)
                dashes.append(ch == "-")
        i += 1
    k = 0
    count = len(texts)
    while k < count:
        is_range = k + 2 < count and dashes[k + 1] and not dashes[k]
        if not is_range:
            out.append(texts[k] if units[k] <= 0xFFFF else "\\ud800")
            k += 1
            continue
        lo = units[k]
        hi = units[k + 2]
        if lo < 0 or hi < 0:
            return -1
        if lo > hi:
            return -1
        if lo <= 0xFFFF:
            out.append(texts[k])
            out.append("-")
            out.append(texts[k + 2] if hi <= 0xFFFF else "\\uffff")
        else:
            out.append("\\ud800")
        k += 3
        if k + 1 < count and dashes[k]:
            return -1
    out.append("]")
    return i


def _js_regex_fast(source, narrow=False):
    """A line-for-line port of the compiler's `translate_regex` (flags none): the Python `re`
    text (compiled with `re.ASCII`) for `source`, or `None` where the compiler refuses it. It has
    no `${...}` hole: the private-use character U+F0000, and a lone surrogate, answer `None`.
    `narrow` reads a `u` pattern for a subject without a surrogate, a named group as a plain
    one."""
    chars = source
    if narrow:
        # `\u{61}` is `\u0061`; which astral character an escape names is no matter to such a subject.
        chars = _js_re.sub(
            r"(?is)\\(?:u\{0*(\w{1,4})\}|(u(?:\{\w+\}|d[89ab]..\\ud[c-f]..))|.)",
            lambda m: "\\u" + m[1].zfill(4) if m[1] else "\U0010ffff" if m[2] else m[0],
            source,
        )
    n = len(chars)
    out = []
    groups = []
    in_lookbehind = False
    quantifiable = False
    widths = [_JsReFastWidth(False)]
    last = 0
    last_group = None
    i = 0
    while i < n:
        c = chars[i]
        if c == "\\":
            if i + 1 >= n:
                return None
            nxt = chars[i + 1]
            i += 1
            quantifiable = True
            last = 0 if nxt == "b" else 1
            last_group = None
            _js_re_fast_term(widths, last, last == 1)
            if nxt == "d":
                out.append("[0-9]")
            elif nxt == "w":
                out.append("[A-Za-z0-9_]")
            elif nxt == "D":
                out.append("[^0-9]")
            elif nxt == "W":
                out.append("[^A-Za-z0-9_]")
            elif nxt == "s":
                out.append(_JS_RE_FAST_SPACE)
            elif nxt == "S":
                out.append(_JS_RE_FAST_NON_SPACE)
            elif nxt == "b":
                out.append("\\b")
                quantifiable = False
            elif nxt == "B":
                return None
            elif nxt == "n" or nxt == "r" or nxt == "t":
                out.append("\\" + nxt)
            elif nxt == "x" or nxt == "u":
                unit = _js_re_fast_hex(chars, i)
                if unit < 0:
                    return None
                out.append(_js_re_fast_unit_text(unit))
                i += 2 if nxt == "x" else 4
            elif nxt == "/":
                out.append("/")
            elif nxt in _JS_RE_FAST_PUNCT:
                out.append("\\" + nxt)
            else:
                return None
        elif c == "[":
            i = _js_re_fast_class(chars, i, out, narrow)
            if i < 0:
                return None
            quantifiable = True
            last = 1
            last_group = None
            _js_re_fast_term(widths, last, True)
        elif c == "(":
            if in_lookbehind:
                return None
            out.append("(")
            lookahead = False
            if narrow and chars.startswith("?<", i + 1) and chars[i + 3] not in "=!":
                i = chars.index(">", i)
                widths.append(_JsReFastWidth(True))
            elif i + 1 < n and chars[i + 1] == "?":
                if i + 2 >= n:
                    return None
                kind = chars[i + 2]
                if kind == "<" and i + 3 < n and (chars[i + 3] == "=" or chars[i + 3] == "!"):
                    out.append("?<")
                    out.append(chars[i + 3])
                    i += 3
                    in_lookbehind = True
                    groups.append(True)
                    widths.append(_JsReFastWidth(False))
                    if len(groups) > _JS_RE_FAST_MAX_DEPTH:
                        return None
                    quantifiable = False
                    i += 1
                    continue
                if kind != ":" and kind != "=" and kind != "!":
                    return None
                out.append("?")
                out.append(kind)
                i += 2
                widths.append(_JsReFastWidth(False))
                lookahead = kind != ":"
            else:
                widths.append(_JsReFastWidth(True))
            groups.append(lookahead)
            if len(groups) > _JS_RE_FAST_MAX_DEPTH:
                return None
            quantifiable = False
        elif c == ")":
            if not groups:
                return None
            lookahead = groups.pop()
            in_lookbehind = False
            out.append(")")
            quantifiable = not lookahead
            closed = widths.pop()
            closed.alternative()
            last = 0 if lookahead else max(closed.least, 0)
            empty_first = (not lookahead) and last == 0 and closed.empty_first
            if lookahead:
                last_group = None
            else:
                last_group = (
                    closed.capture,
                    closed.capture or closed.own,
                    empty_first,
                )
            _js_re_fast_term(widths, last, (not lookahead) and closed.some)
            top = widths[-1]
            top.capture = top.capture or closed.capture or closed.own
            top.empty_first = top.empty_first or empty_first
        elif in_lookbehind and (c == "|" or c == "^" or c == "$"):
            return None
        elif c == "|":
            out.append("|")
            quantifiable = False
            widths[-1].alternative()
        elif c == "^":
            out.append("^")
            quantifiable = False
        elif c == "$":
            out.append("\\Z")
            quantifiable = False
        elif c == ".":
            out.append("[^\\n\\r\\u2028\\u2029]")
            quantifiable = True
            last = 1
            last_group = None
            _js_re_fast_term(widths, last, True)
        elif in_lookbehind and (c == "*" or c == "+" or c == "?" or c == "{"):
            return None
        elif c == "*" or c == "+" or c == "?" or c == "{":
            if not quantifiable:
                return None
            if c == "*":
                least = 0
                most = -1
            elif c == "+":
                least = 1
                most = -1
            else:
                least = 0
                most = 1
            if c == "{":
                close = chars.find("}", i)
                if close < 0:
                    return None
                body = chars[i + 1 : close]
                if "," in body:
                    low, high = body.split(",", 1)
                    if high == "":
                        high = None
                else:
                    low = body
                    high = body
                bounds = []
                for text in (low, high):
                    if text is None:
                        bounds.append(-1)
                        continue
                    if text == "":
                        return None
                    for ch in text:
                        if ch not in _JS_RE_FAST_DIGITS:
                            return None
                    stripped = text.lstrip("0")
                    if len(stripped) > 5:
                        return None
                    value = int(stripped) if stripped else 0
                    if value > _JS_RE_FAST_MAX_REPEAT:
                        return None
                    bounds.append(value)
                least = bounds[0]
                most = bounds[1]
                if most >= 0 and least > most:
                    return None
                out.append("{")
                out.append(body)
                out.append("}")
                i = close
            else:
                out.append(c)
            exact = most == least
            if i + 1 < n and chars[i + 1] == "?":
                out.append("?")
                i += 1
                if (not exact) and last * least == 0:
                    widths[-1].empty_first = True
            quantifiable = False
            if last_group is not None:
                nested = last_group[0]
                captures = last_group[1]
                empty_first = last_group[2]
                if last == 0 and not exact:
                    if captures:
                        return None
                    if empty_first:
                        return None
                if nested and most != 0 and most != 1:
                    return None
            _js_re_fast_repeat(widths, last, least)
        elif c == "]" or c == "}":
            return None
        elif c == _JS_RE_FAST_HOLE:
            return None
        elif 0xD800 <= ord(c) <= 0xDFFF:
            return None
        elif ord(c) >= 0x10000 and not narrow:
            code = ord(c) - 0x10000
            out.append(_js_re_fast_unit_text(0xD800 + (code >> 10)))
            out.append(_js_re_fast_unit_text(0xDC00 + (code & 0x3FF)))
            quantifiable = True
            last = 1
            last_group = None
            _js_re_fast_term(widths, last, True)
        else:
            out.append(c)
            quantifiable = True
            last = 1
            last_group = None
            _js_re_fast_term(widths, last, True)
        i += 1
    if groups:
        return None
    return "".join(out)


def _js_re_fast_atoms(node):
    """FP-U's walk: the least width of `node` (at least 0), or -1 when an atom may match a
    surrogate or an astral code point (a `.`, a negated class, `\\D \\W \\S`, a code point at or
    above U+D800) or the node is one this walk does not know."""
    if isinstance(node, _JsReChar):
        return 1 if node.cp < 0xD800 else -1
    if isinstance(node, _JsReEsc):
        return 1 if node.kind in ("d", "w", "s") else -1
    if isinstance(node, _JsReClass):
        if node.negated:
            return -1
        for escape in node.escapes:
            if escape not in ("d", "w", "s"):
                return -1
        for lo, hi in node.ranges:
            if hi >= 0xD800:
                return -1
        return 1
    if isinstance(node, _JsReAssert):
        return 0
    if isinstance(node, _JsReAlt):
        total = 0
        for term in node.terms:
            width = _js_re_fast_atoms(term)
            if width < 0:
                return -1
            total += width
        return total
    if isinstance(node, _JsReDisj):
        least = -1
        for alt in node.alts:
            width = _js_re_fast_atoms(alt)
            if width < 0:
                return -1
            if least < 0 or width < least:
                least = width
        return max(least, 0)
    if isinstance(node, _JsReGroup):
        return _js_re_fast_atoms(node.body)
    if isinstance(node, _JsReLook):
        if _js_re_fast_atoms(node.body) < 0:
            return -1
        return 0
    if isinstance(node, _JsReQuant):
        width = _js_re_fast_atoms(node.body)
        if width < 0:
            return -1
        return width * node.min
    return -1


def _js_re_negated_capture(node, negated):
    """Whether `node` holds a capture group inside a negative lookaround (`negated`: it is inside one)."""
    if isinstance(node, _JsReGroup):
        if negated and node.index is not None:
            return True
        return _js_re_negated_capture(node.body, negated)
    if isinstance(node, _JsReLook):
        return _js_re_negated_capture(node.body, negated or node.negate)
    if isinstance(node, _JsReDisj):
        return any(_js_re_negated_capture(alt, negated) for alt in node.alts)
    if isinstance(node, _JsReAlt):
        return any(_js_re_negated_capture(term, negated) for term in node.terms)
    if isinstance(node, (_JsReQuant, _JsReMods)):
        return _js_re_negated_capture(node.body, negated)
    return False


def _js_regexp_fast_plan(source, flags, ast, narrow=False):
    """DR6: the `re` text (for `re.ASCII`) that answers a pattern, or `None` where the engine must.
    FP-0: flags within `g` and `i`, `i` only on an all-ASCII pattern, and the fast translator
    accepts the pattern. FP-U: flags `u` or `gu`, the translator accepts the pattern, and `ast`
    (the `u`-mode tree) has no atom that may match a surrogate or an astral code point and a
    least width of at least 1. Neither takes a capture inside a negative lookahead (CPython
    before 3.11 keeps what the failed body captured; JS answers it undefined). `narrow`: the plan of a `u`
    pattern for a subject without a surrogate (`_js_regexp_re`), whose atoms and empty matches are FP-0's."""
    unicode = "u" in flags
    for ch in flags:
        if ch not in ("guy" if narrow else "giu"):
            return None
    if len(set(flags)) != len(flags):
        return None
    ignore_case = "i" in flags
    if unicode:
        if ignore_case:
            return None
        if ast is None or not isinstance(ast, _JsReRoot) or not ast.unicode:
            return None
    elif ignore_case and not _js_regex_ascii_pattern(source):
        return None
    text = _js_regex_fast(source, narrow)
    if text is None:
        return None
    if ast is not None and _js_re_negated_capture(ast.body, False):
        return None
    if unicode and not narrow and _js_re_fast_atoms(ast.body) < 1:
        return None
    if ignore_case:
        return "(?i)" + text
    return text


# ---------------------------------------------------------------- DR5: the ECMAScript engine
#
# A port of the ECMA-262 backtracking matcher (22.2.2), run as a VM with an explicit backtrack
# stack, so no subject character and no iteration costs a Python frame (DR16). `_js_re_compile`
# turns the tree of `_js_regexp_parse` into a flat list of instruction tuples; `_js_re_run` runs it.
#
# Program: `prog[0]` is `(ncaps, nmem, from_end, literal, lead, anchored, memo)`; the instructions start at index 1 and every pc is an index
# into `prog`. Memory `mem` is one list: `mem[0 : 2 * (ncaps + 1)]` are the captures (start, end;
# -1 is undefined), then one slot per capture to hold its start while it is open, then the
# registers of the general quantifiers. Every write to `mem` goes through the undo log `undo`
# (flat `index, old` pairs); a stack entry remembers `len(undo)` and the entry's pop rolls back to it.
#
# Instructions (the VM loop spells these as integers):
#   0 MATCH                      1 CHAR unit            2 ATOM kind arg
#   3 SPLIT alt_pc               4 JMP pc               5 OPEN slot
#   6 CLOSE k slot              7 ASSERT which         8 REPEAT1 kind arg min max greedy step
#   9 INIT cnt                  10 LOOP cnt min max greedy exit_pc
#   11 ITER start cap_lo2 cap_hi2                       12 ENDITER cnt start min loop_pc zero_width
#   (`start` and `cnt` are -1 where the loop needs no start position (its body cannot be empty) or
#   no counter (no minimum, no maximum))
#   13 LOOK negate after_pc (the body follows, to the 14)   14 LOOKEND
#   15 CHARB unit, 16 ATOMB kind arg (leftwards, in a lookbehind)
#   18 CLOSEB k slot (a group closed leftwards)            19 BACKREF indices backward icase
#   20 MEMO counters after (DR19: a memo point; emitted only when `_JS_RE_MEMO_MODE` is not 0;
#   `after`: 1 when it follows a REPEAT1)
# A lookaround body is an atomic nested run of the VM (`_js_re_vm` calls itself, one level per
# nesting of the pattern); a lookbehind body is compiled leftwards: its terms in reverse order,
# every atom read backwards. A search under `u` tries every code unit, as V8 does, so a position
# inside a surrogate pair is tried: no character starts there (forward atoms fail) and none ends
# there (backward atoms fail), but a zero-width construct there can succeed.
# Atom kinds: 0 unit, 1 astral pair (u), 2 lone lead surrogate (u), 3 set, 4 dot, 5 any, 6 none,
# 7 lone trail surrogate (u), 8 a character compared by Canonicalize (`i`; arg is its canonical form).
# The backtrack stack is an `array("q")` of machine integers, 8 bytes each, with no object per entry
# (the undo log is a list: it grows and shrinks at every capture, and an array's append costs three
# times a list's). A stack entry ends in `ulen, pc * 4 + kind` (the undo length to roll back to): kind
# 0, a branch to `pc`: `pos, ulen, word`; kind 1, a greedy single character repeat at `pc` that can
# still give back down to `lo`: `lo, hi, ulen, word`; kind 2, a lazy one at `pc` that can still take
# `left` more (-1: no bound): `pos, left, ulen, word`. The two together may hold 16,000,000 entries
# (about 3.5 million iterations of `(?:a|b)*`, 180 MB at peak; V8's own stack gives out at 3-6
# million) before the run is refused; the check sits at each loop head, so it costs nothing in a
# match with no loop.

_JS_RE_STACK_CAP: _Final = 16_000_000


# DR19: 0 off, 1 auto (a run memoizes once it has popped more than 4 * (n + 1) + 64 entries), 2 always.
# The marks of a memoized run (stack tag 3, three integers each) are not counted against the ceiling;
# past this many states recorded the run stops marking and goes on unmemoized.
_JS_RE_MEMO_MODE: _Final = [1]


_JS_RE_MEMO_MAX: _Final = 2_000_000


_JS_RE_SET_MEMO: _Final = 4096


def _js_re_refuse(what):
    raise TypeError("crabpot: " + what + " is outside the subset")


class _JsReSet:
    """A character class as the engine tests it: `ranges` of `(lo, hi)` and class `escapes`
    (`dDwWsS`), `negated`; `memo` holds the answers already worked out per character."""

    __slots__ = ("negated", "ranges", "escapes", "memo", "fold", "wordx")

    def __init__(self, negated, ranges, escapes, fold=0, wordx=False):
        self.negated = negated
        self.ranges = ranges
        self.escapes = escapes
        self.memo = {}
        # 0: exact, 1: `i` (Canonicalize by upper case), 2: `iu` (simple case folding)
        self.fold = fold
        # `\w` also holds U+017F and U+212A (`iu`)
        self.wordx = wordx


def _js_re_is_word(c):
    return (97 <= c <= 122) or (65 <= c <= 90) or (48 <= c <= 57) or c == 95


def _js_re_is_word_x(c):
    """The word characters of `iu` (for `\\w`, `\\b`): the ASCII ones plus U+017F and U+212A."""
    return (
        (97 <= c <= 122) or (65 <= c <= 90) or (48 <= c <= 57) or c == 95 or c == 0x17F or c == 0x212A
    )


# DR5.7: case-insensitive matching. Without `u` Canonicalize is `toUpperCase` of one unit (kept when
# it is not one unit, or when it would turn a non-ASCII unit into an ASCII one); with `u` it is
# simple case folding. Python's `casefold` is the full folding, so a character it folds to several
# characters takes its one-character lower case, and `_JS_RE_FOLD_FIX` holds the characters where
# that is still not V8's simple fold (found by tests/dr_fold_check.rs). Those answers, and
# the categories of a group name's characters, are Unicode 17.0's (Node 26.13's) on every Python:
# `scripts/gen-unidata.py` writes them below under Python 3.15.2 (tests/dr_unidata.rs checks them
# against its `unicodedata` for every code point), and the engine decodes a table on first use only.
# simple folds `casefold` and `lower` miss
_JS_RE_FOLD_FIX: dict = {0x1FD3: 0x390, 0x1FE3: 0x3B0, 0xFB05: 0xFB06}


_JS_RE_CANON_N: dict = {}


_JS_RE_CANON_U: dict = {}


_JS_RE_CANON_MEMO = 65536


_JS_RE_INVERSE: list = [None, None]


_JS_RE_UNI: list = [None, None, None, None]


def _js_re_uni(which):
    """The table `which` of the `_unidata` submodule, decoded on first use (the Unicode 17.0 tables
    live there, loaded when the first non-ASCII fold or group name needs one): 0 and 1, the fold without and
    with `u` as `{code point: fold}`; 2 and 3, ID_Start and ID_Continue as the sorted bounds of their ranges
    (a code point is in when `bisect_right` of it is odd)."""
    table = _JS_RE_UNI[which]
    if table is None:
        table = _JS_RE_UNI[which] = _js_module_getattr("_js_unidata_table")(which)
    return table


def _js_re_canon_raw(c, unicode):
    return _js_re_uni(1 if unicode else 0).get(c, c)


def _js_re_canon(c, unicode):
    """Canonicalize (22.2.2.7.3) of the character `c` (a unit without `u`, a code point with it)."""
    if c < 128:
        if unicode:
            return c + 32 if 65 <= c <= 90 else c
        return c - 32 if 97 <= c <= 122 else c
    memo = _JS_RE_CANON_U if unicode else _JS_RE_CANON_N
    found = memo.get(c)
    if found is None:
        found = _js_re_canon_raw(c, unicode)
        if len(memo) < _JS_RE_CANON_MEMO:
            memo[c] = found
    return found


def _js_re_members(cc, unicode):
    """Every character whose Canonicalize is `cc`."""
    if cc < 128:
        if unicode:
            if 97 <= cc <= 122:
                if cc == 115:
                    return (cc, cc - 32, 0x17F)
                if cc == 107:
                    return (cc, cc - 32, 0x212A)
                return (cc, cc - 32)
            return (cc,)
        if 65 <= cc <= 90:
            return (cc, cc + 32)
        return (cc,)
    held = _JS_RE_INVERSE[1 if unicode else 0]
    if held is None:
        held = {}
        for c in range(128, 0x20000 if unicode else 0x10000):
            found = _js_re_canon_raw(c, unicode)
            if found != c:
                if found in held:
                    held[found].append(c)
                else:
                    held[found] = [c]
        _JS_RE_INVERSE[1 if unicode else 0] = held
    out = held.get(cc, ())
    if _js_re_canon(cc, unicode) == cc:
        return (cc, *out)
    return _js_b_tuple(out)


def _js_re_fold_eq(data, a, b, size, unicode):
    """Whether the `size` units at `a` and at `b` are equal after Canonicalize, character by character."""
    i = 0
    while i < size:
        x = data[a + i]
        y = data[b + i]
        wx = 1
        wy = 1
        if unicode:
            if 0xD800 <= x <= 0xDBFF and i + 1 < size and 0xDC00 <= data[a + i + 1] <= 0xDFFF:
                x = 0x10000 + ((x - 0xD800) << 10) + (data[a + i + 1] - 0xDC00)
                wx = 2
            if 0xD800 <= y <= 0xDBFF and i + 1 < size and 0xDC00 <= data[b + i + 1] <= 0xDFFF:
                y = 0x10000 + ((y - 0xD800) << 10) + (data[b + i + 1] - 0xDC00)
                wy = 2
            if wx != wy:
                return False
        if x != y and _js_re_canon(x, unicode) != _js_re_canon(y, unicode):
            return False
        i += wx
    return True


def _js_re_is_space(c):
    if c < 128:
        return c == 32 or 9 <= c <= 13
    return (
        c == 0xA0
        or c == 0x1680
        or 0x2000 <= c <= 0x200A
        or c == 0x2028
        or c == 0x2029
        or c == 0x202F
        or c == 0x205F
        or c == 0x3000
        or c == 0xFEFF
    )


def _js_re_escape_has(kind, c, wordx):
    if kind == "d":
        return 48 <= c <= 57
    if kind == "D":
        return not 48 <= c <= 57
    if kind == "w":
        return _js_re_is_word_x(c) if wordx else _js_re_is_word(c)
    if kind == "W":
        return not (_js_re_is_word_x(c) if wordx else _js_re_is_word(c))
    if kind == "s":
        return _js_re_is_space(c)
    return not _js_re_is_space(c)


def _js_re_set_raw(s, c):
    for lo, hi in s.ranges:
        if lo <= c <= hi:
            return True
    for kind in s.escapes:
        if _js_re_escape_has(kind, c, s.wordx):
            return True
    return False


def _js_re_set_has(s, c):
    """Whether the class `s` matches the character `c` (a code point under `u`, a unit without)."""
    memo = s.memo
    found = memo.get(c)
    if found is not None:
        return found
    hit = False
    if s.fold:
        unicode = s.fold == 2
        for m in _js_re_members(_js_re_canon(c, unicode), unicode):
            if _js_re_set_raw(s, m):
                hit = True
                break
    else:
        hit = _js_re_set_raw(s, c)
    found = hit != s.negated
    if len(memo) < _JS_RE_SET_MEMO:
        memo[c] = found
    return found


def _js_re_step(kind, arg, data, pos, n, unicode):
    """One single-character atom at `pos`: the position after it, or -1."""
    if pos >= n:
        return -1
    c = data[pos]
    if kind == 0:
        return pos + 1 if c == arg else -1
    if kind == 1:
        if c == arg[0] and pos + 1 < n and data[pos + 1] == arg[1]:
            return pos + 2
        return -1
    if kind == 2:
        if c == arg and not (pos + 1 < n and 0xDC00 <= data[pos + 1] <= 0xDFFF):
            return pos + 1
        return -1
    if kind == 6:
        return -1
    if kind == 7:
        if c == arg and not (pos > 0 and 0xD800 <= data[pos - 1] <= 0xDBFF):
            return pos + 1
        return -1
    w = 1
    if unicode:
        if 0xD800 <= c <= 0xDBFF:
            if pos + 1 < n:
                d = data[pos + 1]
                if 0xDC00 <= d <= 0xDFFF:
                    c = 0x10000 + ((c - 0xD800) << 10) + (d - 0xDC00)
                    w = 2
        elif 0xDC00 <= c <= 0xDFFF and pos > 0 and 0xD800 <= data[pos - 1] <= 0xDBFF:
            # inside a pair: V8 tries such a position, and no character starts there
            return -1
    if kind == 8:
        return pos + w if _js_re_canon(c, unicode) == arg else -1
    if kind == 5:
        return pos + w
    if kind == 4:
        if c == 10 or c == 13 or c == 0x2028 or c == 0x2029:
            return -1
        return pos + w
    if _js_re_set_has(arg, c):
        return pos + w
    return -1


def _js_re_step_back(kind, arg, data, pos, n, unicode):
    """One single-character atom ending at `pos` (a lookbehind reads leftwards): the position
    before it, or -1."""
    if pos <= 0:
        return -1
    c = data[pos - 1]
    if kind == 0:
        return pos - 1 if c == arg else -1
    if kind == 1:
        if c == arg[1] and pos >= 2 and data[pos - 2] == arg[0]:
            return pos - 2
        return -1
    if kind == 2:
        if c == arg and not (pos < n and 0xDC00 <= data[pos] <= 0xDFFF):
            return pos - 1
        return -1
    if kind == 6:
        return -1
    if kind == 7:
        if c == arg and not (pos >= 2 and 0xD800 <= data[pos - 2] <= 0xDBFF):
            return pos - 1
        return -1
    w = 1
    if unicode:
        if 0xDC00 <= c <= 0xDFFF:
            if pos >= 2:
                d = data[pos - 2]
                if 0xD800 <= d <= 0xDBFF:
                    c = 0x10000 + ((d - 0xD800) << 10) + (c - 0xDC00)
                    w = 2
        elif 0xD800 <= c <= 0xDBFF and pos < n and 0xDC00 <= data[pos] <= 0xDFFF:
            # inside a pair
            return -1
    if kind == 8:
        return pos - w if _js_re_canon(c, unicode) == arg else -1
    if kind == 5:
        return pos - w
    if kind == 4:
        if c == 10 or c == 13 or c == 0x2028 or c == 0x2029:
            return -1
        return pos - w
    if _js_re_set_has(arg, c):
        return pos - w
    return -1


class _JsReCompiler:
    """The state of one `_js_re_compile`: the instructions so far and the memory slots handed out."""

    __slots__ = ("code", "nmem", "capbase", "unicode", "multiline", "dotall", "back", "names", "open", "depth", "icase", "backref", "emit", "points", "counters")

    def __init__(self, ncaps, unicode, multiline, dotall, names, icase, emit):
        self.icase = icase
        self.emit = emit
        self.points = []
        self.counters = []
        self.back = False
        self.backref = False
        self.names = names
        self.open = []
        self.depth = 0
        self.code = [None]
        self.capbase = 2 * (ncaps + 1)
        self.nmem = self.capbase + ncaps
        self.unicode = unicode
        self.multiline = multiline
        self.dotall = dotall

    def slot(self):
        self.nmem += 1
        return self.nmem - 1

    def atom(self, node):
        """`(kind, arg)` when `node` is a single-character atom, else `None`."""
        if isinstance(node, _JsReChar):
            cp = node.cp
            if cp > 0xFFFF:
                if not self.unicode:
                    _js_re_refuse("a RegExp pattern character beyond the code units")
                code = cp - 0x10000
                if self.icase:
                    return (8, _js_re_canon(cp, True))
                return (1, (0xD800 + (code >> 10), 0xDC00 + (code & 0x3FF)))
            if self.unicode and 0xD800 <= cp <= 0xDBFF:
                return (2, cp)
            if self.unicode and 0xDC00 <= cp <= 0xDFFF:
                return (7, cp)
            if self.icase and (cp >= 128 or 65 <= cp <= 90 or 97 <= cp <= 122) and not 0xD800 <= cp <= 0xDFFF:
                return (8, _js_re_canon(cp, self.unicode))
            return (0, cp)
        if isinstance(node, _JsReDot):
            return (5 if self.dotall else 4, None)
        if isinstance(node, _JsReEsc):
            return (3, _JsReSet(False, [], [node.kind], 0, self.unicode and self.icase))
        if isinstance(node, _JsReClass):
            if not node.ranges and not node.escapes:
                return (5, None) if node.negated else (6, None)
            fold = 0
            if self.icase and node.ranges:
                fold = 2 if self.unicode else 1
            return (3, _JsReSet(node.negated, list(node.ranges), list(node.escapes), fold, self.unicode and self.icase))
        return None

    def width(self, kind):
        """The width of every match of an atom kind in units, 0 when it varies."""
        if kind == 1:
            return 2
        if kind == 0 or kind == 2 or kind == 7 or not self.unicode:
            return 1
        return 0

    def disjunction(self, disj):
        alts = disj.alts
        if len(alts) == 1:
            self.alternative(alts[0])
            return
        jumps = []
        last = len(alts) - 1
        for i in range(len(alts)):
            if i < last:
                split = len(self.code)
                self.code.append(None)
                self.alternative(alts[i])
                jumps.append(len(self.code))
                self.code.append(None)
                self.code[split] = (3, len(self.code))
            else:
                self.alternative(alts[i])
        end = len(self.code)
        for at in jumps:
            self.code[at] = (4, end)

    def alternative(self, alt):
        terms = alt.terms
        if self.back:
            terms = terms[::-1]
        for term in terms:
            self.term(term)

    def term(self, node):
        code = self.code
        if isinstance(node, _JsReAssert):
            kind = node.kind
            if kind == "^":
                which = 1 if self.multiline else 0
            elif kind == "$":
                which = 3 if self.multiline else 2
            elif kind == "b":
                which = 6 if self.unicode and self.icase else 4
            else:
                which = 7 if self.unicode and self.icase else 5
            code.append((7, which))
        elif isinstance(node, _JsReGroup):
            if node.index is None:
                self.disjunction(node.body)
            else:
                slot = self.capbase + node.index - 1
                code.append((5, slot))
                self.open.append(node.index)
                self.disjunction(node.body)
                self.open.pop()
                code.append((18 if self.back else 6, node.index, slot))
        elif isinstance(node, _JsReQuant):
            self.quantifier(node)
        elif isinstance(node, _JsReLook):
            # An atomic sub-run: the body (compiled leftwards for a lookbehind) ends in LOOKEND.
            at = len(code)
            code.append(None)
            saved = self.back
            self.back = node.behind
            self.depth += 1
            self.disjunction(node.body)
            self.depth -= 1
            self.back = saved
            code.append((14,))
            code[at] = (13, node.negate, len(code))
        elif isinstance(node, _JsReBackref):
            if node.name is None:
                indices = (node.index,)
            else:
                indices = _js_b_tuple(self.names[node.name])
            inside = [idx in self.open for idx in indices]
            if all(inside):
                # A group is not set until it closes, so a reference from inside it is empty (and
                # V8 does not test the pair position for it, as it does for any other backreference).
                pass
            elif any(inside):
                _js_re_refuse("a RegExp backreference to a name from inside one of its groups")
            else:
                self.backref = True
                code.append((19, indices, self.back, self.icase))
        elif isinstance(node, _JsReMods):
            multiline = self.multiline
            dotall = self.dotall
            icase = self.icase
            if "i" in node.add:
                self.icase = True
            if "i" in node.remove:
                self.icase = False
            if "m" in node.add:
                self.multiline = True
            if "m" in node.remove:
                self.multiline = False
            if "s" in node.add:
                self.dotall = True
            if "s" in node.remove:
                self.dotall = False
            self.disjunction(node.body)
            self.multiline = multiline
            self.dotall = dotall
            self.icase = icase
        else:
            found = self.atom(node)
            if found is None:
                _js_re_refuse("this RegExp syntax")
            if self.back:
                if found[0] == 0:
                    code.append((15, found[1]))
                else:
                    code.append((16, found[0], found[1]))
            elif found[0] == 0:
                code.append((1, found[1]))
            else:
                code.append((2, found[0], found[1]))

    def quantifier(self, q):
        code = self.code
        mx = -1 if q.max is None else q.max
        if mx == 0:
            return
        body = q.body
        found = None if self.back else self.atom(body)
        if found is not None:
            code.append((8, found[0], found[1], q.min, mx, q.greedy, self.width(found[0])))
            if self.emit and q.min != mx:
                self.points.append(len(code))
                code.append((20, 1))
            return
        if q.min == 1 and mx == 1:
            self.term(body)
            return
        cnt = self.slot()
        empty = _js_re_empty(body)
        counted = q.min > 0 or mx > 0
        start = self.slot() if empty else -1
        if counted:
            code.append((9, cnt))
            self.counters.append((cnt, mx if mx >= 0 else q.min))
        head = len(code)
        if self.emit:
            self.points.append(head)
            code.append((20,))
        loop = len(code)
        code.append(None)
        if empty or q.cap_hi > q.cap_lo:
            code.append((11, start, 2 * q.cap_lo, 2 * q.cap_hi))
        self.term(body)
        code.append((12, cnt if counted else -1, start, q.min, head, empty == 2))
        code[loop] = (10, cnt, q.min, mx, q.greedy, len(code))


def _js_re_empty(node):
    """Whether `node` can match the empty string: 0 never, 1 maybe, 2 only the empty string and the
    same way every time it runs at one position (assertions and lookarounds, alone or in single
    alternative groups), so that a counted loop over it needs one iteration, not millions."""
    if isinstance(node, _JsReAssert) or isinstance(node, _JsReLook):
        return 2
    if isinstance(node, _JsReBackref):
        return 1
    if isinstance(node, _JsReGroup) or isinstance(node, _JsReMods):
        return _js_re_empty(node.body)
    if isinstance(node, _JsReDisj):
        found = [_js_re_empty(alt) for alt in node.alts]
        return found[0] if len(found) == 1 else int(any(found))
    if isinstance(node, _JsReAlt):
        found = [_js_re_empty(term) for term in node.terms]
        return 0 if 0 in found else (2 if 1 not in found else 1)
    if isinstance(node, _JsReQuant):
        return int(node.min == 0 or _js_re_empty(node.body) > 0)
    return 0


def _js_re_literal(node):
    """A BMP character that every match of `node` holds (-1: none known): a character of the
    alternative itself, of a group or of a repeat that runs at least once."""
    if isinstance(node, _JsReChar):
        return node.cp if node.cp < 0xD800 or 0xDFFF < node.cp < 0x10000 else -1
    if isinstance(node, _JsReDisj):
        return _js_re_literal(node.alts[0]) if len(node.alts) == 1 else -1
    if isinstance(node, _JsReAlt):
        found = -1
        for term in node.terms:
            found = max(found, _js_re_literal(term))
        return found
    if isinstance(node, _JsReGroup) or (isinstance(node, _JsReQuant) and node.min > 0):
        return _js_re_literal(node.body)
    return -1


def _js_re_stale(node, state, icase):
    """V8 (Node 26.13) parses a bracket class, `\\w` and `\\W` of a `u` pattern with a flag i that is
    not the one in force, after a modifier group that changed i has closed and until the next group
    opens, in both directions: `(?-i:a)[b]` does not match `aB` under `iu`, `(?i:a)\\w` matches `aK`
    under `u`. The exact rule is not known, so a class, `\\w` or `\\W` in that state refuses. It is
    read in source order, so it is checked on the tree (a lookbehind compiles leftwards)."""
    if isinstance(node, _JsReDisj):
        for alt in node.alts:
            _js_re_stale(alt, state, icase)
    elif isinstance(node, _JsReAlt):
        for term in node.terms:
            _js_re_stale(term, state, icase)
    elif isinstance(node, _JsReQuant):
        _js_re_stale(node.body, state, icase)
    elif isinstance(node, _JsReGroup) or isinstance(node, _JsReLook):
        state[0] = False
        _js_re_stale(node.body, state, icase)
    elif isinstance(node, _JsReMods):
        state[0] = False
        inner = ("i" in node.add) or (icase and "i" not in node.remove)
        _js_re_stale(node.body, state, inner)
        if inner != icase:
            state[0] = True
    elif state[0] and (
        isinstance(node, _JsReClass) or (isinstance(node, _JsReEsc) and (node.kind == "w" or node.kind == "W"))
    ):
        _js_re_refuse("a u RegExp class or word escape after a modifier group that changes the flag i")


def _js_re_plain_literal(body):
    """Whether a modifier group's body is a run of literal characters (none quantified, and no
    class, escape class, dot, assertion, group, nested modifier group, lookaround or back
    reference). A nested modifier group is not accepted: V8's tiers disagree on it (DR-T14F1 I1)."""
    if not isinstance(body, _JsReDisj) or len(body.alts) != 1:
        return False
    for term in body.alts[0].terms:
        if not isinstance(term, _JsReChar):
            return False
    return True


def _js_re_tiers(node, icase, shelter):
    """V8's regexp tiers (the interpreter, the optimizing and the unoptimized code generators:
    `--regexp-interpret-all`, `--regexp-tier-up-ticks`, `--no-regexp-optimization`) answer
    differently, on the same pattern and subject, when a modifier group changes the flag i
    (`(?i:` while i is off, `(?-i:` while it is on): `/(?i:\\b)(.)\\1/u.exec("aA")` is `null`
    in the default tier and `["aA","a"]` in the unoptimized one, and V8 picks the tier by the
    pattern's size and age, so Node has no single answer. No other disagreement was found in
    1.68 million generated cases without a modifier group and 66,620 patterns whose modifier
    groups leave i alone, in 7 tier settings, nor for a modifier group that changes i around literal
    characters only (no nested group), unquantified, outside a capture, a lookaround and a
    quantified group (the evidence is empirical, not a proof; docs/adlc/dr-test262.md has the counts
    and what they do not show). Any other modifier group that changes i refuses at construction."""
    if isinstance(node, _JsReDisj):
        for alt in node.alts:
            _js_re_tiers(alt, icase, shelter)
    elif isinstance(node, _JsReAlt):
        for term in node.terms:
            _js_re_tiers(term, icase, shelter)
    elif isinstance(node, _JsReQuant):
        _js_re_tiers(node.body, icase, False)
    elif isinstance(node, _JsReGroup):
        _js_re_tiers(node.body, icase, shelter and node.index is None)
    elif isinstance(node, _JsReLook):
        _js_re_tiers(node.body, icase, False)
    elif isinstance(node, _JsReMods):
        inner = ("i" in node.add) or (icase and "i" not in node.remove)
        if inner != icase and not (shelter and _js_re_plain_literal(node.body)):
            _js_re_refuse(
                "a RegExp modifier group that changes the flag i around anything but literal characters"
                " (V8's regexp tiers answer it differently)"
            )
        _js_re_tiers(node.body, inner, shelter)


def _js_re_scope(node):
    """DR19.1: whether memoization applies: no back reference and no lookaround (so no backward
    instruction) anywhere in `node`."""
    if isinstance(node, _JsReBackref) or isinstance(node, _JsReLook):
        return False
    if isinstance(node, _JsReDisj):
        for alt in node.alts:
            if not _js_re_scope(alt):
                return False
    elif isinstance(node, _JsReAlt):
        for term in node.terms:
            if not _js_re_scope(term):
                return False
    elif isinstance(node, _JsReGroup) or isinstance(node, _JsReMods) or isinstance(node, _JsReQuant):
        return _js_re_scope(node.body)
    return True


def _js_re_v8_longest(node, unicode):
    """V8's count (Node 26.13) of the longest match of `node` in code units, saturating at its kInfinity
    (`_JS_RE_INFINITY`): exact, but a bracket class under `u` (not `[^]`) counts one unit even where it
    can match an astral character (`.`, `[^]` and every class escape outside a class count two). A zero-width
    quantified term counts 0, a back reference kInfinity."""
    if isinstance(node, _JsReChar):
        return 2 if node.cp > 0xFFFF else 1
    if isinstance(node, _JsReDot):
        return 2 if unicode else 1
    if isinstance(node, _JsReEsc):
        return 2 if unicode else 1
    if isinstance(node, _JsReClass):
        return 2 if unicode and node.negated and not node.ranges and not node.escapes else 1
    if isinstance(node, (_JsReGroup, _JsReMods)):
        return _js_re_v8_longest(node.body, unicode)
    if isinstance(node, _JsReDisj):
        return max(_js_re_v8_longest(alt, unicode) for alt in node.alts)
    if isinstance(node, _JsReAlt):
        total = 0
        for term in node.terms:
            total = min(total + _js_re_v8_longest(term, unicode), _JS_RE_INFINITY)
        return total
    if isinstance(node, _JsReQuant):
        body = _js_re_v8_longest(node.body, unicode)
        most = _JS_RE_INFINITY if node.max is None else node.max
        if body == 0 or most == 0:
            return 0
        return _JS_RE_INFINITY if body > _JS_RE_INFINITY // most else body * most
    if isinstance(node, _JsReBackref):
        return _JS_RE_INFINITY
    return 0


def _js_re_v8_anchored(node, end, multiline, unicode):
    """V8's IsAnchoredAtEnd (`end`) or IsAnchoredAtStart of `node`: a `$` (`^`) outside multiline mode;
    a group whose body is; a disjunction whose every alternative is; an alternative whose last (first)
    term that is anchored comes before any term that can match a character. A quantified zero-width
    term is its body (dropped when its minimum is 0, as V8's parser does); a positive lookahead is
    anchored at the start only; anything else is not."""
    if isinstance(node, _JsReAssert):
        return not multiline and node.kind == ("$" if end else "^")
    if isinstance(node, _JsReGroup):
        return _js_re_v8_anchored(node.body, end, multiline, unicode)
    if isinstance(node, _JsReMods):
        if "m" in node.add:
            multiline = True
        if "m" in node.remove:
            multiline = False
        return _js_re_v8_anchored(node.body, end, multiline, unicode)
    if isinstance(node, _JsReLook):
        if end or node.behind or node.negate:
            return False
        return _js_re_v8_anchored(node.body, end, multiline, unicode)
    if isinstance(node, _JsReDisj):
        return all(_js_re_v8_anchored(alt, end, multiline, unicode) for alt in node.alts)
    if isinstance(node, _JsReAlt):
        for term in reversed(node.terms) if end else node.terms:
            if isinstance(term, _JsReQuant) and _js_re_v8_longest(term.body, unicode) == 0:
                if term.min == 0:
                    continue
                term = term.body
            if _js_re_v8_anchored(term, end, multiline, unicode):
                return True
            if _js_re_v8_longest(term, unicode) > 0:
                return False
        return False
    return False


def _js_re_v8_from_end(ast, flags, wide):
    """V8 (Node 26.13) starts the search of a regexp anchored at the end and not
    at the start (not sticky) no earlier than the subject's length less V8's count of its longest match
    (`_js_re_v8_longest`), when that count is below 1024 and the pattern's source has no code unit above
    U+00FF (`wide`): `/[^a]$/u.exec("\\u{1F600}")` is `null` there, `/[^\\u0100a]$/u` answers. Under `u`
    the count can be short (a bracket class that matches an astral character), so the start changes the
    answer: the count, or `None` where it does not. Without `u` the count is exact, so it is `None`."""
    if not ast.unicode or "y" in flags or wide:
        return None
    multiline = "m" in flags
    if not _js_re_v8_anchored(ast.body, True, multiline, True):
        return None
    if _js_re_v8_anchored(ast.body, False, multiline, True):
        return None
    longest = _js_re_v8_longest(ast.body, True)
    return longest if longest < 1024 else None


def _js_re_compile(ast, flags, wide=False):
    """DR5: the instructions of a parsed pattern under `flags` (as `_js_regexp_flags` answers them).
    What the engine does not do yet is refused, loudly. `wide`: the source has a code unit above U+00FF
    (`_js_re_v8_from_end`)."""
    scope = _js_re_scope(ast.body)
    compiler = _JsReCompiler(
        ast.ncaps, ast.unicode, "m" in flags, "s" in flags, ast.names, "i" in flags,
        scope and _JS_RE_MEMO_MODE[0] != 0,
    )
    try:
        _js_re_tiers(ast.body, "i" in flags, True)
        if ast.unicode:
            _js_re_stale(ast.body, [False], "i" in flags)
        compiler.disjunction(ast.body)
    except _js_b_RecursionError:
        _js_re_refuse("a RegExp nested this deeply")
    compiler.code.append((0,))
    # Where V8 starts the search (`_js_re_v8_from_end`): `(count, g)`, else False. Under `g` a
    # start inside a surrogate pair then steps back to the pair's start, as from a lastIndex there.
    longest = _js_re_v8_from_end(ast, flags, wide)
    from_end = False if longest is None else (longest, "g" in flags)
    code = compiler.code
    # What the search may skip, each exact: , a character every match holds (none under ,
    # which matches its other cases); , the pc of a greedy unbounded single character repeat
    # that starts the program (after capture openings) when no backreference reads a capture, so that
    # a failed attempt at  fails at every position its run covers; , a  (no ) that
    # starts the one alternative.
    literal = -1 if "i" in flags else _js_re_literal(ast.body)
    lead = 1
    while code[lead][0] == 5:
        lead += 1
    if code[lead][0] != 8 or code[lead][4] >= 0 or not code[lead][5] or compiler.backref:
        lead = 0
    alts = ast.body.alts
    anchored = len(alts) == 1 and bool(alts[0].terms) and "m" not in flags
    anchored = anchored and isinstance(alts[0].terms[0], _JsReAssert) and alts[0].terms[0].kind == "^"
    # DR19.2-3: the memo points (`points`: pcs of MEMO instructions, none while the mode is 0) and
    # the control part of `mem` their states hold: each counter with the bound it saturates at.
    # `None`: out of scope.
    memo = None
    if scope:
        counters = _js_b_tuple(compiler.counters)
        for point in compiler.points:
            code[point] = (20, counters, len(code[point]) - 1)
        memo = (_js_b_tuple(compiler.points), counters)
    code[0] = (ast.ncaps, compiler.nmem, from_end, literal, lead, anchored, memo)
    return code


_JS_RE_DATA_LAST: _Final = [(None, None, False)]


def _js_re_data(units):
    """The code units of the subject as integers and whether it holds a surrogate (the last one is
    kept, so a `g` loop does not redo it at every call): `(units, data, surrogate)`. The
    triple is built in locals and published whole, so a thread never reads another subject's data."""
    held = _JS_RE_DATA_LAST[0]
    if held[0] is not units:
        held = (units, list(_js_b_map(ord, units)), _JS_SURROGATE.search(units) is not None)
        _JS_RE_DATA_LAST[0] = held
    return held


def _js_re_span(kind, arg, data, p, stop, n, unicode):
    """The end of the run of the one-unit atom `(kind, arg)` that starts at `p`, up to `stop`."""
    if kind == 5:
        return stop
    if kind == 0:
        while p < stop and data[p] == arg:
            p += 1
    elif kind == 3:
        memo = arg.memo
        while p < stop:
            c = data[p]
            found = memo.get(c)
            if found is None:
                found = _js_re_set_has(arg, c)
            if not found:
                break
            p += 1
    else:
        while p < stop:
            q = _js_re_step(kind, arg, data, p, n, unicode)
            if q < 0:
                break
            p = q
    return p


def _js_re_run(prog, units, start, sticky, unicode):
    """RegExpBuiltinExec's search over `units` from `start`: the flat captures
    `[start0, end0, start1, end1, ...]` (-1: undefined) of the first match, or `None`. `sticky`
    tries `start` only. The search steps one unit, or one code point under `unicode`."""
    ncaps, nmem, from_end, literal, lead, anchored, memo = prog[0]
    held = _js_re_data(units)
    data = held[1]
    flat = not (unicode and held[2])
    if literal >= 0 and units.find(chr(literal), start) < 0:
        return None
    template = [-1] * (2 * (ncaps + 1)) + [0] * (nmem - 2 * (ncaps + 1))
    undo = []
    n = len(data)
    at = start
    back = True
    if from_end and not flat and at < n - from_end[0]:
        at = n - from_end[0]
        back = from_end[1]
    # DR19.4: the states that failed, over every start position of this run
    # (`-1` holds the entries popped so far, the kept floors sit at keys below `-1`)
    recorded = None
    if memo is not None and memo[0] and _JS_RE_MEMO_MODE[0] != 0:
        recorded = {-1: 1 << 40 if _JS_RE_MEMO_MODE[0] == 2 else 0}
    if back and unicode and 0 < at < n and 0xD800 <= data[at - 1] <= 0xDBFF and 0xDC00 <= data[at] <= 0xDFFF:
        # lastIndex inside a pair: V8 tries the pair's start first and then this position
        caps = _js_re_attempt(prog, data, n, at - 1, unicode, flat, template, undo, recorded)
        if caps is not None:
            return caps
    first = prog[1][1] if prog[1][0] == 1 and not sticky else -1
    while at <= n:
        if first >= 0:
            at = units.find(chr(first), at)
            if at < 0:
                return None
        caps = _js_re_attempt(prog, data, n, at, unicode, flat, template, undo, recorded)
        if caps is not None or sticky or anchored:
            return caps
        if lead and flat:
            ins = prog[lead]
            at = _js_re_span(ins[1], ins[2], data, at, n, n, unicode)
        at += 1
    return None


def _js_re_attempt(prog, data, n, pos, unicode, flat, template, undo, recorded):
    """One match attempt at `pos`: the captures, or `None`."""
    mem = template[:]
    end = _js_re_vm(prog, data, n, pos, 1, unicode, flat, mem, undo, recorded)
    if end < 0:
        return None
    caps = mem[: 2 * (prog[0][0] + 1)]
    caps[0] = pos
    caps[1] = end
    return caps


def _js_re_vm(prog, data, n, pos, pc, unicode, flat, mem, undo, recorded):
    """Runs the program from `pc` at `pos` over the shared `mem` and `undo` until MATCH or LOOKEND:
    the position there, or -1 (every write of the run is then rolled back). `flat`: no surrogate in
    `data` (or no `u`), so every atom is one unit wide. A lookaround body is one nested call (its
    nesting is the pattern's, never the subject's). `recorded` (DR19): the set of failed states
    of the run, or `None` to run unmemoized; a MEMO instruction pushes a mark (stack tag 3, `0, ulen,
    pc * 4 + 3`, its state key on `keys`) at a state not yet recorded and fails at one that is. The
    mark is popped only when its whole subtree has failed, and then the state is recorded. The
    ceiling `limit` leaves the marks out. Memoization starts once the run has popped more than
    `thr` entries (`pops`, kept in `recorded` across the attempts of the run). `floors`: see MEMO."""
    stack = _js_arraylib.array("q")
    base = len(undo)
    pops = 0
    thr = 1 << 62
    if recorded is not None:
        pops = recorded[-1]
        thr = 4 * n + 68
    cap = _JS_RE_STACK_CAP
    limit = cap
    marks = 0
    keys = []
    while True:
        ins = prog[pc]
        op = ins[0]
        # CHAR
        if op == 1:
            if pos < n and data[pos] == ins[1]:
                pos += 1
                pc += 1
                continue
        # ATOM
        elif op == 2:
            q = _js_re_step(ins[1], ins[2], data, pos, n, unicode)
            if q >= 0:
                pos = q
                pc += 1
                continue
        # REPEAT1
        elif op == 8:
            kind = ins[1]
            arg = ins[2]
            mn = ins[3]
            mx = ins[4]
            p = pos
            cnt = 0
            if ins[5]:
                if (ins[6] or flat) == 1:
                    p = n if mx < 0 or pos + mx > n else pos + mx
                    run = None
                    if pops > thr and mx < 0:
                        # an unbounded repeat keeps the last run it scanned, `(start, end)`: the
                        # end is the same from any position inside it, and a scan from below
                        # it stops where the run starts
                        run = recorded.get(-(1 << 60) - pc)
                    if run is not None and run[0] <= pos <= run[1]:
                        p = run[1]
                    else:
                        if run is not None and pos < run[0]:
                            p = run[0]
                        stop = p
                        if kind == 0:
                            p = pos
                            while p < stop and data[p] == arg:
                                p += 1
                        elif kind != 5:
                            p = _js_re_span(kind, arg, data, pos, p, n, unicode)
                        if run is not None and pos < run[0] and p == run[0]:
                            p = run[1]
                        if pops > thr and mx < 0:
                            recorded[-(1 << 60) - pc] = (pos, p)
                    lo = pos + mn
                    if pops > thr and p > lo and prog[pc + 1][0] == 20 and prog[pc + 1][2]:
                        # every position of a stretch is known to fail at the MEMO that follows
                        # (with these counters); when the stretch holds this run's end, the
                        # give-back starts below it
                        ctl = 0
                        for slot, bound in prog[pc + 1][1]:
                            k = mem[slot]
                            ctl = ctl * (bound + 1) + (k if k < bound else bound)
                        floor = -2 - 2 * (ctl * len(prog) + pc + 1)
                        k = recorded.get(floor, p + 1)
                        if k <= p <= recorded.get(floor - 1, -2):
                            p = k - 1 if k - 1 > lo else lo
                    cnt = p - pos
                else:
                    lo = pos
                    while mx < 0 or cnt < mx:
                        q = _js_re_step(kind, arg, data, p, n, unicode)
                        if q < 0:
                            break
                        p = q
                        cnt += 1
                        if cnt == mn:
                            lo = p
                if cnt >= mn:
                    if p > lo:
                        stack.extend((lo, p, len(undo), pc << 2 | 1))
                    pos = p
                    pc += 1
                    continue
            else:
                while cnt < mn:
                    q = _js_re_step(kind, arg, data, p, n, unicode)
                    if q < 0:
                        break
                    p = q
                    cnt += 1
                if cnt == mn:
                    if mx < 0 or mx > mn:
                        stack.extend((p, -1 if mx < 0 else mx - mn, len(undo), pc << 2 | 2))
                    pos = p
                    pc += 1
                    continue
        # SPLIT
        elif op == 3:
            if len(stack) + len(undo) > limit:
                _js_re_refuse("a RegExp that backtracks this deep")
            stack.extend((pos, len(undo), ins[1] << 2))
            pc += 1
            continue
        # LOOP
        elif op == 10:
            k = mem[ins[1]]
            if ins[3] >= 0 and k >= ins[3]:
                pc = ins[5]
            elif k < ins[2]:
                # a required iteration writes to the undo log even when it matches empty, so a
                # count of billions is stopped here and not run to the end
                if len(undo) > cap:
                    _js_re_refuse("a RegExp that backtracks this deep")
                pc += 1
            else:
                if len(stack) + len(undo) > limit:
                    _js_re_refuse("a RegExp that backtracks this deep")
                if ins[4]:
                    stack.extend((pos, len(undo), ins[5] << 2))
                    pc += 1
                else:
                    stack.extend((pos, len(undo), pc + 1 << 2))
                    pc = ins[5]
            continue
        # ITER
        elif op == 11:
            slot = ins[1]
            if slot >= 0:
                undo.append(slot)
                undo.append(mem[slot])
                mem[slot] = pos
            for idx in range(ins[2], ins[3]):
                if mem[idx] != -1:
                    undo.append(idx)
                    undo.append(mem[idx])
                    mem[idx] = -1
            pc += 1
            continue
        # ENDITER
        elif op == 12:
            k = ins[1]
            if ins[2] >= 0 and pos == mem[ins[2]]:
                # an empty iteration fails once the minimum is met; before that, a body that can
                # only be empty makes every iteration left just as empty
                if k < 0 or mem[k] >= ins[3]:
                    k = -2
                elif ins[5]:
                    undo.append(k)
                    undo.append(mem[k])
                    mem[k] = ins[3] - 1
            if k != -2:
                if k >= 0:
                    undo.append(k)
                    undo.append(mem[k])
                    mem[k] += 1
                pc = ins[4]
                continue
        # MEMO
        elif op == 20:
            if pops <= thr:
                pc += 1
                continue
            ctl = 0
            for slot, bound in ins[1]:
                k = mem[slot]
                ctl = ctl * (bound + 1) + (k if k < bound else bound)
            key = (ctl * len(prog) + pc) * (n + 1) + pos
            if key not in recorded:
                if len(recorded) + marks < _JS_RE_MEMO_MAX:
                    keys.append(key)
                    stack.extend((0, len(undo), pc << 2 | 3))
                    marks += 1
                    limit += 3
                pc += 1
                continue
        # OPEN
        elif op == 5:
            slot = ins[1]
            undo.append(slot)
            undo.append(mem[slot])
            mem[slot] = pos
            pc += 1
            continue
        # CLOSE
        elif op == 6:
            k2 = 2 * ins[1]
            undo.append(k2)
            undo.append(mem[k2])
            undo.append(k2 + 1)
            undo.append(mem[k2 + 1])
            mem[k2] = mem[ins[2]]
            mem[k2 + 1] = pos
            pc += 1
            continue
        # JMP
        elif op == 4:
            pc = ins[1]
            continue
        # ASSERT
        elif op == 7:
            which = ins[1]
            if which == 0:
                ok = pos == 0
            elif which == 2:
                ok = pos == n
            elif which == 1:
                ok = pos == 0 or data[pos - 1] in _JS_RE_LINE_END
            elif which == 3:
                ok = pos == n or data[pos] in _JS_RE_LINE_END
            elif which < 6:
                before = pos > 0 and _js_re_is_word(data[pos - 1])
                after = pos < n and _js_re_is_word(data[pos])
                ok = (before != after) if which == 4 else (before == after)
            else:
                before = pos > 0 and _js_re_is_word_x(data[pos - 1])
                after = pos < n and _js_re_is_word_x(data[pos])
                ok = (before != after) if which == 6 else (before == after)
            if ok:
                pc += 1
                continue
        # INIT
        elif op == 9:
            slot = ins[1]
            undo.append(slot)
            undo.append(mem[slot])
            mem[slot] = 0
            pc += 1
            continue
        # LOOK
        elif op == 13:
            mark = len(undo)
            try:
                found = _js_re_vm(prog, data, n, pos, pc + 1, unicode, flat, mem, undo, None)
            except _js_b_RecursionError:
                _js_re_refuse("a RegExp with lookarounds nested this deeply")
            if ins[1]:
                if found < 0:
                    pc = ins[2]
                    continue
                while len(undo) > mark:
                    old = undo.pop()
                    mem[undo.pop()] = old
            elif found >= 0:
                pc = ins[2]
                continue
        # CHARB
        elif op == 15:
            if pos > 0 and data[pos - 1] == ins[1]:
                pos -= 1
                pc += 1
                continue
        # ATOMB
        elif op == 16:
            q = _js_re_step_back(ins[1], ins[2], data, pos, n, unicode)
            if q >= 0:
                pos = q
                pc += 1
                continue
        # CLOSEB: a group closed leftwards ends at the position it opened at
        elif op == 18:
            k2 = 2 * ins[1]
            undo.append(k2)
            undo.append(mem[k2])
            undo.append(k2 + 1)
            undo.append(mem[k2 + 1])
            mem[k2] = pos
            mem[k2 + 1] = mem[ins[2]]
            pc += 1
            continue
        # BACKREF
        elif op == 19:
            # Under `u` V8 fails a backreference that starts or ends inside a surrogate pair,
            # an empty one too.
            if unicode and 0 < pos < n and 0xD800 <= data[pos - 1] <= 0xDBFF and 0xDC00 <= data[pos] <= 0xDFFF:
                pass
            else:
                k = -1
                for idx in ins[1]:
                    if mem[2 * idx] != -1:
                        k = idx
                        break
                if k < 0:
                    pc += 1
                    continue
                s = mem[2 * k]
                e = mem[2 * k + 1]
                size = e - s
                if ins[2]:
                    to = pos - size
                    ok = to >= 0 and (
                        _js_re_fold_eq(data, to, s, size, unicode) if ins[3] else data[to:pos] == data[s:e]
                    )
                else:
                    to = pos + size
                    ok = to <= n and (
                        _js_re_fold_eq(data, pos, s, size, unicode) if ins[3] else data[pos:to] == data[s:e]
                    )
                if ok and not (
                    unicode and 0 < to < n and 0xD800 <= data[to - 1] <= 0xDBFF and 0xDC00 <= data[to] <= 0xDFFF
                ):
                    pos = to
                    pc += 1
                    continue
        # MATCH or LOOKEND
        else:
            return pos
        # the instruction failed: take the latest choice
        while True:
            if not stack:
                while len(undo) > base:
                    old = undo.pop()
                    mem[undo.pop()] = old
                if recorded is not None:
                    recorded[-1] = pops
                return -1
            top = stack[-1]
            ulen = stack[-2]
            while len(undo) > ulen:
                old = undo.pop()
                mem[undo.pop()] = old
            pc = top >> 2
            kind = top & 3
            if kind == 0:
                pops += 1
                pos = stack[-3]
                del stack[-3:]
                break
            if kind == 3:
                # the state's whole subtree has failed
                key = keys.pop()
                recorded[key] = 1
                if prog[pc][2]:
                    # after a REPEAT1: `recorded[floor]`, `recorded[floor - 1]` are the ends of one
                    # stretch of positions all recorded for this pc and these counters
                    low = key % (n + 1)
                    floor = -2 - 2 * (key // (n + 1))
                    k = recorded.get(floor, 0)
                    if low == k - 1 and recorded[floor - 1] >= k:
                        k = low
                    elif low < k or low > recorded.get(floor - 1, -2):
                        k = low
                        recorded[floor - 1] = low
                    else:
                        k = -1
                    if k >= 0:
                        while k > 0 and key - low + k - 1 in recorded:
                            k -= 1
                        recorded[floor] = k
                del stack[-3:]
                marks -= 1
                limit -= 3
                continue
            pops += 1
            ins = prog[pc]
            pc += 1
            if kind == 1:
                step = ins[6] or flat
                new = stack[-3] - (step or 1)
                if not step and new - 1 >= stack[-4] and 0xDC00 <= data[new] <= 0xDFFF and 0xD800 <= data[new - 1] <= 0xDBFF:
                    new -= 1
                if new <= stack[-4]:
                    del stack[-4:]
                else:
                    stack[-3] = new
                pos = new
                break
            q = _js_re_step(ins[1], ins[2], data, stack[-4], n, unicode)
            if q < 0:
                del stack[-4:]
                continue
            left = stack[-3]
            if left == 1:
                del stack[-4:]
            else:
                stack[-4] = q
                if left > 0:
                    stack[-3] = left - 1
            pos = q
            break


_JS_RE_LINE_END: _Final = frozenset((10, 13, 0x2028, 0x2029))

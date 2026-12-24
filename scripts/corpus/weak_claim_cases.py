"""The self-test of the G6 class `weak-claim` (weak_claim.py): a reference, the careful output of it, and outputs that are wrong."""

IMPORTS = """from ._ts2py_runtime import (
    _JS_FOR_OF_TYPES,
    _JS_FROZEN,
    _js_add,
    _js_and,
    _js_array,
    _js_bounded,
    _js_for_of,
    _js_get,
    _js_gt,
    _js_len,
    _js_list_at,
    _js_list_join,
    _js_lt,
    _js_m_has,
    _js_m_includes,
    _js_m_join,
    _js_m_keys,
    _js_m_push,
    _js_m_split,
    _js_or,
    _js_split_len,
    _js_strict_eq,
    _js_sub,
    _js_truthy,
)
"""

REF = IMPORTS + """

class Box:
    def pick(self, live, name):
        if _js_m_has(live, name) or _js_m_includes(self.old(), name):
            return live
        return name


def test(xs, ys, name, d):
    if _js_m_includes(xs, name):
        return 1
    if _js_m_includes(xs, "a") or d is None or _js_m_includes(ys, "b"):
        return 2
    if not _js_m_has(d, name) and all(_js_m_has(d, x) for x in _js_array("every", xs)):
        return 3
    while _js_m_includes(ys, name):
        d = [y for y in ys if not _js_m_has(d, y)]
    return _js_m_includes(xs, name) and read(ys, name)


def follow(text, i, a, b):
    lines = _js_m_split(text, ",")
    if len(lines) > 0 and _js_list_at(lines, len(lines) - 1) == "":
        return _js_list_join(lines, "/")
    line = (lines[i] if type(i) is int and 0 <= i < len(lines) else _js_list_at(lines, i))
    i = i + 1
    n = _js_split_len(text, "[")
    for part in _js_m_split(text, "/"):
        n = n + (a - b)
    for key in _js_m_keys(_js_get(a, "v")):
        n = [p for p in _js_m_split(key, ";") if p != ""]
    return [_js_t1 := read(line), _js_t1, n]


def fill(found, word):
    out = []
    for w in found:
        word = read(w)
        out.append(word)
    return out


def once(text):
    lines = _js_m_split(text, ",")
    return read(_js_list_at(lines, 0))


_once__typed = once
"""

OUT = IMPORTS + """

class Box:
    def pick(self, live, name):
        return _js_method_Box_pick(self, live, name)


def _js_method_Box_pick(self, live, name):
    if _js_truthy(_js_or(_js_m_has(live, name), lambda: _js_m_includes(self.old(), name))):
        return live
    return name


def test(xs, ys, name, d):
    if _js_truthy(_js_m_includes(xs, name)):
        return 1
    if _js_truthy(_js_or(_js_or(_js_m_includes(xs, "a"), lambda: d is None), lambda: _js_m_includes(ys, "b"))):
        return 2
    if not _js_truthy(_js_m_has(d, name)) and all(_js_truthy(_js_m_has(d, x)) for x in _js_array("every", xs)):
        return 3
    while ((_js_usual1 := _js_m_includes(ys, name)) is True or _js_usual1 is not False and _js_truthy(_js_usual1)):
        d = [y for y in ys if not _js_truthy(_js_m_has(d, y))]
    return _js_and(_js_m_includes(xs, name), lambda: read(ys, name))


def follow(text, i, a, b):
    lines = _js_m_split(text, ",")
    if _js_gt(_js_len(lines), 0) and _js_get(lines, _js_sub(_js_len(lines), 1)) == "":
        return _js_m_join(lines, "/")
    line = (lines[i] if type(lines) is list and type(i) is int and 0 <= i < len(lines) else _js_get(lines, i))
    i = (i + 1 if type(i) is int and -4503599627370496 <= i <= 4503599627370496 else _js_add(i, 1))
    n = _js_len(_js_m_split(text, "["))
    for part in (_js_m_split(text, "/") if type(text) is str else _js_for_of(_js_m_split(text, "/"), "text.split", True)):
        n = (_js_usual2 + _js_usual3 if type(_js_usual2 := n) is type(_js_usual3 := _js_sub(a, b)) is int and -4503599627370496 <= _js_usual2 <= 4503599627370496 and -4503599627370496 <= _js_usual3 <= 4503599627370496 else _js_add(_js_usual2, _js_usual3))
    for key in (_js_m_keys(_js_usual4) if type(_js_usual4 := _js_get(a, "v")) in _JS_FOR_OF_TYPES else _js_for_of(_js_m_keys(_js_usual4), "a.v.keys", True)):
        n = [p for p in _js_bounded(_js_array("filter", _js_m_split(key, ";"))) if p != ""]
    return [_js_t2 := read(line), _js_t2, n]


def fill(found, word):
    out = []
    for w in found:
        word = read(w)
        if type(out) is list and not (_JS_FROZEN and id(out) in _JS_FROZEN):
            out.append(word)
        else:
            _js_m_push(out, word)
    return out


def _once__typed(text):
    lines = _js_m_split(text, ",")
    return read(_js_list_at(lines, 0))


def once(text):
    if type(text) is str:
        return _once__typed(text)
    lines = _js_m_split(text, ",")
    return read(_js_get(lines, 0))
"""

TEST = "if _js_truthy(_js_m_includes(xs, name)):"
JOINED = '_js_or(_js_or(_js_m_includes(xs, "a"), lambda: d is None), lambda: _js_m_includes(ys, "b"))'
USUAL = "((_js_usual1 := _js_m_includes(ys, name)) is True or _js_usual1 is not False and _js_truthy(_js_usual1))"
READ = "(lines[i] if type(lines) is list and type(i) is int and 0 <= i < len(lines) else _js_get(lines, i))"
WALK = '(_js_m_split(text, "/") if type(text) is str else _js_for_of(_js_m_split(text, "/"), "text.split", True))'
KEYS = "(_js_m_keys(_js_usual4) if type(_js_usual4 := "

# (what is wrong, the right text, the wrong one)
WRONG = [
    ("another receiver", TEST, TEST.replace("xs", "ys")),
    ("another argument", TEST, TEST.replace("name", "d")),
    ("receiver and argument exchanged", TEST, TEST.replace("xs, name", "name, xs")),
    ("another method", TEST, TEST.replace("includes", "has")),
    ("a condition turned round", TEST, TEST.replace("if ", "if not ")),
    ("an answer that is no condition asked for its truth", "lambda: read(ys, name))", "lambda: _js_truthy(read(ys, name)))"),
    ("an answer asked for its truth where it is returned", "return _js_and(_js_m_includes(xs, name)", "return _js_and(_js_truthy(_js_m_includes(xs, name))"),
    ("a helper's answer as a condition", f"_js_truthy({JOINED})", JOINED),
    ("operands exchanged", JOINED, '_js_or(_js_or(_js_m_includes(ys, "b"), lambda: d is None), lambda: _js_m_includes(xs, "a"))'),
    ("an operand lost", JOINED, '_js_or(_js_m_includes(xs, "a"), lambda: _js_m_includes(ys, "b"))'),
    ("`and` for `or`", JOINED, JOINED.replace("_js_or(_js_or", "_js_and(_js_or", 1)),
    ("an operand before its turn", JOINED, JOINED.replace('lambda: _js_m_includes(ys, "b")', 'keep(_js_m_includes(ys, "b"))')),
    ("another receiver bound", USUAL, USUAL.replace("includes(ys", "includes(xs")),
    ("a bound answer read turned round", USUAL, USUAL.replace("is not False and", "is not True and")),
    ("a bound answer whose truth another asks", USUAL, USUAL.replace("_js_truthy(_js_usual1)", "_js_truthy(_js_usual2)")),
    ("a bound answer read again", "        d = [y for y in ys", "        d = [_js_usual1 for y in ys"),
    ("another list read", READ, READ.replace("_js_get(lines", "_js_get(text")),
    ("another index read", READ, READ.replace("_js_get(lines, i)", "_js_get(lines, a)")),
    ("the test of another list", READ, READ.replace("type(lines)", "type(text)")),
    ("a read that tests no list", READ, READ.replace("type(lines) is list and ", "")),
    ("an element before the first", READ, READ.replace("0 <= i <", "i <=")),
    ("operands of `-` exchanged", "_js_sub(a, b)", "_js_sub(b, a)"),
    ("`+` for `-`", "_js_sub(_js_len(lines), 1)", "_js_add(_js_len(lines), 1)"),
    ("another number", "_js_add(i, 1)", "_js_add(i, 2)"),
    ("a sum of the wrong two", "_js_add(_js_usual2, _js_usual3)", "_js_add(_js_usual3, _js_usual2)"),
    ("a sum with no bound", "-4503599627370496 <= _js_usual2 <= 4503599627370496 and ", ""),
    ("another separator", '_js_m_join(lines, "/")', '_js_m_join(lines, ",")'),
    ("parts of another text", '_js_len(_js_m_split(text, "["))', '_js_len(_js_m_split(line, "["))'),
    ("a walk of another text", WALK, WALK.replace('_js_for_of(_js_m_split(text', '_js_for_of(_js_m_split(line')),
    ("a walk that tests another", WALK, WALK.replace("type(text)", "type(line)")),
    ("a walk of another value", KEYS, KEYS.replace("_js_m_keys(_js_usual4)", "_js_m_keys(_js_usual2)")),
    ("one temporary for two", "return [_js_t2 := read(line), _js_t2, n]", "return [_js_t2 := read(line), _js_t3, n]"),
    ("an item given to another", "_js_m_push(out, word)", "_js_m_push(found, word)"),
    ("another item given", "_js_m_push(out, word)", "_js_m_push(out, w)"),
    ("a method that hands on in another order", "_js_method_Box_pick(self, live, name)\n\n\ndef", "_js_method_Box_pick(self, name, live)\n\n\ndef"),
    ("a moved method that asks another", "_js_m_includes(self.old(), name)", "_js_m_includes(self.old(), live)"),
    ("a twin that reads another element", "read(_js_get(lines, 0))", "read(_js_get(lines, 1))"),
    ("two statements exchanged", "    n = _js_len(_js_m_split(text, \"[\"))\n", ""),
    ("an import dropped: _js_truthy", "    _js_truthy,\n", ""),
    ("an import dropped: _js_or", "    _js_or,\n", ""),
    ("an import dropped: _JS_FOR_OF_TYPES", "    _JS_FOR_OF_TYPES,\n", ""),
]

# (a line of the reference, the careful one of the output)
REVERSE = [
    ("    if _js_m_includes(xs, name):\n", f"    {TEST}\n"),
    ("    while _js_m_includes(ys, name):\n", f"    while {USUAL}:\n"),
    ('        return _js_list_join(lines, "/")\n', '        return _js_m_join(lines, "/")\n'),
    ("    return _js_m_includes(xs, name) and read(ys, name)\n", "    return _js_and(_js_m_includes(xs, name), lambda: read(ys, name))\n"),
    ('    n = _js_split_len(text, "[")\n', '    n = _js_len(_js_m_split(text, "["))\n'),
    ("    i = i + 1\n", "    i = (i + 1 if type(i) is int and -4503599627370496 <= i <= 4503599627370496 else _js_add(i, 1))\n"),
]


def selftest(classify):
    """`classify(ref, out)` -> ({class: places}, [unexplained lines]). -> the problems, as text."""
    problems = []
    counts, unexplained = classify(REF, OUT)
    if unexplained or set(counts) - {"typed-twin"} != {"weak-claim"}:
        problems.append(f"weak-claim: the careful output is not explained by the class alone: {counts} {unexplained}")
    for what, right, wrong in WRONG:
        if OUT.count(right) < 1 or right == wrong:
            problems.append(f"weak-claim: the case `{what}` changes nothing")
        elif not classify(REF, OUT.replace(right, wrong, 1))[1]:
            problems.append(f"weak-claim: {what} is hidden")
    # One way only: a reference that is careful where the output is plain.
    for plain, careful in REVERSE:
        if REF.count(plain) != 1 or OUT.count(careful) != 1:
            problems.append(f"weak-claim: the reverse case `{plain.strip()}` changes nothing")
        elif not classify(REF.replace(plain, careful), OUT.replace(careful, plain))[1]:
            problems.append(f"weak-claim: the reverse is hidden: {careful.strip()}")
    return problems

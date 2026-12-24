"""G6 class `weak-claim` (J105-LM8c; driver ruling 2026-12-24): what the output of bantamkit reads where the compiler no
longer claims what a builtin answers on a value whose own method may answer instead (docs/compiler/dictionary.md 2.7).

The reference holds the plain text (`_js_m_includes(x, y)` as a condition, `len(parts)`, `a - b`), the output the careful one
(`_js_truthy(_js_m_includes(x, y))`, `_js_len(parts)`, `_js_sub(a, b)`). `PAIRS` lists each pair, and `undo` puts the
reference's line back in the output only where the two lines, read as Python, are the same tree but for listed pairs, each
from the plain side to the careful one, at the same place, with the same receiver, name and arguments. A line of the output is
held only against the lines of the function of its name, in their order. Everything else stays for the other classes.
"""

import ast
import difflib
import functools
import re
import warnings

HALF, SAFE = "4503599627370496", "9007199254740992"
TEMP = re.compile(r"^_js_([a-z]+)(\d+)$")

# (where, reference, output). `where`: "test" a condition, "walk" what a comprehension or a `for` walks, "" anywhere.
# One capital letter stands for any expression, the same one on each side and wherever it is written twice; `K` is a string
# and `N` an integer literal; `T` and `U` are temporaries that nothing outside the form reads.
PAIRS = [
    ("test", "A", "_js_truthy(A)"),
    ("test", "A", "(T := A) is True or T is not False and _js_truthy(T)"),
    ("test", "A != 0 and A == A", "_js_truthy(A)"),
    ("", "A < B", "_js_lt(A, B)"),
    ("", "A > B", "_js_gt(A, B)"),
    ("", "A >= B", "_js_ge(A, B)"),
    ("", "A == B", "_js_strict_eq(A, B)"),
    ("", "A == B", "T == B if type(T := A) is type(B) is str or type(T) is type(B) is int"
                   f" and -{SAFE} <= T <= {SAFE} and -{SAFE} <= B <= {SAFE} else _js_strict_eq(T, B)"),
    ("", "A != B", "not _js_strict_eq(A, B)"),
    ("", "A in B", "_js_m_includes(B, A)"),
    ("", "len(A)", "_js_len(A)"),
    ("", "_js_list_join(A, B)", "_js_m_join(A, B)"),
    ("", "_js_split_len(A, B)", "_js_len(_js_m_split(A, B))"),
    ("", "A + B", "_js_add(A, B)"),
    ("", "A - B", "_js_sub(A, B)"),
    ("", "A + N", f"A + N if type(A) is int and -{HALF} <= A <= {HALF} else _js_add(A, N)"),
    ("", "A + B", f"T + U if type(T := A) is type(U := B) is int and -{HALF} <= T <= {HALF} and -{HALF} <= U <= {HALF}"
                  " else _js_add(T, U)"),
    ("", "A.startswith(K)", "A.startswith(K) if type(A) is str else _js_m_startsWith(A, K)"),
    ("walk", "A", "_js_array(K, A)"),
    ("walk", "_js_m_split(A, B)", "_js_m_split(A, B) if type(A) is str else _js_for_of(_js_m_split(A, B), K, True)"),
    ("walk", "_js_m_keys(A)", "_js_m_keys(T) if type(T := A) in _JS_FOR_OF_TYPES else _js_for_of(_js_m_keys(T), K, True)"),
]
# An element read: the reference's receiver is claimed a list, the output's is asked.
# An element of a list that is claimed no longer: read by the general helper, or in line behind a test for a list.
_LISTED, _INDEXED, _COUNTED = (f"A[B] if {test} else _js_list_at(A, B)" for test in (
    "type(B) is int and B < len(A)", "type(B) is int and 0 <= B < len(A)", "B < len(A)"))
_TESTED = "A[B] if type(A) is list and type(B) is int and 0 <= B < len(A) else _js_get(A, B)"
PAIRS += [
    ("", "_js_list_at(A, B)", "_js_get(A, B)"),
    ("", "A[N]", "_js_get(A, B)"),
    ("", _LISTED, _TESTED),
    ("", _INDEXED, "_js_get(A, B)"),
    ("", _INDEXED, _TESTED),
    ("", _COUNTED.replace("B", "N"), "A[N] if type(A) is list and N < len(A) else _js_get(A, N)"),
]


@functools.cache
def _tree(text):
    return ast.parse(text, mode="eval").body


def _parse(text):
    with warnings.catch_warnings():
        warnings.simplefilter("ignore", SyntaxWarning)  # a `\\k` in a string is the module's own matter
        return ast.parse(text)


def _bind(form, node, holes):
    """`node` has the shape of `form`; its holes' expressions go to `holes`."""
    if isinstance(form, ast.Name) and len(form.id) == 1:
        # `N` is an index the other side may call `B`.
        name = "B" if form.id == "N" else form.id
        if form.id == "K" and not (isinstance(node, ast.Constant) and isinstance(node.value, str)):
            return False
        if form.id == "N" and not (isinstance(node, ast.Constant) and type(node.value) is int):
            return False
        if form.id in "TU" and not (isinstance(node, ast.Name) and TEMP.match(node.id)):
            return False
        return ast.dump(holes.setdefault(name, node)).replace("Store()", "Load()") == ast.dump(node).replace("Store()", "Load()")
    if type(form) is not type(node):
        return False
    for name in form._fields:
        a, b = getattr(form, name), getattr(node, name)
        if isinstance(a, ast.expr_context):
            continue
        a, b = (a, b) if isinstance(a, list) else ([a], [b])
        if not isinstance(b, list) or len(a) != len(b):
            return False
        for x, y in zip(a, b):
            if not (_bind(x, y, holes) if isinstance(x, ast.AST) else type(x) is type(y) and x == y):
                return False
    return True


def _called(node):
    return node.func.id if isinstance(node, ast.Call) and isinstance(node.func, ast.Name) else ""


class Lines:
    """Whether a line of the output is a line of the reference with careful text. `normal(text)` is the text the other classes
    compare, `unwrapped` the calls they look through."""

    def __init__(self, normal, unwrapped):
        self.normal, self.unwrapped, self.memo = normal, unwrapped, {}

    def match(self, ref, out):
        """None, or (pairs undone, {output temporary: reference temporary}, {temporary only the output binds: its reads})."""
        key = (ref.strip(), out.strip())
        if key not in self.memo:
            self.memo[key] = self._match(*key)
        return self.memo[key]

    def _match(self, ref, out):
        trees = []
        for text in (ref, out):
            text = re.sub(r"^elif ", "if ", text)
            try:
                trees.append(_parse(text + (" pass" if text.endswith(":") else "")).body)
            except SyntaxError:
                return None
        if ref.startswith("elif ") != out.startswith("elif ") or [len(t) for t in trees] != [1, 1]:
            return None
        self.source = {False: re.sub(r"^elif ", "if ", ref), True: re.sub(r"^elif ", "if ", out)}
        found = self.same(trees[0][0], trees[1][0], "")
        if found is None:
            return None
        pairs, names, own = found
        renamed = {}
        for o, r in names:
            if renamed.setdefault(o, r) != r:
                return None
        if len(set(renamed.values())) != len(renamed):
            return None
        return pairs, renamed, dict(own)

    def text(self, node, out):
        segment = ast.get_source_segment(self.source[out], node)
        return segment if segment is not None else ast.unparse(node)

    def every(self, items):
        pairs, names, own = 0, (), ()
        for ref, out, where in items:
            found = self.same(ref, out, where)
            if found is None:
                return None
            pairs, names, own = pairs + found[0], names + found[1], own + found[2]
        return pairs, names, own

    def same(self, ref, out, where):
        if ast.dump(ref) == ast.dump(out):
            return 0, tuple((n.id, n.id) for n in ast.walk(out) if isinstance(n, ast.Name) and TEMP.match(n.id)), ()
        if isinstance(ref, ast.expr) and isinstance(out, ast.expr):
            found = self.pair(ref, out, where) or self.joined(ref, out, where)
            if found is not None:
                return found
        if (isinstance(ref, ast.IfExp) and isinstance(out, ast.IfExp) and isinstance(out.body, ast.Subscript)
                and (_called(ref.orelse), _called(out.orelse)) == ("_js_list_at", "_js_get")):
            return None  # an in-line read of a list that is claimed no longer, and its test does not ask for one
        if type(ref) is type(out):
            found = self.parts(ref, out, where)
            if found is not None:
                return found
        if not (isinstance(ref, ast.expr) and isinstance(out, ast.expr)):
            return None
        if self.unwrapped(_called(out)) and out.args and (found := self.same(ref, out.args[0], where)) is not None:
            return found
        if self.unwrapped(_called(ref)) and ref.args and (found := self.same(ref.args[0], out, where)) is not None:
            return found
        # What another class explains, with no careful text in it.
        if self.normal(self.text(ref, False)) == self.normal(self.text(out, True)):
            return 0, (), ()
        return None

    def pair(self, ref, out, where):
        for place, plain, careful in PAIRS:
            if place and place != where:
                continue
            mine, theirs = {}, {}
            if not _bind(_tree(careful), out, theirs) or not _bind(_tree(plain), ref, mine):
                continue
            if place == "test" and _called(ref) == "_js_truthy":
                continue  # the reference is as careful
            holes = [(mine[h], theirs[h], "") for h in mine]
            found = self.every(holes)
            if found is None:
                continue
            own = tuple((theirs[t].id, sum(isinstance(n, ast.Name) and n.id == t for n in ast.walk(_tree(careful))))
                        for t in "TU" if t in theirs)
            return found[0] + 1, found[1], found[2] + own
        return None

    def joined(self, ref, out, where):
        """`a or b` and `_js_or(a, lambda: b)`, however they are grouped: the same operands in the same order. A condition asks
        the answer of `_js_or` for its truth; where the reference is careful the output is."""
        for op, helper in ((ast.Or, "_js_or"), (ast.And, "_js_and")):

            def flat(node, at):
                if at == "test" and _called(node) == "_js_truthy" and _called(node.args[0]) == helper:
                    return flat(node.args[0], "")
                if isinstance(node, ast.BoolOp) and isinstance(node.op, op):
                    parts = [flat(v, at) for v in node.values]
                    return sum((p[0] for p in parts), []), sum(([False] + p[1] for p in parts), [])[1:]
                if at != "test" and _called(node) == helper and len(node.args) == 2 and isinstance(node.args[1], ast.Lambda):
                    a, b = flat(node.args[0], ""), flat(node.args[1].body, "")
                    return a[0] + b[0], a[1] + [True] + b[1]
                return [(node, at)], []

            (mine, plain), (theirs, careful) = flat(ref, where), flat(out, where)
            if len(mine) < 2 or len(mine) != len(theirs) or any(p and not c for p, c in zip(plain, careful)):
                continue
            found = self.every([(r, o, at) for (r, _), (o, at) in zip(mine, theirs)])
            if found is not None:
                return found[0] + sum(careful) - sum(plain), found[1], found[2]
        return None

    def parts(self, ref, out, where):
        if isinstance(ref, ast.Name):
            a, b = TEMP.match(ref.id), TEMP.match(out.id)
            return (0, ((out.id, ref.id),), ()) if a and b and a[1] == b[1] else None
        items = []
        for name in ref._fields:
            a, b = getattr(ref, name), getattr(out, name)
            a, b = (a, b) if isinstance(a, list) else ([a], [b])
            if not isinstance(b, list) or len(a) != len(b):
                return None
            for x, y in zip(a, b):
                if not isinstance(x, ast.AST):
                    if type(x) is not type(y) or x != y:
                        return None
                elif not isinstance(x, (ast.expr_context, ast.operator, ast.unaryop, ast.boolop, ast.cmpop)):
                    items.append((x, y, self.place(ref, name, where)))
                elif type(x) is not type(y):
                    return None
        return self.every(items)

    @staticmethod
    def place(node, name, where):
        if name in ("test", "ifs") or isinstance(node, ast.UnaryOp) and isinstance(node.op, ast.Not):
            return "test"
        if name == "iter":
            return "walk"
        if name == "args" and _called(node) in ("all", "any"):
            return "test"  # of the generator's element
        return where if isinstance(node, (ast.IfExp, ast.BoolOp)) or name == "elt" and isinstance(node, ast.GeneratorExp) else ""


def unbound(ref_text, out_text):
    """The compiler's own names (`_js_get`, `_JS_UNDEFINED`) a module of the output reads and binds nowhere, where the reference does
    not do the same: an import that is missing. The import block is a class of its own, so no line rule sees it. -> [(line number,
    name)]. A text that imports nothing of the runtime (a piece in a self-test) is not asked."""
    if not re.search(r"^from \._ts2py_runtime import", out_text, re.M):
        return []

    def missing(text):
        bound, read = set(), {}
        for node in ast.walk(_parse(text)):
            if isinstance(node, ast.Name) and isinstance(node.ctx, ast.Load):
                read[node.id] = min(node.lineno, read.get(node.id, node.lineno))
            elif isinstance(node, ast.Name):
                bound.add(node.id)
            elif isinstance(node, ast.arg):
                bound.add(node.arg)
            elif isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef, ast.ClassDef)):
                bound.add(node.name)
            elif isinstance(node, ast.alias):
                bound.add(node.asname or node.name.split(".")[0])
            elif isinstance(node, ast.ExceptHandler) and node.name:
                bound.add(node.name)
        return {name: line for name, line in read.items() if name not in bound and re.match(r"_(?:js|JS|Js)", name)}

    try:
        known, found = missing(ref_text), missing(out_text)
    except SyntaxError:
        return []
    return sorted((line, name) for name, line in found.items() if name not in known)


def undo(ref_text, out_text, lines, blocks):
    """-> (the output with the reference's text wherever only listed pairs, or what follows from one, part the two, the output line
    number of each of its lines, how many places that undid). `blocks(text)` are the functions and classes of a text (`def_blocks`)."""
    numbers = list(range(1, len(out_text.splitlines()) + 1))
    text, undone = _undo_lines(ref_text, out_text, lines, blocks)
    text, numbers, stores = _undo_stores(ref_text, text, numbers, lines, blocks)
    moved = _undo_moves(ref_text, out_text, blocks)
    if moved is not None:
        again, origin, methods = moved
        again, count = _undo_lines(ref_text, again, lines, blocks)
        # The method stands in its class where nothing careful is left that needs a function of its own.
        held = {path: body for path, _, _, _, body, _ in blocks(again)}
        if all(not re.search(r"\blambda\b", line) for path in methods for _, line in held[path]):
            text, numbers, stores = _undo_stores(ref_text, again, origin, lines, blocks)
            undone = count + len(methods)
    text, numbers, twins = _undo_twins(ref_text, out_text, text, numbers, lines, blocks)
    return text, numbers, undone + stores + twins


def _undo_twins(ref_text, out_text, text, numbers, lines, blocks):
    """The reference has one function (and `f__typed = f`, where a caller asks for the twin), the output a twin besides: a careful text
    in one of the two bodies kept them apart, or an answer that is claimed no longer is given to it. Where they are the same body
    once it is undone (and were not before), one of them goes."""
    aliased = set(re.findall(r"^_?(\w+)__typed = _?\w+$", ref_text, re.M))
    single = {path[0].lstrip("_") for path, *_ in blocks(ref_text) if len(path) == 1}
    single -= {name.lstrip("_") for name in re.findall(r"(\w+)__typed\b", ref_text)}

    def bodies(source):
        both = {}
        for path, first, last, _, body, twin in blocks(source):
            if len(path) == 1 and path[0].lstrip("_") in aliased | single:
                both.setdefault(path[0].lstrip("_"), {})[twin] = (first, last, body)
        return {name: pair for name, pair in both.items() if len(pair) == 2}

    before, now, rows, drop, put = bodies(out_text), bodies(text), text.splitlines(), set(), {}
    renamed = []
    for name, pair in now.items():
        first, last, typed = pair[True]
        entry, rest = [line for _, line in pair[False][2][:2]], pair[False][2][2:]
        given = re.fullmatch(r"    return (_\w+__typed)\((.*)\)", entry[1][4:]) if len(entry) == 2 else None
        params = re.fullmatch(r"def \w+\((.*)\):", rows[first - 1])
        if not given or not params or not re.fullmatch(r"    if (?:(?:type\(\w+\) is \w+|_js_is_double\(\w+\))(?: and )?)+:", entry[0]):
            continue
        if given[2] != ", ".join(p.split("=")[0] for p in params[1].split(", ")):
            continue
        same = [[lines.normal(line) for _, line in body] for body in (typed, rest)]
        held = [[line for _, line in body] for body in (before[name][True][2], before[name][False][2][2:])]
        if same[0] == same[1] and held != [[line for _, line in body] for body in (typed, rest)]:
            # The twin's body stays, under the head of the other.
            head, end, _ = pair[False]
            rows[first - 1] = rows[head - 1]
            drop.update(range(head, end + 1))
            alias = given[1], re.match(r"def (\w+)", rows[head - 1])[1]
            if name in aliased:
                put[last] = " = ".join(alias)
            else:
                renamed.append(alias)
    kept = []
    for i, (line, no) in enumerate(zip(rows, numbers), 1):
        if i not in drop:
            kept.append((line, no))
        if i in put:
            kept.append((put[i], no))
    text = "\n".join(line for line, _ in kept) + "\n"
    for twin, name in renamed:
        text = re.sub(rf"\b{twin}\b", name, text)
    return text, [no for _, no in kept], len(put) + len(renamed)


def _undo_moves(ref_text, out_text, blocks):
    """The compiler writes a method with a `lambda` as a function `_js_method_<class>_<name>` that the method forwards to. A body the
    reference has in its class, with no `lambda`, goes back there. -> (text, output line numbers, [method paths]) or None."""
    ref = {path: body for path, _, _, _, body, _ in blocks(ref_text)}
    text = out_text.splitlines()
    out = {path: (first, last, body) for path, first, last, _, body, _ in blocks(out_text)}
    methods, gone, put = [], set(), {}
    for path, (first, last, body) in out.items():
        m = re.fullmatch(r"def _js_method_(\w+)\((.*)\):", text[first - 1])
        for owner in [p for p in out if len(p) == 2 and m and f"{p[0]}_{p[1]}" == m[1]]:
            head, _, forward = out[owner]
            params = ", ".join(p.split("=")[0] for p in m[2].split(", "))
            if (path in ref or owner not in ref or text[head - 1] != f"    def {owner[1]}({m[2]}):"
                    or [line for _, line in forward] != [f"        return _js_method_{m[1]}({params})"]
                    or any(re.search(r"\blambda\b|^\s*def ", line) for _, line in ref[owner])):
                continue
            methods.append(owner)
            gone.update(range(first, last + 1), [forward[0][0]])
            put[head] = range(first + 1, last + 1)
    if not methods:
        return None
    kept = []
    for number, line in enumerate(text, 1):
        if number not in gone:
            kept.append((number, line))
        kept += [(n, "    " + text[n - 1] if text[n - 1] else "") for n in put.get(number, ())]
    return "\n".join(line for _, line in kept) + "\n", [number for number, _ in kept], methods


def _undo_stores(ref_text, out_text, numbers, lines, blocks):
    """`x.append(item)` of a receiver claimed a list, which the output asks (four lines, `else: _js_m_push(x, item)`): back to the one
    line, between the lines the reference has it between."""
    ref = {}
    for path, _, _, _, body, twin in blocks(ref_text):
        ref.setdefault(path, {})[twin] = [lines.normal(line.strip()) for _, line in body]
    text, drop, count = out_text.splitlines(), set(), 0
    for path, _, _, _, body, twin in blocks(out_text):
        others = ref.get(path, {})
        others = [others[twin]] if twin in others else list(others.values())
        for k in range(1, len(body) - 3):
            number, first = body[k]
            m = re.fullmatch(r"( *)if type\((\w+)\) is list and not \(_JS_FROZEN and id\(\2\) in _JS_FROZEN\):", first)
            store = m and re.fullmatch(rf"{m[1]}    {m[2]}\.append\((.+)\)", body[k + 1][1])
            if not store or [line for _, line in body[k + 2 : k + 4]] != [f"{m[1]}else:", f"{m[1]}    _js_m_push({m[2]}, {store[1]})"]:
                continue
            after = body[k + 4][1] if k + 4 < len(body) else ""
            around = [lines.normal(line.strip()) for line in (body[k - 1][1], f"{m[2]}.append({store[1]})", after)]
            if any((other + [""])[i : i + 3] == around for other in others for i in range(len(other))):
                text[number - 1] = m[1] + around[1]
                drop.update(n for n, _ in body[k + 1 : k + 4])
                count += 1
    kept = [(line, no) for i, (line, no) in enumerate(zip(text, numbers), 1) if i not in drop]
    return "\n".join(line for line, _ in kept) + "\n", [no for _, no in kept], count


def _undo_lines(ref_text, out_text, lines, blocks):
    """-> (the output, no line moved, with the reference's line wherever `lines` matches the two; how many lines and pairs)."""
    by_path, copies = {}, {}
    for path, _, _, _, body, twin in blocks(ref_text):
        by_path.setdefault(path, []).append((twin, body))
    found = []
    for path, _, _, _, body, twin in blocks(out_text):
        if path not in by_path and path[-1].startswith("_"):
            path = path[:-1] + (path[-1][1:],)
        copies[path] = copies.get(path, 0) + 1
        found.append((path, body, twin))
    text = out_text.splitlines()
    undone, careful, numbered = 0, {}, {}
    for path, body, twin in found:
        # A twin is held against the twin; one that the reference folded into its function, against that.
        others = sorted(by_path.get(path, []), key=lambda b: b[0] != twin)
        if not others:
            continue
        matched = min((_align(other, body, lines) for _, other in others), key=lambda pair: pair[1])[0]
        whole = "\n".join(line for _, line in body)
        # One temporary of the output is one temporary of the reference in the whole body.
        forward, back = {}, {}
        for number, line, (pairs, names, own), differs in matched:
            if any(forward.get(a, b) != b or back.get(b, a) != a for a, b in names.items()):
                continue
            if any(len(re.findall(rf"\b{t}\b", whole)) != reads for t, reads in own.items()):
                continue
            forward.update(names)
            back.update({b: a for a, b in names.items()})
            if differs and pairs:
                careful[number] = line
                undone += pairs
            elif differs:
                numbered[number] = (line, copies[path] > len(others))
    # The number of a temporary moves after a careful text, and in a body the output writes once more than the reference.
    first = min(careful, default=len(text) + 1)
    renumbered = {number: line for number, (line, copied) in numbered.items() if copied or number > first}
    for number, line in {**renumbered, **careful}.items():
        text[number - 1] = line
    return "\n".join(text) + "\n", undone + len(renumbered)


def _align(ref, out, lines):
    """([(output line's number, the reference's line at its indent, match, whether they differ)] in order, output lines left) of
    two bodies, by the longest run of lines that match."""
    a, b = [lines.normal(line.strip()) for _, line in ref], [lines.normal(line.strip()) for _, line in out]
    matched, left = [], 0

    def take(r, o, found, moved):
        matched.append((o[0], o[1][: len(o[1]) - len(o[1].lstrip())] + r[1].strip(), found, moved))

    for op, i1, i2, j1, j2 in difflib.SequenceMatcher(None, a, b, autojunk=False).get_opcodes():
        rows, cols = ref[i1:i2], out[j1:j2]
        if op == "equal":
            for r, o in zip(rows, cols):
                if "_js_" in o[1] and (found := lines.match(r[1], o[1])) is not None:
                    take(r, o, found, False)
            continue
        found = {(i, j): m for i, (_, r) in enumerate(rows) for j, (_, o) in enumerate(cols)
                 if (m := lines.match(r, o)) is not None}
        best = [[0] * (len(cols) + 1) for _ in range(len(rows) + 1)]
        for i in range(len(rows) - 1, -1, -1):
            for j in range(len(cols) - 1, -1, -1):
                best[i][j] = max(best[i + 1][j], best[i][j + 1], best[i + 1][j + 1] + 1 if (i, j) in found else 0)
        left += len(cols) - best[0][0]
        i = j = 0
        while i < len(rows) and j < len(cols):
            if (i, j) in found and best[i][j] == best[i + 1][j + 1] + 1:
                take(rows[i], cols[j], found[i, j], True)
                i, j = i + 1, j + 1
            elif best[i + 1][j] >= best[i][j + 1]:
                i += 1
            else:
                j += 1
    return matched, left

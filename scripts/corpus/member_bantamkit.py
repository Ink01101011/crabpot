"""G6: bantamkit's `runtime-ts/src` at the pinned SHA, compiled by the crabpot under test, then checked.

Stages the member (members/bantamkit.toml, manifest verified), runs its five regenerate commands, and requires:
  1. 0 refusals and all outputs: members/bantamkit.toml's `outputs` plus one per runtime submodule file the compiler's
     `--emit-runtime` writes (J105-RTS: 80 at main 8b5117ce, 86 with J105-RTS; before: 69 until J105-HP3 emitted the runtime's `_regex.py` beside its core, 70 until J105-PYX added `_unidata.py`, 71 until J105-VR3 added `_binary.py`, 72 until J105-DT1 added `_date.py`, 73 until J105-NG1 added `_inspect.py`, 74 until it added `_node.py`, 75 until J105-NG2 added `_url.py`, 76 until J105-SY2 added `_class.py`, 77 until J105-AS1 added `_async.py`, 78 until J105-RF1 added `_object.py`, 79 until J105-RF2 added `_proxy.py`);
  2. every generated module imports (ONE fresh interpreter, the gate Python, only the generated modules: bantamkit's
     hand-written modules are not staged);
  3. each output file classified against the `_generated/` bantamkit commits at the pin: `identical`, or `changed`
     with every changed LINE explained by a class of `tests/corpus/members/bantamkit-allow.toml` (an unexplained line, a
     class over its file count, a sidecar without a module fail).

    python3 -I scripts/corpus/member_bantamkit.py --crabpot BIN --work DIR (--repo bantamkit=CLONE | --from-github)
        [--python PY] [--allow FILE] [--out result.json]
    python3 -I scripts/corpus/member_bantamkit.py --selftest        # red proof of the per-line rule, no compiler

Exit 0 when the gate row is green, 1 when it is red (refusals, import failure, unexplained change), 2 on a setup error.
Under the pre-CP compiler the member refuses (46 refusals); the result then says `refused` and exits 1, which the
baseline records. Python 3.11+, stdlib only.
"""

import argparse
import ast
import bisect
import collections
import difflib
import json
import re
import sys
import tomllib
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.dont_write_bytecode = True
sys.path.insert(0, str(HERE))  # no-op under -I; the sibling is loaded by path below
import importlib.util  # noqa: E402

_spec = importlib.util.spec_from_file_location("corpus_member_lib", HERE / "member_lib.py")
lib = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(lib)
_spec = importlib.util.spec_from_file_location("corpus_weak_claim", HERE / "weak_claim.py")
weak_claim = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(weak_claim)

ROOT = lib.ROOT
ALLOW = ROOT / "tests" / "corpus" / "members" / "bantamkit-allow.toml"
REFERENCE = "bantamkit/runtime-py/src/bantamkit/_generated"
RUNTIME_IMPORT = "from ._ts2py_runtime import ("
SIDECAR = ".crabpot-src.json"


class Setup(Exception):
    pass


def split_import_block(text):
    """([(line number, line)] without the runtime import block, the block's lines). Numbers are 1-based, from the file."""
    body, block, inside = [], [], False
    for number, line in enumerate(text.splitlines(), 1):
        if line.startswith(RUNTIME_IMPORT):
            inside = True
            block.append(line)
            continue
        if inside:
            block.append(line)
            if line.startswith(")"):
                inside = False
            continue
        body.append((number, line))
    return body, block


TOP_IMPORT = re.compile(r"^(?:from \.[\w.]* import |import )\S")
BOUND_LINE = re.compile(r"^(\w+)(?:: \w+)? = (\w+)$")


def _import_lines(lines):
    """({index: line} of the top-level one-line `from .<m> import ...` / `import ...` lines, {index: (line, import index)} of
    the binding lines that re-bind an `as` alias one of them imports) or None when a top-level import spans lines (other than
    the runtime block, which `split_import_block` compares on its own) or an alias is imported twice."""
    imports, aliases = {}, {}
    for i, line in enumerate(lines):
        if line.startswith(RUNTIME_IMPORT) or not TOP_IMPORT.match(line):
            continue
        if line.rstrip().endswith(("(", "\\")):
            return None
        imports[i] = line
        names = line.split(" import ", 1)[1] if line.startswith("from ") else line[len("import "):]
        for name in names.split(","):
            parts = name.split()
            if len(parts) == 3 and parts[1] == "as":
                if parts[2] in aliases:
                    return None
                aliases[parts[2]] = i
    bindings = {}
    for i, line in enumerate(lines):
        m = BOUND_LINE.match(line)
        if m and m.group(2) in aliases:
            bindings[i] = (line, aliases[m.group(2)])
    return imports, bindings


def undo_import_order(ref_text, out_text):
    """The `import-order` class (J105-MSX2): the output text with its moved import lines put back in the reference's order, or
    None when the class does not apply. Since J105-MSX the compiler writes a module's imports in SOURCE order (the order Node
    evaluates them in); the committed tree has them sorted. The class applies only when, from the files' own lines:
      (a) the multiset of top-level one-line `from .<m> import ...` and `import ...` lines is the same on both sides, and so is
          the multiset of the binding lines that re-bind an `as` alias of one of them (`via_enabled: _JsAny =
          _js_bound_via_enabled`), each binding line's text unchanged;
      (b) on each side every binding line sits after the import that binds its alias, and the binding lines run in the order
          of those imports (a binding line keeps its place relative to its import);
      (c) the order of the import lines or of the binding lines differs.
    The import lines of the output are then rewritten, in the SLOTS they occupy, with the reference's import lines in the
    reference's order (the binding lines likewise). Nothing else is touched: every other line, and an import sitting in a
    slot the reference has no import in, is classified by the other classes exactly as before, or fails."""
    ref, out = ref_text.split("\n"), out_text.split("\n")
    a, b = _import_lines(ref), _import_lines(out)
    if a is None or b is None:
        return None
    (ref_imports, ref_bindings), (out_imports, out_bindings) = a, b
    if collections.Counter(ref_imports.values()) != collections.Counter(out_imports.values()):
        return None
    if collections.Counter(line for line, _ in ref_bindings.values()) != collections.Counter(line for line, _ in out_bindings.values()):
        return None
    for bindings in (ref_bindings, out_bindings):
        sources = [source for _, (_, source) in sorted(bindings.items())]
        if any(source > at for at, (_, source) in bindings.items()) or sources != sorted(sources):
            return None
    order = lambda found: [found[i] if isinstance(found[i], str) else found[i][0] for i in sorted(found)]
    if order(ref_imports) == order(out_imports) and order(ref_bindings) == order(out_bindings):
        return None
    for slots, lines in ((sorted(out_imports), order(ref_imports)), (sorted(out_bindings), order(ref_bindings))):
        for i, line in zip(slots, lines):
            out[i] = line
    return "\n".join(out)


KINDS = ("unwrap","binop", "regex-test", "regex-method", "dispatch-replace", "twin-names", "pair", "rewrite", "line", "relocate",
         "this-call", "sort-rows", "swap-tuple", "destructure-guard", "def-arity-head", "push-bound", "push-general", "isinteger-once",
         "receiver-first", "own-method-asked", "weak-claim")
PLACEHOLDER = "\u00a7"
# J105-SCX (driver ruling 2026-12-22, n32 / n34): the one line shape the `destructure-guard` kind explains, fixed here so the
# allow-list cannot widen it: `_js_destructure_guard(<source>, "<V8 text>", "<first key>")`, alone on its line (a guard with no
# text, None, raises a run-time refusal for null: not this class).
GUARD_RX = re.compile(r'^(\s*)_js_destructure_guard\(([A-Za-z_]\w*), ("(?:[^"\\]|\\.)+"), "((?:[^"\\]|\\.)*)"\)$')


def guard_reads(line, source, key):
    """Whether `line` is the declaration's first read that a `destructure-guard` line guards: `<name> = ...` reading `key`
    of `source` (`_js_get(source, "key")` or `source["key"]`)."""
    return bool(re.match(r"^\s*[A-Za-z_]\w* = ", line)) and (
        f'_js_get({source}, "{key}")' in line or f'{source}["{key}"]' in line)


def pure_rule(rules, side, line):
    """The rule that explains `line` as a pure addition or deletion of `side`, or None: a `line` rule, or (an added line only)
    a `destructure-guard` rule whose fixed shape the whole line matches (its position is checked by `anchor_leftovers`)."""
    for r in rules:
        if r["kind"] == "line" and r["side"] in (side, "either") and r["rx"].search(line):
            return r
        if r["kind"] == "destructure-guard" and side == "added" and GUARD_RX.match(line):
            return r
    return None


def load_allow(path):
    """-> (allow, rules). A rule is a dict with `class`, `kind` and the compiled parts of its kind (see the toml header)."""
    allow = tomllib.loads(Path(path).read_text(encoding="utf-8"))
    names = {c["name"] for c in allow["class"]}
    rules = []
    for rule in allow["rule"]:
        if rule["class"] not in names:
            raise Setup(f"{path}: rule names unknown class {rule['class']}")
        kind = rule.get("kind")
        if kind not in KINDS:
            raise Setup(f"{path}: rule kind {kind!r} is not one of {', '.join(KINDS)}")
        item = {"class": rule["class"], "kind": kind}
        if "only_files" in rule:
            # J105-TF2X: a rule of a narrow class applies only in the files it names (classify_file).
            if kind != "rewrite" or not rule["only_files"]:
                raise Setup(f"{path}: `only_files` is for a `rewrite` rule and names at least one file")
            item["only_files"] = frozenset(rule["only_files"])
        if kind == "unwrap":
            item["names"] = list(rule["names"])
            item["rest"] = re.compile(rule["rest"]) if "rest" in rule else None
        elif kind == "binop":
            item["fn"], item["op"] = rule["fn"], rule["op"]
        elif kind == "regex-method":
            item["const"], item["method"] = rule["const"], rule["method"]
        elif kind == "pair":
            item["removed"], item["added"] = rule["removed"].strip(), rule["added"].strip()
        elif kind == "def-arity-head":
            item["functions"] = {f: list(names) for f, names in rule["functions"].items()}
        elif kind not in ("regex-test", "dispatch-replace", "twin-names", "this-call", "sort-rows", "swap-tuple",
                          "destructure-guard", "push-bound", "push-general", "isinteger-once", "receiver-first",
                          "own-method-asked", "weak-claim"):
            item["rx"] = re.compile(rule["pattern"])
        if kind == "relocate":
            item["indent"] = rule.get("indent", True)
        if kind == "rewrite":
            item["repl"] = rule.get("repl", PLACEHOLDER)
        if kind == "line":
            if rule.get("side") not in ("added", "removed", "either"):
                raise Setup(f"{path}: a `line` rule needs side = added, removed or either")
            item["side"] = rule["side"]
            # position of a pure addition (J105-CHX): `next` = a template for the line that must follow it, `{1}` standing for its
            # first group (an emitted guard sits right before the write it guards); `ascending` = its first group, an integer,
            # grows from one such line to the next in file order (the numbered regex definitions)
            item["next"] = rule.get("next")
            item["ascending"] = bool(rule.get("ascending", False))
            if (item["next"] or item["ascending"]) and not item["rx"].groups:
                raise Setup(f"{path}: a `line` rule with `next` or `ascending` needs a group in its pattern")
        rules.append(item)
    rules.sort(key=lambda r: r["kind"] != "pair")  # a `pair` names a whole raw line: it runs before any rewrite
    return allow, rules


def _call_span(text, start):
    """(end of the call that opens at text[start] == '(', the top-level argument spans) or None when it does not close."""
    depth, quote, args, arg_start, i = 0, None, [], start + 1, start
    while i < len(text):
        c = text[i]
        if quote:
            if c == "\\":
                i += 1
            elif c == quote:
                quote = None
        elif c in "\"'":
            quote = c
        elif c in "([{":
            depth += 1
        elif c in ")]}":
            depth -= 1
            if depth == 0:
                args.append((arg_start, i))
                return i + 1, args
        elif c == "," and depth == 1:
            args.append((arg_start, i))
            arg_start = i + 1
        i += 1
    return None


SWAP_LINE = re.compile(r"^(\s*)(\w+(?:, \w+)+) = (.+)$")


def _top_items(text):
    """The comma-separated items of `text` at bracket depth 0 (strings skipped), or None when a bracket does not close."""
    depth, quote, items, start, i = 0, None, [], 0, 0
    while i < len(text):
        c = text[i]
        if quote:
            if c == "\\":
                i += 1
            elif c == quote:
                quote = None
        elif c in "\"'":
            quote = c
        elif c in "([{":
            depth += 1
        elif c in ")]}":
            depth -= 1
            if depth < 0:
                return None
        elif c == "," and depth == 0:
            items.append(text[start:i].strip())
            start = i + 1
        i += 1
    if depth or quote:
        return None
    items.append(text[start:].strip())
    return items


def swap_tuple(text):
    """J105-EXX (`swap-tuple`): `a, b = x, y`, Python's tuple assignment of as many items as names (none empty or starred),
    becomes `a, b = [x, y]`, the list display it replaced; every other line is left as it is."""
    m = SWAP_LINE.match(text)
    if not m:
        return text
    names, items = m.group(2).split(", "), _top_items(m.group(3))
    if items is None or len(items) != len(names) or any(not i or i.startswith("*") for i in items):
        return text
    return f"{m.group(1)}{m.group(2)} = [{m.group(3)}]"


def unwrap(text, names, rest=None):
    """`name(first, ...)` -> `first`, for each call of one of the named wrappers (innermost first, to a fixed point). With
    `rest` (J105-CFX2), only a call whose other arguments, joined by `, `, match that regex in full."""
    rx = re.compile(r"(?<![\w.])(?:" + "|".join(re.escape(n) for n in names) + r")\(")
    while True:
        for m in reversed(list(rx.finditer(text))):
            span = _call_span(text, m.end() - 1)
            if span:
                end, args = span
                if rest is not None and not rest.fullmatch(", ".join(text[x:y].strip() for x, y in args[1:])):
                    continue
                a, b = args[0]
                text = text[: m.start()] + text[a:b].strip() + text[end:]
                break
        else:
            return text


def binop(text, fn, op):
    """`fn(a, b)` -> `a op b` for each two-argument call of `fn` (innermost first, to a fixed point)."""
    rx = re.compile(r"(?<![\w.])" + re.escape(fn) + r"\(")
    while True:
        for m in reversed(list(rx.finditer(text))):
            span = _call_span(text, m.end() - 1)
            if span and len(span[1]) == 2:
                end, args = span
                (a1, a2), (b1, b2) = args
                text = text[: m.start()] + f"{text[a1:a2].strip()} {op} {text[b1:b2].strip()}" + text[end:]
                break
        else:
            return text


def regex_test(text):
    """`R.search(ARG) is not None` (ARG a `_js_code_units(..)` or an ascii-guarded ternary) and `_js_m_test(R, ARG)` -> `§test(R, ARG)`."""
    rx = re.compile(r"(?<![\w.])([\w\u00a7]+(?:\([^()]*\))?)\.search\(")
    while True:
        for m in reversed(list(rx.finditer(text))):
            span = _call_span(text, m.end() - 1)
            if span and len(span[1]) == 1 and text[span[0] : span[0] + 12] == " is not None":
                end, args = span
                arg = text[args[0][0] : args[0][1]].strip()
                guard = re.fullmatch(r"\((\w+) if \1\.isascii\(\) else _js_code_units\(\1\)\)", arg)
                if guard:
                    arg = guard.group(1)
                elif arg.startswith("_js_code_units(") and arg.endswith(")"):
                    arg = arg[len("_js_code_units(") : -1]
                text = text[: m.start()] + f"{PLACEHOLDER}test({m.group(1)}, {arg})" + text[end + 12 :]
                break
        else:
            break
    return _m_test(text)


def _m_test(text):
    rx = re.compile(r"(?<![\w.])_js_m_test\(")
    while True:
        for m in reversed(list(rx.finditer(text))):
            span = _call_span(text, m.end() - 1)
            if span and len(span[1]) == 2:
                end, args = span
                (a1, a2), (b1, b2) = args
                text = text[: m.start()] + f"{PLACEHOLDER}test({text[a1:a2].strip()}, {text[b1:b2].strip()})" + text[end:]
                break
        else:
            return text


def dispatch_replace(text):
    """`_js_dispatch(S, "replace", _js_m_replace, R, ...)` -> `_js_re_replace(S, R, ...)` (the call a string replace lowers to)."""
    rx = re.compile(r"(?<![\w.])_js_dispatch\(")
    while True:
        for m in reversed(list(rx.finditer(text))):
            span = _call_span(text, m.end() - 1)
            if span and len(span[1]) >= 4:
                end, args = span
                parts = [text[a:b].strip() for a, b in args]
                if parts[1] == '"replace"' and parts[2] == "_js_m_replace":
                    text = text[: m.start()] + "_js_re_replace(" + ", ".join([parts[0], *parts[3:]]) + ")" + text[end:]
                    break
        else:
            return text


THIS_CALL = re.compile(r'(?<![\w.])_js_call_member\(self, "([A-Za-z_]\w*)", "this\.\1", (-1|\d+)\)\(')


def this_call(text):
    """J105-FMX (B2): `_js_call_member(self, "<f>", "this.<f>", <n>)(<args>)` -> `self.<f>(<args>)`, only when <n> is the
    number of top-level arguments that follow (a spread, `-1`, is never explained)."""
    while True:
        for m in reversed(list(THIS_CALL.finditer(text))):
            span = _call_span(text, m.end() - 1)
            if not span:
                continue
            _, args = span
            count = 0 if len(args) == 1 and not text[args[0][0]:args[0][1]].strip() else len(args)
            if m.group(2) != "-1" and int(m.group(2)) == count:
                text = text[: m.start()] + f"self.{m.group(1)}(" + text[m.end():]
                break
        else:
            return text


def regex_method(text, const, method):
    """`_js_re_replace(X, CONST, "")` -> `X.<marker>` and `X.<method>` -> `X.<marker>` (a trim written as a regex replace)."""
    marker = f"{PLACEHOLDER}{const}"
    text = text.replace(f".{method}", marker)
    rx = re.compile(r"(?<![\w.])_js_re_replace\(")
    while True:
        for m in reversed(list(rx.finditer(text))):
            span = _call_span(text, m.end() - 1)
            if span and len(span[1]) == 3:
                end, args = span
                parts = [text[a:b].strip() for a, b in args]
                if parts[1] == const and parts[2] == '""':
                    text = text[: m.start()] + parts[0] + marker + text[end:]
                    break
        else:
            return text


def normalise(line, rules, bases=None):
    """(the line with the changes of the rules applied, the classes that fired). Equal results = the rules explain the pair."""
    used = set()
    for _ in range(4):
        before = line
        for rule in rules:
            if rule["kind"] == "unwrap":
                after = unwrap(line, rule["names"], rule["rest"])
            elif rule["kind"] == "dispatch-replace":
                after = dispatch_replace(line)
            elif rule["kind"] == "regex-method":
                after = regex_method(line, rule["const"], rule["method"])
            elif rule["kind"] == "regex-test":
                after = regex_test(line)
            elif rule["kind"] == "binop":
                after = binop(line, rule["fn"], rule["op"])
            elif rule["kind"] == "this-call":
                after = this_call(line)
            elif rule["kind"] == "twin-names":
                after = re.sub(r"(?<![\w])_?(\w+?)__typed\b", r"\1", line)
                if bases:
                    after = re.sub(r"(?<![\w])_?(" + "|".join(sorted(map(re.escape, bases))) + r")\b", r"\1", after)
            elif rule["kind"] == "pair":
                after = f"{PLACEHOLDER}pair:{rule['removed'][:40]}" if line.strip() in (rule["removed"], rule["added"]) else line
            elif rule["kind"] == "rewrite":
                after = rule["rx"].sub(rule["repl"], line)
            elif rule["kind"] == "swap-tuple":
                after = swap_tuple(line)
            else:
                continue
            if after != line:
                used.add(rule["class"])
                line = after
        if line == before:
            break
    return line[: len(line) - len(line.lstrip())] + " ".join(line.split()), used


TWIN_OR_FN = re.compile(r"^(\s*)(?:async )?def (\w*__typed|_js_fn\d+)\b")


def exempt_lines(text):
    """1-based numbers of the lines inside a `__typed` twin body or a `def _js_fnN` block (a copied or hoisted body: its place
    in the file is the compiler's choice, so the order check leaves it alone)."""
    lines = text.splitlines()
    inside, i = set(), 0
    while i < len(lines):
        m = TWIN_OR_FN.match(lines[i])
        if not m:
            i += 1
            continue
        indent, j = len(m.group(1)), i + 1
        while j < len(lines) and (not lines[j].strip() or len(lines[j]) - len(lines[j].lstrip()) > indent):
            j += 1
        inside.update(range(i + 1, j + 1))
        i = j
    return inside


HOISTED = re.compile(r"_js_fn\d+$")
DEF_LINE = re.compile(r"^(\s*)(?:async )?(?:def|class) (\w+)")


def def_blocks(text):
    """[(path, first line, last line, indent, lines, twin)] of every `def` / `class` block of a module. `path` is the chain of enclosing
    names with a `__typed` suffix dropped (a twin, the generic dispatcher and the reference function share one path); `lines`
    are the (1-based file line number, text) of the block's own lines after its header, nested blocks left out; `twin` is true for
    a `def _f__typed` block, which the compiler may name `_f__typed` for a generic `f`."""
    lines = text.splitlines()
    heads = []  # (index, indent, name)
    for i, line in enumerate(lines):
        m = DEF_LINE.match(line)
        if m:
            heads.append((i, len(m.group(1)), m.group(2)))
    ends = {}
    for i, indent, name in heads:
        j = i + 1
        while j < len(lines) and (not lines[j].strip() or len(lines[j]) - len(lines[j].lstrip()) > indent):
            j += 1
        ends[i] = j
    blocks, stack = [], []
    for i, indent, name in heads:
        while stack and stack[-1][0] >= indent:
            stack.pop()
        stack.append((indent, re.sub(r"__typed$", "", name)))
        names = [s for _, s in stack]
        hoisted = [x for x, s in enumerate(names) if HOISTED.match(s)]
        blocks.append((tuple(names[hoisted[-1]:] if hoisted else names), i, ends[i], indent, name.endswith("__typed")))
    result = []
    for path, i, j, indent, twin in blocks:
        inner = set()
        for p2, a, b, ind2, _ in blocks:
            if a > i and b <= j and ind2 > indent:
                inner.update(range(a + 1, b))
                if HOISTED.match(p2[-1]):
                    inner.add(a)  # a hoisted closure's header: where the compiler puts it is its choice
        body = [(k + 1, lines[k]) for k in range(i + 1, j) if k not in inner and lines[k].strip()]
        result.append((path, i + 1, j, indent, body, twin))
    return result


def anchor_leftovers(out_text, rules):
    """[(\"added\", line number, line)] of the output lines a `line` rule explains whose POSITION is wrong: no diff can place a pure
    addition, so the rule says where it sits (see `load_allow`)."""
    lines = out_text.splitlines()
    wrong = []
    # J105-SCX: a `destructure-guard` line sits right before the read it guards, at its indent: the next non-blank line is
    # `<name> = ...` reading the guarded key of the guarded source.
    if any(r["kind"] == "destructure-guard" for r in rules):
        for i, line in enumerate(lines):
            m = GUARD_RX.match(line)
            if not m:
                continue
            indent, source, _, key = m.groups()
            following = next((l for l in lines[i + 1:] if l.strip()), "")
            same_indent = following[: len(following) - len(following.lstrip())] == indent
            if not (same_indent and guard_reads(following, source, key)):
                wrong.append(("added", i + 1, line))
    for rule in rules:
        if rule["kind"] != "line" or not (rule["next"] or rule["ascending"]) or rule["side"] == "removed":
            continue
        last = None
        for i, line in enumerate(lines):
            m = rule["rx"].search(line)
            if not m:
                continue
            if rule["next"]:
                following = next((l for l in lines[i + 1:] if l.strip()), "")
                if not re.search(rule["next"].replace("{1}", re.escape(m.group(1))), following):
                    wrong.append(("added", i + 1, line))
            if rule["ascending"]:
                number = int(m.group(1))
                if last is not None and number <= last:
                    wrong.append(("added", i + 1, line))
                last = number
    return wrong


def zone_leftovers(ref_text, out_text, rules, n):
    """The order check of every body (J105-CHX): each `def` block of the output (a typed twin, the generic dispatcher, a hoisted
    `_js_fnN`, an ordinary function) is paired with the reference block of the same path and its own lines are aligned
    with the same monotone pairing as a file (normalised lines, no relocate). Returns ([unexplained (side, no, line)],
    [lines of the output in blocks with no counterpart])."""
    ref_by_path = {}
    for path, first, last, indent, body, twin in def_blocks(ref_text):
        ref_by_path.setdefault(path, []).append((indent, body))
    seen = {}
    leftovers, unpaired = [], []
    for path, first, last, indent, body, twin in def_blocks(out_text):
        if twin and path not in ref_by_path and path[-1].startswith("_"):
            path = path[:-1] + (path[-1][1:],)  # twin-names: `_f__typed` is the twin of a generic `f`
        if path not in ref_by_path:
            unpaired += [no for no, _ in body]
            continue
        k = seen.get(path, 0)
        seen[path] = k + 1
        r_indent, r_body = ref_by_path[path][min(k, len(ref_by_path[path]) - 1)]
        rel = lambda text, ind: text[min(ind, len(text) - len(text.lstrip())):]
        a = [n(rel(line, r_indent))[0] for _, line in r_body]
        b = [n(rel(line, indent))[0] for _, line in body]
        rest = {"removed": [], "added": []}  # (line number, line, normalised) of every line the monotone pairing leaves over
        for op, i1, i2, j1, j2 in difflib.SequenceMatcher(None, a, b, autojunk=False).get_opcodes():
            if op == "equal":
                continue
            removed, added = r_body[i1:i2], body[j1:j2]
            for tag, k1, k2, l1, l2 in difflib.SequenceMatcher(None, a[i1:i2], b[j1:j2], autojunk=False).get_opcodes():
                if tag == "equal":
                    continue
                for side, items, norm in (("removed", removed[k1:k2], a[i1:i2][k1:k2]), ("added", added[l1:l2], b[j1:j2][l1:l2])):
                    rest[side] += [(number, line, text) for (number, line), text in zip(items, norm)]
        # a `line` rule explains a PURE addition or deletion: a leftover whose normalised text is also a leftover of the other
        # side was moved inside the body (its place changed), and a move is never explained by a rule
        moved = {side: collections.Counter(text for _, _, text in rest[side]) for side in rest}
        for side, other in (("removed", "added"), ("added", "removed")):
            for number, line, text in rest[side]:
                if moved[other][text] > 0:
                    moved[other][text] -= 1
                elif pure_rule(rules, side, line):
                    continue
                leftovers.append((side, number, line))
    return leftovers, unpaired


def unchecked_lines(ref_text, out_text, rules):
    """How many lines of the output sit in a `def` block that has no counterpart in the reference (a function the compiler adds, as
    a new typed twin): their order has nothing to be checked against, so the count is recorded and may not grow."""
    bases = set(re.findall(r"(?<![\w])_?(\w+?)__typed\b", ref_text + "\n" + out_text))
    return len(zone_leftovers(ref_text, out_text, rules, lambda line: normalise(line, rules, bases))[1])


ARITY_HEAD = re.compile(r"^(\s*)((?:async )?def )(\w+)\((.*)\):$")


def _head_params(text):
    return [p.strip() for p in text.split(",")] if text.strip() else []


def def_arity_heads(ref_text, out_text, rules, name):
    """J105-FMX (driver ruling `def-arity-head`): -> (output text, {class: lines}). An output `def` head line of a function the
    rule names for file `name` (a module function read as a value; its `__typed` twin too), whose parameters are each
    `<p>=_JS_UNDEFINED` followed by `*_js_extra`, is put back to the reference head line of the same indent, keyword and name
    whose parameters are the same names in the same order, each bare or `=_JS_UNDEFINED`. Nothing else changes: any other
    default, a renamed or reordered parameter, a body line or a function the rule does not name is left to the line rule (and
    stays unexplained)."""
    own = [(r["class"], set(r["functions"].get(name, ()))) for r in rules if r["kind"] == "def-arity-head"]
    own = [(cls, fns) for cls, fns in own if fns]
    if not own:
        return out_text, {}
    heads = collections.defaultdict(list)
    for line in ref_text.splitlines():
        m = ARITY_HEAD.match(line)
        if m:
            heads[m.group(1, 2, 3)].append((line, _head_params(m.group(4))))
    hits = collections.Counter()
    lines = out_text.splitlines(keepends=True)
    for i, raw in enumerate(lines):
        body = raw.rstrip("\n")
        m = ARITY_HEAD.match(body)
        if not m:
            continue
        fn = m.group(3)
        bases = {fn}
        if fn.endswith("__typed"):
            bases |= {fn[:-7], fn[1:-7]} if fn.startswith("_") else {fn[:-7]}
        cls = next((c for c, fns in own if bases & fns), None)
        params = _head_params(m.group(4))
        if cls is None or not params or params[-1] != "*_js_extra":
            continue
        named = [re.fullmatch(r"(\w+)=_JS_UNDEFINED", p) for p in params[:-1]]
        if not all(named):
            continue
        names = [x.group(1) for x in named]
        for ref_line, ref_params in heads.get(m.group(1, 2, 3), []):
            if len(ref_params) == len(names) and all(
                    rp in (nm, f"{nm}=_JS_UNDEFINED") for rp, nm in zip(ref_params, names)):
                lines[i] = ref_line + raw[len(body):]
                hits[cls] += 1
                break
    return "".join(lines), dict(hits)


def classify_file(ref_text, out_text, rules, name=None):
    """-> ({class: hunks}, [unexplained lines as (side, line number, text)], import_block_differs).

    Per changed LINE, never per hunk. In each difflib hunk both sides are normalised by the `unwrap` and `rewrite` rules (the
    tokens a class names go to a placeholder or are unwrapped on both sides) and the normalised lines are paired: a line is
    explained when it pairs with a line of the other side. An unpaired line is explained only when a `line` rule of its side
    matches it, or (`relocate` context in the hunk) when its normalised text is a line of the other side elsewhere in the file
    (a typed twin is a copy of a body). Anything else is unexplained and carries its file line number.

    Order (J105-CH1): a line explained only because it MOVED (its normalised text is a leftover of the other side) must still
    sit between the same aligned lines on both sides: the number of aligned (equal or paired) lines before it must be the same
    in the reference and in the output. Otherwise two adjacent statements could be exchanged unseen. Lines inside a `__typed`
    twin body or a `def _js_fnN` block (and aligned lines inside them) are left out of that file-level check and ordered by the
    body check instead (J105-CHX, `zone_leftovers`): every `def` block of the output (twin, generic dispatcher, hoisted closure,
    ordinary function) is aligned with the reference block of the same name with the same monotone pairing and no relocate, so a
    reordering inside any body leaves lines over; a `line` rule explains only a PURE addition or deletion, never a move. The
    position of a pure addition is the rule's own claim (`anchor_leftovers`: `next`, `ascending`).
    A rule with `only_files` (J105-TF2X) applies only in a file it names.
    """
    rules = rules_of(rules, name)
    out_text, head_hits = def_arity_heads(ref_text, out_text, rules, name)
    base, base_block = split_import_block(ref_text)
    new, new_block = split_import_block(out_text)
    base_text, new_text = [line for _, line in base], [line for _, line in new]
    norm = {}
    bases = set(re.findall(r"(?<![\w])_?(\w+?)__typed\b", ref_text + "\n" + out_text))

    def n(line):
        if line not in norm:
            norm[line] = normalise(line, rules, bases)
        return norm[line]

    other = {
        True: {
            "removed": collections.Counter(n(line)[0] for line in new_text if line.strip()),
            "added": collections.Counter(n(line)[0] for line in base_text if line.strip()),
        },
        False: {
            "removed": collections.Counter(n(line)[0].lstrip() for line in new_text if line.strip()),
            "added": collections.Counter(n(line)[0].lstrip() for line in base_text if line.strip()),
        },
    }
    counts = collections.Counter()
    leftover = {"removed": [], "added": []}
    changed = []
    anchors = []  # (reference line number, output line number) of every aligned non-blank pair
    for op, i1, i2, j1, j2 in difflib.SequenceMatcher(None, base_text, new_text, autojunk=False).get_opcodes():
        if op == "equal":
            anchors += [(a[0], b[0]) for a, b in zip(base[i1:i2], new[j1:j2]) if a[1].strip()]
            continue
        removed = [(no, line) for no, line in base[i1:i2] if line.strip()]
        added = [(no, line) for no, line in new[j1:j2] if line.strip()]
        if not removed and not added:
            continue
        changed += [line for _, line in removed + added]
        classes = set()
        normal_removed, normal_added = [n(line)[0] for _, line in removed], [n(line)[0] for _, line in added]
        for tag, k1, k2, l1, l2 in difflib.SequenceMatcher(None, normal_removed, normal_added, autojunk=False).get_opcodes():
            if tag == "equal":
                for (no_a, a), (no_b, b) in zip(removed[k1:k2], added[l1:l2]):
                    classes |= n(a)[1] | n(b)[1]
                    anchors.append((no_a, no_b))
                continue
            for side, items in (("removed", removed[k1:k2]), ("added", added[l1:l2])):
                for number, line in items:
                    rule = pure_rule(rules, side, line)
                    if rule:
                        classes.add(rule["class"])
                    else:
                        leftover[side].append((number, line))
        for name in classes:
            counts[name] += 1
    # a file with a `relocate` context (typed twins, block-scoped closures) may move a line, or copy a body: a leftover line is
    # explained when its normalised text is a leftover of the other side (moved) or a line of the other side's file (copied)
    unexplained = []
    contexts = [
        r for r in rules
        if r["kind"] == "relocate"
        and any(r["rx"].search(line) for line in changed)
    ]
    moved = []  # (side, line number, line, class) explained only because the other side has the same normalised leftover
    for r in contexts:
        key = (lambda s: s) if r["indent"] else (lambda s: s.lstrip())
        gone = collections.Counter(key(n(line)[0]) for _, line in leftover["removed"])
        came = collections.Counter(key(n(line)[0]) for _, line in leftover["added"])
        for side, mine, theirs, whole in (
            ("removed", gone, came, other[r["indent"]]["removed"]),
            ("added", came, gone, other[r["indent"]]["added"]),
        ):
            keep = []
            for number, line in leftover[side]:
                text = key(n(line)[0])
                if theirs[text] > 0:
                    theirs[text] -= 1
                    counts[r["class"]] += 1
                    moved.append((side, number, line, r["class"], text))
                elif whole[text] > 0:
                    whole[text] -= 1
                    counts[r["class"]] += 1
                else:
                    keep.append((number, line))
            leftover[side] = keep
    if moved:
        skip_ref, skip_out = exempt_lines(ref_text), exempt_lines(out_text)
        kept = [(a, b) for a, b in anchors if a not in skip_ref and b not in skip_out]
        before = {"removed": sorted(a for a, _ in kept), "added": sorted(b for _, b in kept)}
        skipped = {"removed": skip_ref, "added": skip_out}
        place = {}  # (class, text) -> {side: Counter of aligned lines before each moved line}
        for side, number, line, cls, text in moved:
            if number in skipped[side]:
                continue
            at = bisect.bisect_left(before[side], number)
            place.setdefault((cls, text), {"removed": collections.Counter(), "added": collections.Counter()})[side][at] += 1
        for side, number, line, cls, text in moved:
            if number in skipped[side]:
                continue
            other_side = "added" if side == "removed" else "removed"
            at = bisect.bisect_left(before[side], number)
            same = place[(cls, text)]
            if same[other_side][at] > 0:
                continue
            counts[cls] -= 1
            if counts[cls] <= 0:
                del counts[cls]
            leftover[side].append((number, line))
    for side in ("removed", "added"):
        unexplained += [(side, number, line) for number, line in sorted(leftover[side])]
    seen = {(side, number) for side, number, _ in unexplained}
    unexplained += [item for item in zone_leftovers(ref_text, out_text, rules, n)[0] + anchor_leftovers(out_text, rules)
                    if item[:2] not in seen]
    counts.update(head_hits)
    return dict(counts), unexplained, base_block != new_block


SORT_BIND = re.compile(r"^(\s*)(\w+) = _js_m_sort\(")
ROW_FOR = re.compile(r"^(\s*)for (_js_r\d+) in (\w+):$")
ROWS_WRAPPED = r'^{ind}for {targets} in _js_rows\(\({name} if type\({name}\) in _JS_FOR_OF_TYPES else _js_for_of\({name}, ("[\w$]+"), False\)\), {k}, {idx}\):$'
TEMP = re.compile(r"\b_js_(r|arg)(\d+)\b")
DEF_HEAD = re.compile(r"^(\s*)(?:async )?def (\w+)\((.*)\):$")


def _row_bind(line, temp, indent):
    """(targets, count, indices) of `<targets> = T if type(T) is list and len(T) == K else _js_row(T, K, I)`, or None."""
    t = re.escape(temp)
    m = re.match(rf"^{re.escape(indent)}    (\w+(?:, \w+)*) = {t} if type\({t}\) is list and len\({t}\) == (\d+) "
                 rf"else _js_row\({t}, \2, (\(\d+(?:, \d+)*,?\))\)$", line)
    return m.groups() if m else None


def _bound_by_sort(lines, at, name, indent):
    """The last assignment to `name` before line `at`, inside the same `def`, is `name = _js_m_sort(...)`."""
    for k in range(at - 1, -1, -1):
        line = lines[k]
        head = DEF_HEAD.match(line)
        if head and len(head.group(1)) < len(indent):
            return False
        m = re.match(rf"^\s*{re.escape(name)} = ", line)
        if m:
            return bool(SORT_BIND.match(line))
    return False


def _block_end(lines, i):
    indent = len(lines[i]) - len(lines[i].lstrip())
    j = i + 1
    while j < len(lines) and (not lines[j].strip() or len(lines[j]) - len(lines[j].lstrip()) > indent):
        j += 1
    while j > i + 1 and not lines[j - 1].strip():
        j -= 1
    return j


def _same_but_temps(a, b):
    """`a` and `b` are the same lines up to one consistent, one-to-one renaming of the `_js_rN` / `_js_argN` temps."""
    if len(a) != len(b):
        return False
    there, back = {}, {}
    for x, y in zip(a, b):
        tx, ty = TEMP.findall(x), TEMP.findall(y)
        if len(tx) != len(ty) or TEMP.sub("\u00a7", x) != TEMP.sub("\u00a7", y):
            return False
        for p, q in zip(tx, ty):
            if p[0] != q[0] or there.setdefault(p, q) != q or back.setdefault(q, p) != p:
                return False
    return True


LEN_CMP = re.compile(r"\blen\((\w+)\) (!=|==) (\w+\([\w.]*\)|[\w.]+)")


def _sort_length(lines, at, out_set):
    """Step 1b: the line with every `len(S) != X` / `len(S) == X`, `S` a local last bound by `S = _js_m_sort(...)`, written as
    `not _js_strict_eq(_js_len(S), X)` / `_js_strict_eq(_js_len(S), X)`, when the output holds exactly that line; else None.
    For a list `_js_len` is `len` and two ints are strictly equal when `==` says so."""
    line = lines[at]
    indent = line[: len(line) - len(line.lstrip())]
    found = [m for m in LEN_CMP.finditer(line) if _bound_by_sort(lines, at, m.group(1), indent)]
    if not found:
        return None
    for m in reversed(found):
        text = f"_js_strict_eq(_js_len({m.group(1)}), {m.group(3)})"
        line = line[: m.start()] + ("not " + text if m.group(2) == "!=" else text) + line[m.end():]
    return line if line in out_set else None


def undo_sort_rows(ref_text, out_text):
    """J105-NG2X (NG2R B1): `.sort()`'s answer is claimed an array only on a receiver proven one, so a row loop over the
    answer of a sort on any other receiver is the general `for <targets> in _js_rows(<for-of wrap of S>, K, I)` where the
    reference iterates `S` and destructures each element through a `_js_rN` temp. Returns the REFERENCE rewritten to what
    that change makes of it, or None when it does not apply. Each step proves its own equivalence:

    1b. `len(S) != X` / `len(S) == X` on such an `S` becomes `not _js_strict_eq(_js_len(S), X)` / `_js_strict_eq(...)` where
       the output holds exactly that line (`_sort_length`).
    1. A two-line row loop `for T in S:` / `<targets> = T if type(T) is list and len(T) == K else _js_row(T, K, I)`, `S` a
       local the same `def` last bound by `S = _js_m_sort(...)`, becomes the one line the output holds for it (the same
       indentation, targets, `S`, `K` and `I`, wrapped by `_js_for_of(S, "<name>", False)`): `_js_rows` destructures each
       element exactly as the two lines do.
    2. A typed twin `_f__typed` the output collapsed (no `def _f__typed`, a line `_f__typed = f`) is removed with the
       guarded entry `if ...: / return _f__typed(<the same parameters>)` of `f`, and the alias written after `f`, only
       when the twin's body equals `f`'s other lines up to a one-to-one renaming of temps: the twin was a copy.
    3. The module's `_js_rN` temps, renumbered by the loops that no longer need one, are renamed one-to-one in order of
       first use to the output's (the same count, a bijection): a temp is a name of one loop.
    Steps 2 and 3 run only after step 1 rewrote a loop, and every other line is classified as before."""
    lines, out_lines = ref_text.splitlines(), out_text.splitlines()
    out_set = set(out_lines)
    rewritten, touched = [], set()
    i = 0
    while i < len(lines):
        length = _sort_length(lines, i, out_set)
        if length is not None:
            touched.add(len(rewritten))
            rewritten.append(length)
            i += 1
            continue
        m = ROW_FOR.match(lines[i])
        bind = m and i + 1 < len(lines) and _row_bind(lines[i + 1], m.group(2), m.group(1))
        if bind and _bound_by_sort(lines, i, m.group(3), m.group(1)):
            indent, name = m.group(1), m.group(3)
            pattern = re.compile(ROWS_WRAPPED.format(ind=re.escape(indent), targets=re.escape(bind[0]), name=re.escape(name),
                                                     k=re.escape(bind[1]), idx=re.escape(bind[2])))
            found = next((line for line in out_lines if pattern.match(line)), None)
            if found is not None:
                touched.add(len(rewritten))
                rewritten.append(found)
                i += 2
                continue
        rewritten.append(lines[i])
        i += 1
    if not touched:
        return None
    lines = rewritten
    # 2. collapsed twins
    for i in range(len(lines)):
        head = DEF_HEAD.match(lines[i]) if i < len(lines) else None
        if not head or head.group(1) or not head.group(2).endswith("__typed"):
            continue
        twin = head.group(2)
        base = twin[: -len("__typed")].lstrip("_") if twin.startswith("_") else twin[: -len("__typed")]
        candidates = [base, "_" + base] if twin.startswith("_") else [base]
        alias = next((f"{twin} = {b}" for b in candidates if f"{twin} = {b}" in out_set), None)
        if alias is None or any(DEF_HEAD.match(l) and DEF_HEAD.match(l).group(2) == twin for l in out_lines):
            continue
        base_name = alias.split(" = ", 1)[1]
        b_at = next((k for k, l in enumerate(lines) if (h := DEF_HEAD.match(l)) and not h.group(1) and h.group(2) == base_name), None)
        if b_at is None or head.group(3) != DEF_HEAD.match(lines[b_at]).group(3):
            continue
        t_end, b_end = _block_end(lines, i), _block_end(lines, b_at)
        if not any(i < k < t_end or b_at < k < b_end for k in touched):
            continue
        params = ", ".join(p.split("=")[0].split(":")[0].strip() for p in head.group(3).split(",") if p.strip())
        entry = lines[b_at + 1 : b_at + 3]
        if (len(entry) != 2 or not re.match(r"^    if .+:$", entry[0])
                or entry[1] != f"        return {twin}({params})"):
            continue
        if not _same_but_temps(lines[i + 1 : t_end], lines[b_at + 3 : b_end]):
            continue
        # remove the twin (and the blank lines that separate it from what follows), the guarded entry; write the alias
        t_stop = t_end
        while t_stop < len(lines) and not lines[t_stop].strip():
            t_stop += 1
        new = lines[:i] + lines[t_stop:]
        shift = t_stop - i if b_at > i else 0
        b_at -= shift
        b_end -= shift
        new = new[: b_at + 1] + new[b_at + 3 : b_end] + ["", "", alias] + new[b_end:]
        lines = new
        break
    # 3. temps renumbered one-to-one in order of first use
    def order(text_lines):
        seen = []
        for line in text_lines:
            for kind, number in TEMP.findall(line):
                if kind == "r" and number not in seen:
                    seen.append(number)
        return seen
    mine, theirs = order(lines), order(out_lines)
    if mine != theirs and len(mine) == len(theirs):
        mapping = dict(zip(mine, theirs))
        lines = [TEMP.sub(lambda t: f"_js_r{mapping[t.group(2)]}" if t.group(1) == "r" else t.group(0), line) for line in lines]
    return "\n".join(lines) + ("\n" if ref_text.endswith("\n") else "")


PUSH_BIND = re.compile(r"^( *)(_js_v\d+) = (.+)$")
PUSH_CALL = re.compile(r"^( *)_js_m_push\((\w+), (.+)\)$")
INT_BOUND = re.compile(r"\(type\((_js_v\d+) := (\w+\[\d+\])\) is int and -2\*\*53 <= \1 <= 2\*\*53 or _js_number_is_integer\(\1\)\)")
INT_HELPER = re.compile(r"(?<![\w.])(?<! or )_js_number_is_integer\((\w+\[\d+\])\)")
FUNCTION = re.compile(r"^(\s*)(?:async )?def (\w+)\((.*)\).*:$")


def _function_of(lines, at):
    """(first line, line after the last) of the innermost `def` block that holds line `at`; the module's lines outside one."""
    indent = len(lines[at]) - len(lines[at].lstrip())
    for k in range(at - 1, -1, -1):
        line = lines[k]
        own = len(line) - len(line.lstrip())
        if not line.strip() or own >= indent:
            continue
        indent = own
        if FUNCTION.match(line):
            return k, _block_end(lines, k)
    return 0, len(lines)


def _uses(lines, name):
    return sum(len(re.findall(rf"(?<!\w){re.escape(name)}(?!\w)", line)) for line in lines)


class _Bindings(ast.NodeVisitor):
    """How often each scope of a module binds each name, every form of binding counted: a parameter, `=`, `+=`, `:=`, `for`,
    `with .. as`, `*out`, a tuple of any of these, `import`, `def`, `del`. A nested `nonlocal` or `global` binds the outer one."""

    def __init__(self, text):
        self.scopes = []  # (first line, last line, kind, parent, names)
        self.outer = {}  # (scope, name) -> "nonlocal" | "global"
        self.at = self._open(ast.parse(text), "module", None)

    def _open(self, node, kind, parent):
        self.scopes.append((getattr(node, "lineno", 0), getattr(node, "end_lineno", sys.maxsize), kind, parent, collections.Counter()))
        outside, self.at = getattr(self, "at", None), len(self.scopes) - 1
        opened = self.at
        for child in ast.iter_child_nodes(node):
            self.visit(child)
        self.at = outside
        return opened

    def _bind(self, name, at=None):
        at = self.at if at is None else at
        way = self.outer.get((at, name))
        if way == "global":
            at = 0
        elif way == "nonlocal":
            at = self._up(at)
            while self.scopes[at][3] is not None and not self.scopes[at][4][name]:
                at = self._up(at)
        self.scopes[at][4][name] += 1

    def _up(self, at):
        """The scope a name `at` does not bind is looked up in: a class's names are not seen from its methods."""
        at = self.scopes[at][3]
        while self.scopes[at][2] == "class":
            at = self.scopes[at][3]
        return at

    def visit_Global(self, node):
        self.outer.update({(self.at, name): "global" for name in node.names})

    def visit_Nonlocal(self, node):
        self.outer.update({(self.at, name): "nonlocal" for name in node.names})

    def visit_Name(self, node):
        if not isinstance(node.ctx, ast.Load):
            self._bind(node.id)

    def visit_NamedExpr(self, node):
        # In a comprehension it binds the name of the function around it.
        at = self.at
        while self.scopes[at][2] == "comprehension":
            at = self.scopes[at][3]
        self._bind(node.target.id, at)
        self.visit(node.value)

    def visit_arg(self, node):
        self._bind(node.arg)

    def visit_alias(self, node):
        self._bind((node.asname or node.name).split(".")[0])

    def visit_ExceptHandler(self, node):
        if node.name:
            self._bind(node.name)
        self.generic_visit(node)

    def visit_FunctionDef(self, node):
        self._bind(node.name)
        self._open(node, "def", self.at)

    visit_AsyncFunctionDef = visit_FunctionDef

    def visit_ClassDef(self, node):
        self._bind(node.name)
        self._open(node, "class", self.at)

    def visit_Lambda(self, node):
        self._open(node, "lambda", self.at)

    def visit_ListComp(self, node):
        self._open(node, "comprehension", self.at)

    visit_SetComp = visit_DictComp = visit_GeneratorExp = visit_ListComp

    def assigned(self, line, name):
        """The binding `name` read by the statement at `line` (from 1) is assigned after its declaration: the innermost `def`
        that binds it (or the module) binds it at least twice."""
        at = max((k for k, scope in enumerate(self.scopes) if scope[0] <= line <= scope[1] and scope[2] in ("module", "def", "class")),
                 key=lambda k: (self.scopes[k][0], k))
        while not self.scopes[at][4][name] and self.scopes[at][3] is not None:
            at = self._up(at)
        return self.scopes[at][4][name] >= 2


RECEIVER_OPEN = re.compile(r"(?<![\w.])(?:_js_m_(\w+)|_js_invoke|_js_dispatch)\($")
RECEIVER_BOUND = re.compile(r"(?<![\w.])(_js_o\d+) if \(\1 := ")
RECEIVER_NAME = re.compile(r"(?<![\w.])([A-Za-z_]\w*) if \1 is not None and \1 is not _JS_UNDEFINED else _js_get\(\1, \"([\w$]+)\"\)")
RECEIVER_CALL = re.compile(r"(?<![\w.])_js_recv\(")
RECEIVER_STMT = re.compile(r"^( *)if (\w+) is None or \2 is _JS_UNDEFINED:$")
RECEIVER_IMPORTS = ("_js_get", "_JS_UNDEFINED", "_js_recv")
# the compiler's `TOTAL` helpers (src/lower/receiver.rs): a call of one runs nothing of the program and cannot throw
STILL_CALL = re.compile(r"(?<![\w.])(?:_js_is_nullish|_js_regexp_fresh|_js_strict_eq|_js_truthy|_js_typeof|len|ord|type)\(")


def _acts(item):
    """Evaluating the argument `item` calls, reads a member or indexes, so it can run code of the program or throw."""
    bare = STILL_CALL.sub("(", re.sub(r'"(?:[^"\\]|\\.)*"', '""', item))
    return not item.startswith("lambda ") and bool(re.search(r"\w[(\[]|[)\]][(\[]|\w\.[A-Za-z_]", bare))


def _receiver_check(line, scope):
    """(start, end, receiver) of the first check in `line` that its call explains, or None. A check is one of the compiler's three
    expression forms, whole; its call opens right before it, calls the method the check names, and has an argument that acts."""
    found = []
    for m in RECEIVER_NAME.finditer(line):
        found.append((m.start(), m.end(), m[1], m[2]))
    for m in RECEIVER_BOUND.finditer(line):
        open_at = line.index("(", m.start())
        span = _call_span(line, open_at)
        rest = span and re.compile(re.escape(f" is not None and {m[1]} is not _JS_UNDEFINED else _js_get({m[1]}, ") + r'"([\w$]+)"\)').match(line, span[0])
        if rest and _uses(scope, m[1]) == 4:
            found.append((m.start(), rest.end(), line[m.end() : span[0] - 1], rest[1]))
    for m in RECEIVER_CALL.finditer(line):
        span = _call_span(line, m.end() - 1)
        if span and len(span[1]) == 2:
            receiver, key = (line[a:b].strip() for a, b in span[1])
            found.append((m.start(), span[0], receiver, key.strip('"')))
    for start, end, receiver, name in sorted(found):
        head = RECEIVER_OPEN.search(line, 0, start)
        span = head and _call_span(line, start - 1)
        if not span or span[1][0] != (start, end):
            continue
        items = [line[a:b].strip() for a, b in span[1][1:]]
        if head[1] is None:
            if not items or items[0] != f'"{name}"':
                continue
            items = items[1:]
        elif head[1] != name:
            continue
        if any(_acts(item) for item in items):
            return start, end, receiver
    return None


def undo_receiver(ref_text, out_text, rules):
    """J105-LMF5b, `receiver-first` (driver ruling 2026-12-24): JS reads `v.m` before it runs an argument of `v.m(ARGS)`, so a
    nullish `v` throws first; the reference's compiler ran the arguments first. The check goes back to the receiver alone, only
    where it is the first argument of the call it belongs to: the same receiver in each of its reads (a `_js_oN` is read by its
    check alone), the same method name in the check and in the call, and an argument that acts. The statement form is undone
    only right before the bound item and the guarded store of a loop's `push` to the same name. An imported name that only
    the checks needed goes with them. -> (text, the output line number of each of its lines, {class: checks undone})."""
    cls = next((r["class"] for r in rules if r["kind"] == "receiver-first"), None)
    lines = out_text.splitlines()
    if cls is None:
        return out_text, list(range(1, len(lines) + 1)), {}
    text, origin, undone, i = [], [], 0, 0
    while i < len(lines):
        line = lines[i]
        m = RECEIVER_STMT.match(line)
        if m and i + 6 < len(lines) and lines[i + 1] == f'{m[1]}    _js_get({m[2]}, "push")':
            bound = PUSH_BIND.match(lines[i + 2])
            if bound and bound[1] == m[1] and _acts(bound[3]) and lines[i + 3 : i + 7] == _guarded_store(m[1], m[2], bound[2]):
                undone += 1
                i += 2
                continue
        lo, hi = _function_of(lines, i) if "_js_o" in line else (0, 0)
        while check := _receiver_check(line, lines[lo:hi]):
            line = line[: check[0]] + check[2] + line[check[1] :]
            undone += 1
        text.append(line)
        origin.append(i + 1)
        i += 1
    if not undone:
        return out_text, list(range(1, len(lines) + 1)), {}
    block = [f"    {name}," for name in RECEIVER_IMPORTS]
    held = split_import_block(ref_text)[1]
    produced = split_import_block("\n".join(text))
    drop = {entry for entry in produced[1] if entry in block and entry not in held
            and not _uses([line for _, line in produced[0]], entry.strip(" ,"))}
    kept = [(line, no) for line, no in zip(text, origin) if line not in drop]
    return "\n".join(line for line, _ in kept) + ("\n" if out_text.endswith("\n") else ""), [no for _, no in kept], {cls: undone}


# the names a plain object inherits (dictionary/ecma/object.toml, `object-prototype`) that a call can name here: a plain
# object is asked for its own key of one, so the question has another test (src/lower/object_methods.rs `declares`)
OBJECT_PROTOTYPE = ("hasOwnProperty", "isPrototypeOf", "propertyIsEnumerable", "toLocaleString", "toString", "valueOf")
ASKED_OPEN = re.compile(r'\(_js_call_member\((\w+), "([\w$]+)", ("(?:[^"\\]|\\.)*"), (-?\d+)\)\(')
ASKED_LAMBDA = re.compile(r'\(lambda _js_o: _js_call_member\(_js_o, "([\w$]+)", ("(?:[^"\\]|\\.)*"), (-?\d+)\) if ')


def _asked_test(name, first, key):
    if key in OBJECT_PROTOTYPE:
        return f'("{key}" in {name} if type({first}) is dict else isinstance({name}, dict))'
    return f"isinstance({first}, dict)"


def _checked(name, first, key):
    return f'{name} if {first} is not None and {name} is not _JS_UNDEFINED else _js_get({name}, "{key}")'


def _named_for(text, count, key, args):
    """The error text ends in the method's name, and the count is that of the arguments (-1: a spread)."""
    return text[1:-1].split(".")[-1] == key and int(count) == (-1 if any(a.startswith("*") for a in args) else len(args))


def _items(line, open_at):
    span = _call_span(line, open_at)
    return (span[0], [line[a:b].strip() for a, b in span[1] if line[a:b].strip()]) if span else (len(line) + 1, [])


def _question(line, scope):
    """(start, end, the plain call) of the first question in `line` that its own plain call explains, or None."""
    for m in ASKED_OPEN.finditer(line):
        name, key, text, count = m.groups()
        end, _ = _items(line, m.start())
        at, args = _items(line, m.end() - 1)
        if end > len(line) or not _named_for(text, count, key, args) or not line.startswith(" if ", at):
            continue
        at += len(" if ")
        first = name
        if re.fullmatch(r"_js_o\d+", name):
            bind = re.search(rf"\({name} := ", line[at:end])
            opened = at + bind.start() if bind else None
            first = line[opened + 1 : _items(line, opened)[0] - 1] if bind else ""
            if not first or _uses(scope, name) != _uses([line[m.start() : end]], name):
                continue
        test = _asked_test(name, first, key) + " else "
        if not line.startswith(test, at):
            continue
        at += len(test)
        head = re.compile(rf"(_js_m_{re.escape(key)}|_js_dispatch|_js_fn_{re.escape(key)})\(").match(line, at)
        if not head:
            continue
        close, items = _items(line, head.end() - 1)
        extra = {"_js_dispatch": [f'"{key}"', f"_js_m_{key}"], f"_js_fn_{key}": [text]}.get(head[1], [])
        checked = items and items[0] == _checked(name, name, key)
        if close != end - 1 or not items or not (checked or items[0] == name) or items[1:] != extra + args:
            continue
        if checked and not any(_acts(a) for a in args):
            continue
        value = first.removeprefix(f"{name} := ")
        receiver = _checked(name, f"({first})", key) if checked and first != name else items[0] if checked else value
        return m.start(), end, f"{head[1]}({', '.join([receiver, *items[1:]])})"
    for m in ASKED_LAMBDA.finditer(line):
        key, text, count = m.groups()
        for helper, extra in ((f"_js_m_{key}", ""), ("_js_dispatch", f'"{key}", _js_m_{key}, '), (f"_js_fn_{key}", f"{text}, ")):
            rest = f"{_asked_test('_js_o', '_js_o', key)} else lambda *_js_a: {helper}(_js_o, {extra}*_js_a))("
            if not line.startswith(rest, m.end()):
                continue
            at, receiver = _items(line, m.end() + len(rest) - 1)
            end, args = _items(line, at) if line.startswith("(", at) else (len(line) + 1, [])
            if end <= len(line) and len(receiver) == 1 and _named_for(text, count, key, args):
                return m.start(), end, f"{helper}({receiver[0]}, {extra}{', '.join(args)})"
    return None


def undo_asked(ref_text, out_text, rules):
    """J105-LMF6b, `own-method-asked` (driver ruling 2026-12-24): JS looks `v.m` up on `v` first, so where an object of the
    compile may have an own `m` that the builtin's helper would not call as JS does, `v` is asked at run time and an own method
    is called itself; the reference's compiler called the helper alone. The question goes back to the plain call it holds, only
    where the receiver, the method's name and the arguments of both its calls are the same and its test is the compiler's, whole;
    a `_js_oN` it binds is read by it alone. `_js_call_member` leaves the imports when only questions read it.
    -> (text, the output line number of each of its lines, {class: questions undone})."""
    cls = next((r["class"] for r in rules if r["kind"] == "own-method-asked"), None)
    lines, undone = out_text.splitlines(), 0
    for i, line in enumerate(lines):
        if "_js_call_member(" not in line:
            continue
        lo, hi = _function_of(lines, i)
        while cls and (asked := _question(line, lines[lo:i] + [line] + lines[i + 1 : hi])):
            line = line[: asked[0]] + asked[2] + line[asked[1] :]
            undone += 1
        lines[i] = line
    origin = list(range(1, len(lines) + 1))
    if not undone:
        return out_text, origin, {}
    entry = "    _js_call_member,"
    produced = split_import_block("\n".join(lines))
    if entry not in split_import_block(ref_text)[1] and not _uses([line for _, line in produced[0]], "_js_call_member"):
        kept = [(line, no) for line, no in zip(lines, origin) if line != entry]
        lines, origin = [line for line, _ in kept], [no for _, no in kept]
    return "\n".join(lines) + ("\n" if out_text.endswith("\n") else ""), origin, {cls: undone}


def undo_rewrites(ref_text, out_text, rules):
    """`undo_asked`, `undo_receiver` on what it leaves (the plain call of a question holds its receiver's check), then `undo_push`
    (a receiver's check stands inside or before the push it belongs to), then `undo_weak_claim`."""
    text, asked, questions = undo_asked(ref_text, out_text, rules)
    text, first, receivers = undo_receiver(ref_text, text, rules)
    text, second, pushes = undo_push(ref_text, text, rules)
    text, third, weak = undo_weak_claim(ref_text, text, rules)
    return text, [asked[first[second[no - 1] - 1] - 1] for no in third], {**questions, **receivers, **pushes, **weak}


def undo_weak_claim(ref_text, out_text, rules):
    """J105-LM8c, `weak-claim` (weak_claim.py): the careful text of the output goes back to the reference's. -> (text, the
    output line number of each of its lines, {class: places undone})."""
    cls = next((r["class"] for r in rules if r["kind"] == "weak-claim"), None)
    if cls is None:
        return out_text, list(range(1, len(out_text.splitlines()) + 1)), {}
    # A rule with `only_files` is here only in its files (`rules_of`): a careful line may hold the change of another class.
    general = [r for r in rules if r["kind"] != "pair"]
    bases = set(re.findall(r"(?<![\w])_?(\w+?)__typed\b", ref_text + "\n" + out_text))
    memo = {}

    def normal(text):
        if text not in memo:
            memo[text] = normalise(text, general, bases)[0]
        return memo[text]

    seen_through = {name for r in general if r["kind"] == "unwrap" for name in r["names"]}
    lines = weak_claim.Lines(normal, seen_through.__contains__)
    text, numbers, undone = weak_claim.undo(ref_text, out_text, lines, def_blocks)
    return (text, numbers, {cls: undone}) if undone else (out_text, list(range(1, len(out_text.splitlines()) + 1)), {})


def undo_push(ref_text, out_text, rules):
    """J105-LMF2b (driver ruling 2026-12-24): JS evaluates the items of a `push` before `push` tests the array, and reads an
    element once under `Number.isInteger`; the reference's compiler did neither. Each class undoes exactly its own rewrite in
    the OUTPUT, only where the class's condition holds there, and the per-line and order checks then judge what is left, so
    another item, receiver, element or place is still unexplained. -> (text, the output line number of each of its lines,
    {class: output lines undone}).

    push-bound-first: `_js_vN = ITEM` right before the push that reads it goes back into the push: `R.append(_js_vN)` /
      `R.extend(_js_vN)` after its frozen test, or a loop's four-line guarded store. `_js_vN` is read nowhere else in its `def`,
      and nothing assigns `R` after its declaration.
    push-general: `_js_m_push(R, ITEMS)` goes back to the fast form the reference's compiler writes, only where `R` is assigned
      after its declaration.
    isinteger-once: the element bound by `:=` in the inline integer test, `_js_vN` read by that test alone, or the bare helper
      `_js_number_is_integer(E)`, goes back to the test that reads `E` three times, where the reference holds that test."""
    kinds = {r["kind"]: r["class"] for r in rules if r["kind"] in ("push-bound", "push-general", "isinteger-once")}
    lines = out_text.splitlines()
    held = {line.strip() for line in ref_text.splitlines()}
    text, origin, counts = [], [], collections.Counter()
    bindings = []

    def assigned(at, name):
        if not bindings:
            bindings.append(_Bindings(out_text))
        return bindings[0].assigned(at + 1, name)

    def put(new, at, cls, taken):
        text.extend(new)
        origin.extend([at + 1] * len(new))
        counts[cls] += taken

    i = 0
    while i < len(lines):
        line = lines[i]
        m = PUSH_BIND.match(line) if "push-bound" in kinds else None
        if m:
            pad, temp, item = m.groups()
            lo, hi = _function_of(lines, i)
            uses = _uses(lines[lo:hi], temp)
            after = lines[i + 1 : i + 5]
            plain = len(after) > 1 and re.fullmatch(re.escape(pad) + rf"(\w+)\.(append|extend)\({temp}\)", after[1])
            if plain and uses == 2 and after[0] == f"{pad}_JS_FROZEN and _js_frozen_write({plain[1]}, len({plain[1]}))" and not assigned(i, plain[1]):
                put([after[0], f"{pad}{plain[1]}.{plain[2]}({item})"], i, kinds["push-bound"], 3)
                i += 3
                continue
            store = len(after) == 4 and re.fullmatch(re.escape(pad) + rf"    (\w+)\.append\({temp}\)", after[1])
            if store and uses == 3 and not assigned(i, store[1]) and after == _guarded_store(pad, store[1], temp):
                put(_guarded_store(pad, store[1], item), i, kinds["push-bound"], 5)
                i += 5
                continue
        m = PUSH_CALL.match(line) if "push-general" in kinds else None
        if m and not _store_else(lines, i) and assigned(i, m.group(2)):
            pad, name, items = m.groups()
            new = _fast_push(held, pad, name, items)
            if new:
                put(new, i, kinds["push-general"], 1)
                i += 1
                continue
        if "isinteger-once" in kinds:
            back = _read_again(lines, i, ref_text)
            if back is not None:
                put([back], i, kinds["isinteger-once"], 1)
                i += 1
                continue
        put([line], i, "", 0)
        i += 1
    counts.pop("", None)
    return "\n".join(text) + ("\n" if out_text.endswith("\n") else ""), origin, dict(counts)


def _guarded_store(pad, name, item):
    return [f"{pad}if type({name}) is list and not (_JS_FROZEN and id({name}) in _JS_FROZEN):", f"{pad}    {name}.append({item})",
            f"{pad}else:", f"{pad}    _js_m_push({name}, {item})"]


def _store_else(lines, at):
    """Line `at` is the last line of a loop's guarded store."""
    return at >= 3 and lines[at - 1].strip() == "else:" and lines[at - 3].strip().startswith("if type(")


def _fast_push(held, pad, name, items):
    """The fast form of `_js_m_push(name, items)` whose push line the reference holds, or None."""
    several = len(_top_items(items) or []) > 1
    push = f"{name}.extend(({items},))" if several else f"{name}.append({items})"
    if push not in held:
        return None
    store = _guarded_store(pad, name, items)
    if not several and store[3].strip() in held and held & {store[0].strip(), f"if type({name}) is list:"}:
        return store
    return [f"{pad}_JS_FROZEN and _js_frozen_write({name}, len({name}))", pad + push]


def _read_again(lines, at, ref_text):
    """Line `at` with each integer test that reads its element once written as the test that reads it three times, or None."""
    lo, hi = _function_of(lines, at)

    def test(x):
        return f"(type({x}) is int and -2**53 <= {x} <= 2**53 or _js_number_is_integer({x}))"

    def bound(m):
        return test(m.group(2)) if _uses(lines[lo:hi], m.group(1)) == 3 else m.group(0)

    def helper(m):
        return test(m.group(1)) if test(m.group(1)) in ref_text else m.group(0)

    back = INT_BOUND.sub(bound, INT_HELPER.sub(helper, lines[at]))
    return back if back != lines[at] else None


def rules_of(rules, name):
    """The rules that apply in the file `name`: a rule with `only_files` (J105-TF2X) only in a file it names."""
    return [r for r in rules if r.get("only_files") is None or name in r["only_files"]]


def classify_text(ref_text, out_text, rules, order_class=None, name=None):
    """-> (classes, unexplained, import block differs, order-unchecked lines, identical once the import order is undone) of one
    changed file: the `import-order` class (`undo_import_order`) first, then the per-line rule on what is left."""
    produced = out_text
    out_text, origin, pushes = undo_rewrites(ref_text, out_text, rules_of(rules, name))
    canonical = undo_import_order(ref_text, out_text) if order_class else None
    if canonical is not None:
        if canonical == ref_text and out_text == produced:
            return {order_class: 1}, [], False, 0, True
        out_text = canonical
    sort_class = next((r["class"] for r in rules if r["kind"] == "sort-rows"), None)
    undone = undo_sort_rows(ref_text, out_text) if sort_class else None
    if undone is not None:
        ref_text = undone
    counts, unexplained, block = classify_file(ref_text, out_text, rules, name)
    out_text = def_arity_heads(ref_text, out_text, rules, name)[0]
    if canonical is not None:
        counts[order_class] = 1
    if undone is not None:
        counts[sort_class] = counts.get(sort_class, 0) + 1
    counts.update(pushes)
    unexplained = [(side, origin[no - 1] if side == "added" else no, text) for side, no, text in unexplained]
    # J105-LM8c: a name whose import is gone (LMR6 m1).
    unexplained += [("added", no, f"{own} is imported nowhere") for no, own in weak_claim.unbound(ref_text, produced)]
    return counts, unexplained, block, unchecked_lines(ref_text, out_text, rules), False


def undo_class_text(out_text, rules, undo_class):
    """J105-CFX2: the output with ONLY the `rewrite` rules of `undo_class` applied to every line (the class's change undone),
    or None when no rule of it fires. A file whose result equals the reference differs by that class alone."""
    own = [r for r in rules if r["class"] == undo_class and r["kind"] == "rewrite"]
    undone = "".join(_undo_line(line, own) for line in out_text.splitlines(keepends=True))
    return undone if undone != out_text else None


def _undo_line(line, own):
    for rule in own:
        line = rule["rx"].sub(rule["repl"], line)
    return line


def classify(out, reference, allow, rules):
    classes = {c["name"]: c for c in allow["class"]}
    whole = {f: c["name"] for c in allow["class"] for f in c.get("whole_files", [])}
    # J105-HP3: a runtime submodule (`_regex.py`, written by `--emit-runtime` beside the core) has no file committed at the
    # pin; a class names it in `new_files` and explains it as a whole. Any other file without a counterpart still fails.
    new_files = {f: c["name"] for c in allow["class"] for f in c.get("new_files", [])}
    block_class = next((c["name"] for c in allow["class"] if c.get("import_block")), None)
    order_class = next((c["name"] for c in allow["class"] if c.get("import_order")), None)
    order_only = []  # files whose only difference is the import order (J105-MSX2): identical once it is undone
    # J105-CFX2: a class with `identical_once_undone = true` (its `rewrite` rules only) may change a file the baseline holds
    # identical: the file is listed in `undone_only_files` when undoing that class ALONE gives the reference byte for byte
    undo_classes = [c["name"] for c in allow["class"] if c.get("identical_once_undone")]
    undone_only = []
    suffix_class = {c["suffix"]: c["name"] for c in allow["class"] if "suffix" in c}
    files, per_class = {}, collections.defaultdict(lambda: {"files": 0, "hunks": 0})
    problems = []
    unchecked = 0
    outputs = sorted(p for p in Path(out).iterdir() if p.is_file())
    py_stems = {p.stem for p in outputs if p.suffix == ".py"}
    for path in outputs:
        name = path.name
        matched_suffix = next((s for s in suffix_class if name.endswith(s)), None)
        if matched_suffix:
            module = name[: -len(matched_suffix)]
            cls = suffix_class[matched_suffix]
            files[name] = {"status": "new", "classes": {cls: 1}}
            per_class[cls]["files"] += 1
            per_class[cls]["hunks"] += 1
            if module not in py_stems:
                problems.append(f"{name}: sidecar without a generated module")
            continue
        if path.suffix != ".py":
            files[name] = {"status": "unexplained", "classes": {}}
            problems.append(f"{name}: output of a kind no class explains")
            continue
        ref = Path(reference) / name
        if name in new_files and not ref.is_file():
            files[name] = {"status": "new", "classes": {new_files[name]: 1}}
            per_class[new_files[name]]["files"] += 1
            per_class[new_files[name]]["hunks"] += 1
            continue
        if not ref.is_file():
            files[name] = {"status": "unexplained", "classes": {}}
            problems.append(f"{name}: no committed counterpart")
            continue
        ref_text, out_text = ref.read_text(encoding="utf-8"), path.read_text(encoding="utf-8")
        if ref_text == out_text:
            files[name] = {"status": "identical", "classes": {}}
            continue
        if name in whole:
            files[name] = {"status": "changed", "classes": {whole[name]: 1}}
            per_class[whole[name]]["files"] += 1
            per_class[whole[name]]["hunks"] += 1
            continue
        # J105-LMF2b, J105-LMF5b: a file only the push, integer-test and receiver rewrites changed: identical once they are undone
        undone, _, pushes = undo_rewrites(ref_text, out_text, rules_of(rules, name))
        if pushes and undone == ref_text:
            undone_only.append(name)
            files[name] = {"status": "changed", "classes": pushes}
            for cls, lines in pushes.items():
                per_class[cls]["files"] += 1
                per_class[cls]["hunks"] += lines
            continue
        alone = next((c for c in undo_classes if undo_class_text(out_text, rules, c) == ref_text), None)
        if alone:
            undone_only.append(name)
            files[name] = {"status": "changed", "classes": {alone: 1}}
            per_class[alone]["files"] += 1
            per_class[alone]["hunks"] += 1
            continue
        counts, unexplained, block, file_unchecked, only_order = classify_text(ref_text, out_text, rules, order_class, name)
        unchecked += file_unchecked
        if only_order:
            order_only.append(name)
        if block and block_class:
            counts[block_class] = counts.get(block_class, 0) + 1
        entry = {"status": "changed", "classes": counts}
        if unexplained:
            entry["status"] = "unexplained"
            entry["unexplained"] = [{"side": s, "line": no, "text": text[:200]} for s, no, text in unexplained[:10]]
            entry["unexplained_lines"] = len(unexplained)
            where = ", ".join(f"{name}:{no}({'-' if s == 'removed' else '+'})" for s, no, _ in unexplained[:5])
            problems.append(f"{name}: {len(unexplained)} changed line(s) no class explains, at {where}")
        if not counts and not unexplained:
            # the texts differ but no hunk survives (blank lines only): still a byte difference with no class
            entry["status"] = "unexplained"
            entry["unexplained_lines"] = 1
            problems.append(f"{name}: differs only in whitespace")
        files[name] = entry
        for cls, hunks in counts.items():
            per_class[cls]["files"] += 1
            per_class[cls]["hunks"] += hunks
    for cls, spec in classes.items():
        if per_class[cls]["files"] > spec["files"]:
            problems.append(f"class {cls}: {per_class[cls]['files']} files, the allow-list allows {spec['files']}")
    committed = sorted(p.name for p in Path(reference).glob("*.py") if p.name != "__init__.py")
    missing = [n for n in committed if n not in files]
    for name in missing:
        problems.append(f"{name}: committed, but not produced")
    summary = collections.Counter(f["status"] for f in files.values() if not f_is_sidecar(f))
    return {
        "identical": summary["identical"], "changed": summary["changed"],
        "unexplained": summary["unexplained"], "new": summary["new"], "missing": missing,
        "unexplained_lines": sum(f.get("unexplained_lines", 0) for f in files.values()),
        "order_unchecked_lines": unchecked,
        "identical_files": sorted(n for n, f in files.items() if f["status"] == "identical"),
        "order_only_files": sorted(order_only),
        "undone_only_files": sorted(undone_only),
        "classes": {k: dict(v) for k, v in sorted(per_class.items())},
        "files": files, "problems": problems,
    }


SELFTEST_REF = """def f(items, d):
    x = [*items]
    if d != 0:
        return len(x)
    if len(x) == 3:
        return d
    return None
"""
SELFTEST_ALLOWED = SELFTEST_REF.replace("[*items]", '[*_js_spread_list(items, "items", False)]').replace("return len(x)", "return _js_len(x)")


SWAP_REF = """def f(a):
    x = a + 1
    y = a + 2
    z = a + 3
    return x + y + z


def g(a):
    return a
"""
# a typed twin is added (the file gets its `relocate` context); the twin copies g's body
SWAP_OUT = SWAP_REF.replace("def g(a):\n    return a\n", "def g(a):\n    return a\n\n\ndef g__typed(a):\n    return a\n")


# J105-CHX: the order check reaches inside a typed twin, the generic dispatcher, a hoisted `_js_fnN` and the position of an added line
TWIN_REF = """def f(a):
    x = a + 1
    y = a + 2
    return x + y
"""
TWIN_OUT = """def f__typed(a):
    x = a + 1
    y = a + 2
    return x + y


def f(a):
    if type(a) is int:
        return f__typed(a)
    x = a + 1
    y = a + 2
    return x + y
"""
FN_REF = """def g(items):
    def _js_fn1(v=None):
        a = v + 1
        b = v + 2
        return a + b
    return _js_fn1(items)
"""
FN_OUT = """def _js_fn1(v=None):
    a = v + 1
    b = v + 2
    return a + b


def g(items):
    return _js_fn1(items)
"""
GUARD_REF = """def h(out, a):
    out.append(a)
    return out
"""
GUARD_OUT = """def h(out, a):
    _JS_FROZEN and _js_frozen_write(out, len(out))
    out.append(a)
    return out
"""
REP_LINES = '_JS_REP_0: _Final = _js_regexp_program_literal("a", "")\n_JS_REP_1: _Final = _js_regexp_program_literal("b", "")\n'


def selftest_zones(rules):
    problems = []
    for ref, out, label in (
        (TWIN_REF, TWIN_OUT, "typed-twin body copy"),
        (FN_REF, FN_OUT, "hoisted `_js_fnN` block"),
        (GUARD_REF, GUARD_OUT, "guard before the write it guards"),
        ("x = 1\n", REP_LINES + "x = 1\n", "regex definitions in order"),
    ):
        counts, unexplained, _ = classify_file(ref, out, rules)
        if unexplained or not counts:
            problems.append(f"{label} not explained: {counts} {unexplained}")
    for ref, out, label in (
        (TWIN_REF, TWIN_OUT.replace("    x = a + 1\n    y = a + 2\n    return x + y\n\n\ndef f(a)", "    y = a + 2\n    x = a + 1\n    return x + y\n\n\ndef f(a)"),
         "two statements exchanged inside a typed-twin body"),
        (TWIN_REF, TWIN_OUT.replace("        return f__typed(a)\n    x = a + 1\n    y = a + 2\n", "        return f__typed(a)\n    y = a + 2\n    x = a + 1\n"),
         "two statements exchanged inside the generic dispatcher body"),
        (FN_REF, FN_OUT.replace("    a = v + 1\n    b = v + 2\n", "    b = v + 2\n    a = v + 1\n"),
         "two statements exchanged inside a `_js_fnN` body"),
        (GUARD_REF, GUARD_OUT.replace("    _JS_FROZEN and _js_frozen_write(out, len(out))\n    out.append(a)\n", "    out.append(a)\n    _JS_FROZEN and _js_frozen_write(out, len(out))\n"),
         "an added guard line moved after the write it guards"),
        ("x = 1\n", REP_LINES.replace("REP_0", "REP_9") + "x = 1\n", "regex definitions out of order"),
    ):
        counts, unexplained, _ = classify_file(ref, out, rules)
        if not unexplained:
            problems.append(f"{label} is hidden")
        elif not all(isinstance(no, int) for _, no, _ in unexplained):
            problems.append(f"{label}: unexplained lines carry no line number")
    return problems


# J105-MSX2: the `import-order` class. The reference has the imports sorted, the output in source order; the binding line of an
# imported alias follows its import
ORDER_REF = """from ._ts2py_adapters import parse_json
from .alpha import a
from .beta import b as _js_bound_b
from .gamma import c
b: _JsAny = _js_bound_b
x = 1


def f():
    return a + c
"""
ORDER_OUT = """from ._ts2py_adapters import parse_json
from .gamma import c
from .alpha import a
from .beta import b as _js_bound_b
b: _JsAny = _js_bound_b
x = 1


def f():
    return a + c
"""


def selftest_import_order(allow, rules):
    problems = []
    order_class = next((c["name"] for c in allow["class"] if c.get("import_order")), None)
    if not order_class:
        return ["no class with import_order = true in the allow-list"]
    # with a regex-engine change elsewhere in the file, the other classes still explain the rest
    mixed_ref = ORDER_REF + '_JS_RE_0: _Final = _js_re.compile("a")\n'
    mixed_out = ORDER_OUT + '_JS_REP_0: _Final = _js_regexp_program_literal("a", "")\n'
    for ref, out, label, only in (
        (ORDER_REF, ORDER_OUT, "a pure move of import lines", True),
        (ORDER_REF.replace("from .gamma import c\nb:", "from .gamma import c\nfrom .delta import d as _js_bound_d\nb:").replace("x = 1", "d: _JsAny = _js_bound_d\nx = 1"),
         ORDER_OUT.replace("from .alpha import a\n", "from .delta import d as _js_bound_d\nfrom .alpha import a\n").replace("b: _JsAny = _js_bound_b\n", "d: _JsAny = _js_bound_d\nb: _JsAny = _js_bound_b\n"),
         "a move whose binding lines follow their imports", True),
        (mixed_ref, mixed_out, "a move next to a change another class explains", False),
    ):
        counts, unexplained, _, _, order_only = classify_text(ref, out, rules, order_class)
        if unexplained or order_class not in counts or order_only != only:
            problems.append(f"{label} not explained: {counts} {unexplained} order_only={order_only}")
    for ref, out, label in (
        (ORDER_REF, ORDER_OUT.replace("from .alpha import a\n", "from .alpha import a, a2\n"), "an import line whose text changed"),
        (ORDER_REF, ORDER_OUT.replace("from .alpha import a\n", "from .alpha import a\nfrom .omega import o\n"), "an added import"),
        (ORDER_REF, ORDER_OUT.replace("from .alpha import a\n", ""), "a dropped import"),
        (ORDER_REF, ORDER_OUT.replace("b: _JsAny = _js_bound_b\nx = 1\n", "x = 1\nb: _JsAny = _js_bound_b\n"), "a non-import line moved"),
        (ORDER_REF, ORDER_OUT.replace("from .gamma import c\n", "").replace("x = 1\n", "x = 1\nfrom .gamma import c\n"), "an import moved below code"),
        (ORDER_REF, ORDER_OUT.replace("from .beta import b as _js_bound_b\nb: _JsAny = _js_bound_b\n", "b: _JsAny = _js_bound_b\nfrom .beta import b as _js_bound_b\n"),
         "a binding line moved before its import"),
        (ORDER_REF, ORDER_OUT.replace("b: _JsAny = _js_bound_b", "b: _JsAny = _js_bound_b  # changed"), "a binding line whose text changed"),
        (mixed_ref, mixed_out.replace("    return a + c", "    return c + a"), "a move next to an unexplained change"),
    ):
        counts, unexplained, _, _, order_only = classify_text(ref, out, rules, order_class)
        if not unexplained:
            problems.append(f"{label} is hidden: {counts}")
        elif not all(isinstance(no, int) for _, no, _ in unexplained):
            problems.append(f"{label}: unexplained lines carry no line number")
    return problems


TEXT_REF = """def f(n, mk, o):
    a, b = _js_destructure(n, 2)
    c, d = _js_destructure(mk(n, (1, 2)), 2)
    e, g = _js_destructure(_js_get(o, "a"), 2)
    return a + c + e
"""
TEXT_OUT = TEXT_REF.replace("(n, 2)", '(n, 2, "n")').replace("(1, 2)), 2)", '(1, 2)), 2, "mk", True)')


def selftest_destructure_text(allow, rules):
    """J105-CFX2: `destructure-text` explains only the source text added to `_js_destructure` (a bare name's, or a call's
    with `, True`), and a file that differs by it alone is identical once it is undone; anything else on the line is red."""
    name = "destructure-text"
    if name not in {c["name"] for c in allow["class"]}:
        return [f"no class {name} in the allow-list"]
    problems = []
    counts, unexplained, _ = classify_file(TEXT_REF, TEXT_OUT, rules)
    if unexplained or name not in counts:
        problems.append(f"the added text is not explained: {counts} {unexplained}")
    if undo_class_text(TEXT_OUT, rules, name) != TEXT_REF:
        problems.append("a file that differs only by the added text is not identical once it is undone")
    for out, label in (
        (TEXT_OUT.replace('(n, 2, "n")', '(n, 3, "n")'), "a changed count next to the text"),
        (TEXT_OUT.replace('2, "mk", True)', '2, "mk", False)'), "a call flag other than True"),
        (TEXT_OUT.replace('(n, 2, "n")', '(n, 2, "n m")'), "a text that is no identifier"),
        (TEXT_OUT.replace('"a"), 2)', '"a"), 2, "a")'), "a text on a member's value"),
        (TEXT_OUT.replace('(n, 2, "n")', '(n, 2, n)'), "a value where the text goes"),
        (TEXT_OUT.replace("return a + c + e", "return a + c - e"), "another change in the same file"),
    ):
        counts, unexplained, _ = classify_file(TEXT_REF, out, rules)
        if label != "another change in the same file" and not unexplained:
            problems.append(f"{label} is hidden: {counts}")
        if undo_class_text(out, rules, name) == TEXT_REF:
            problems.append(f"{label}: the file counts as identical once the text is undone")
    return problems


WRAP_REF = """def f(xs, o):
    for x in xs:
        for a, b in _js_rows(_js_get(o, "rows"), 2, (0, 1)):
            print(x, a, b)
"""
WRAP_OUT = (WRAP_REF.replace("in xs:", 'in (xs if type(xs) in _JS_FOR_OF_TYPES else _js_for_of(xs, "xs", False)):')
            .replace('_js_rows(_js_get(o, "rows"), 2', '_js_rows(_js_for_of(_js_get(o, "rows"), "o.rows", False), 2'))


def selftest_for_of_wrap(allow, rules):
    """J105-CFX2: `for-of-wrap` explains only the `_js_for_of` wrapper (and the inline exact-type test before it) around a
    for-of operand; any other change on the line is red."""
    if "for-of-wrap" not in {c["name"] for c in allow["class"]}:
        return ["no class for-of-wrap in the allow-list"]
    problems = []
    counts, unexplained, _ = classify_file(WRAP_REF, WRAP_OUT, rules)
    if unexplained or "for-of-wrap" not in counts:
        problems.append(f"the for-of wrapper is not explained: {counts} {unexplained}")
    for out, label in (
        (WRAP_OUT.replace("type(xs) in", "type(ys) in"), "an inline test of another name"),
        (WRAP_OUT.replace('"xs", False)', '"xs", False, 1)'), "a wrapper with an extra argument"),
        (WRAP_OUT.replace('"o.rows", False)', 'o, False)'), "a wrapper whose text is no string"),
        (WRAP_OUT.replace('_js_for_of(_js_get(o, "rows")', '_js_for_of(_js_get(o, "cols")'), "a changed operand"),
        (WRAP_OUT.replace("print(x, a, b)", "print(x, b, a)"), "a changed body line"),
    ):
        counts, unexplained, _ = classify_file(WRAP_REF, out, rules)
        if not unexplained:
            problems.append(f"{label} is hidden: {counts}")
    return problems


THISCALL_REF = """class K:
    def run(self, a):
        x = self.clock()
        return f(self.pick(a, 2), x)
"""
THISCALL_OUT = (THISCALL_REF.replace("self.clock()", '_js_call_member(self, "clock", "this.clock", 0)()')
                .replace("self.pick(a, 2)", '_js_call_member(self, "pick", "this.pick", 2)(a, 2)'))


def selftest_this_field_call(allow, rules):
    """J105-FMX (B2): `this-field-call` explains only `self.<f>(args)` written `_js_call_member(self, "<f>", "this.<f>", n)(args)`
    with n the number of arguments; any other change on the line is red."""
    name = "this-field-call"
    if name not in {c["name"] for c in allow["class"]}:
        return [f"no class {name} in the allow-list"]
    problems = []
    counts, unexplained, _ = classify_file(THISCALL_REF, THISCALL_OUT, rules)
    if unexplained or name not in counts:
        problems.append(f"the field call is not explained: {counts} {unexplained}")
    for out, label in (
        (THISCALL_OUT.replace('"this.clock", 0)()', '"this.clock", 1)()'), "a count that is not the arguments'"),
        (THISCALL_OUT.replace('"this.pick", 2)(a, 2)', '"this.pick", -1)(a, 2)'), "a spread count"),
        (THISCALL_OUT.replace('"clock", "this.clock"', '"clock", "this.clocks"'), "a text of another member"),
        (THISCALL_OUT.replace("_js_call_member(self, \"clock\"", "_js_call_member(other, \"clock\""), "another receiver"),
        (THISCALL_OUT.replace("(a, 2), x)", "(a, 3), x)"), "a changed argument"),
        (THISCALL_OUT.replace("return f(", "return g("), "another change on the line"),
    ):
        counts, unexplained, _ = classify_file(THISCALL_REF, out, rules)
        if not unexplained:
            problems.append(f"{label} is hidden: {counts}")
    return problems


SORT_REF = """def _entries_of(m):
    return _js_object_entries(m)


def _build__typed(layer_refs, top):
    out = []
    for refs in layer_refs:
        sorted_ = _js_m_sort(_entries_of(refs), lambda _js_arg0, *_: _js_arg0)
        for _js_r1 in sorted_:
            name, raws = _js_r1 if type(_js_r1) is list and len(_js_r1) == 2 else _js_row(_js_r1, 2, (0, 1))
            out.append(name)
    return out


def build(layer_refs, top):
    if type(layer_refs) is list and type(top) is str:
        return _build__typed(layer_refs, top)
    out = []
    for refs in layer_refs:
        sorted_ = _js_m_sort(_entries_of(refs), lambda _js_arg1, *_: _js_arg1)
        for _js_r2 in sorted_:
            name, raws = _js_r2 if type(_js_r2) is list and len(_js_r2) == 2 else _js_row(_js_r2, 2, (0, 1))
            out.append(name)
    return out


def keys_ok(o, want):
    keys = _js_m_sort(_js_object_keys(o))
    if len(keys) != len(want):
        return False
    for _js_r3 in _js_m_values(o):
        a, b = _js_r3 if type(_js_r3) is list and len(_js_r3) == 2 else _js_row(_js_r3, 2, (0, 1))
        print(a, b)
    return True
"""
SORT_OUT = """def _entries_of(m):
    return _js_object_entries(m)


def build(layer_refs, top):
    out = []
    for refs in layer_refs:
        sorted_ = _js_m_sort(_entries_of(refs), lambda _js_arg1, *_: _js_arg1)
        for name, raws in _js_rows((sorted_ if type(sorted_) in _JS_FOR_OF_TYPES else _js_for_of(sorted_, "sorted", False)), 2, (0, 1)):
            out.append(name)
    return out


_build__typed = build


def keys_ok(o, want):
    keys = _js_m_sort(_js_object_keys(o))
    if not _js_strict_eq(_js_len(keys), len(want)):
        return False
    for _js_r1 in _js_m_values(o):
        a, b = _js_r1 if type(_js_r1) is list and len(_js_r1) == 2 else _js_row(_js_r1, 2, (0, 1))
        print(a, b)
    return True
"""


def selftest_sort_rows(allow, rules):
    """J105-NG2X: `sort-claim` (rule kind `sort-rows`) explains a row loop over a sort's answer becoming `_js_rows`, the typed
    twin that differed only by it collapsing, `len(S) != X` becoming `not _js_strict_eq(_js_len(S), X)` and the row temps
    renumbered; without the rule, and on each near miss, the file is red."""
    name = "sort-claim"
    if not any(r["kind"] == "sort-rows" and r["class"] == name for r in rules):
        return [f"no `sort-rows` rule of class {name} in the allow-list"]
    problems = []
    counts, unexplained, _, _, _ = classify_text(SORT_REF, SORT_OUT, rules)
    if unexplained or name not in counts or "typed-twin" in counts:
        problems.append(f"a sort's row loop, its collapsed twin and renumbered temps not explained: {counts} {unexplained}")
    bare = [r for r in rules if r["kind"] != "sort-rows"]
    counts, unexplained, _, _, _ = classify_text(SORT_REF, SORT_OUT, bare)
    if not unexplained:
        problems.append(f"without the sort-rows rule the change is hidden: {counts}")
    for ref, out, label in (
        (SORT_REF.replace("sorted_ = _js_m_sort(", "sorted_ = _js_m_slice("), SORT_OUT.replace("sorted_ = _js_m_sort(", "sorted_ = _js_m_slice("),
         "a row loop over a value no sort answered"),
        (SORT_REF, SORT_OUT.replace("for name, raws in _js_rows", "for raws, name in _js_rows"), "other destructuring targets"),
        (SORT_REF, SORT_OUT.replace('False)), 2, (0, 1)):', 'False)), 3, (0, 1)):'), "another element count"),
        (SORT_REF, SORT_OUT.replace('False)), 2, (0, 1)):', 'False)), 2, (1, 0)):'), "other element indices"),
        (SORT_REF, SORT_OUT.replace('_js_for_of(sorted_, "sorted", False)', '_js_for_of(refs, "sorted", False)'), "a wrap of another value"),
        (SORT_REF.replace("            out.append(name)\n    return out\n\n\ndef build", "            out.append(raws)\n    return out\n\n\ndef build"),
         SORT_OUT, "a twin whose body is not the base's"),
        (SORT_REF.replace("return _build__typed(layer_refs, top)", "return _build__typed(top, layer_refs)"), SORT_OUT,
         "a guarded entry that passes other arguments"),
        (SORT_REF, SORT_OUT.replace("a, b = _js_r1 if type(_js_r1) is list", "a, b = _js_r2 if type(_js_r1) is list"),
         "temps renamed other than one-to-one"),
        (SORT_REF, SORT_OUT.replace("if not _js_strict_eq(_js_len(keys)", "if _js_strict_eq(_js_len(keys)"), "a length test negated"),
        (SORT_REF, SORT_OUT.replace("len(want)):", "len(o)):"), "a length compared with another value"),
        (SORT_REF, SORT_OUT.replace("            out.append(name)\n    return out\n\n\n_build", "            out.append(raws)\n    return out\n\n\n_build"),
         "another change in the loop's body"),
    ):
        counts, unexplained, _, _, _ = classify_text(ref, out, rules)
        if not unexplained:
            problems.append(f"{label} is hidden: {counts}")
        elif not all(isinstance(no, int) for _, no, _ in unexplained):
            problems.append(f"{label}: unexplained lines carry no line number")
    return problems


PUSH_REF = """def f(xs, u, facts):
    out = []
    bucket = _js_m_get(facts, u)
    if bucket is _JS_UNDEFINED:
        bucket = []
    _JS_FROZEN and _js_frozen_write(out, len(out))
    out.append(read(u))
    _JS_FROZEN and _js_frozen_write(out, len(out))
    out.extend((read(u), 1,))
    for x in xs:
        if type(xs) is list and not (_JS_FROZEN and id(xs) in _JS_FROZEN):
            xs.append(read(x))
        else:
            _js_m_push(xs, read(x))
        if type(bucket) is list and not (_JS_FROZEN and id(bucket) in _JS_FROZEN):
            bucket.append(read(x))
        else:
            _js_m_push(bucket, read(x))
    _JS_FROZEN and _js_frozen_write(bucket, len(bucket))
    bucket.append(read(facts))
    if (type(u[1]) is int and -2**53 <= u[1] <= 2**53 or _js_number_is_integer(u[1])):
        return out
    return all((type(r[3]) is int and -2**53 <= r[3] <= 2**53 or _js_number_is_integer(r[3])) for r in xs)
"""
PUSH_OUT = """def f(xs, u, facts):
    out = []
    bucket = _js_m_get(facts, u)
    if bucket is _JS_UNDEFINED:
        bucket = []
    _js_v1 = read(u)
    _JS_FROZEN and _js_frozen_write(out, len(out))
    out.append(_js_v1)
    _js_v2 = (read(u), 1,)
    _JS_FROZEN and _js_frozen_write(out, len(out))
    out.extend(_js_v2)
    for x in xs:
        _js_v3 = read(x)
        if type(xs) is list and not (_JS_FROZEN and id(xs) in _JS_FROZEN):
            xs.append(_js_v3)
        else:
            _js_m_push(xs, _js_v3)
        _js_m_push(bucket, read(x))
    _js_m_push(bucket, read(facts))
    if (type(_js_v4 := u[1]) is int and -2**53 <= _js_v4 <= 2**53 or _js_number_is_integer(_js_v4)):
        return out
    return all(_js_number_is_integer(r[3]) for r in xs)
"""


def selftest_push(allow, rules):
    """J105-LMF2b: `push-bound-first`, `push-general` and `isinteger-once` (`undo_push`) give the reference's bytes back; without
    each class's rule, and on each wrong neighbour, the file is red."""
    kinds = {"push-bound": "push-bound-first", "push-general": "push-general", "isinteger-once": "isinteger-once"}
    problems = [f"no `{k}` rule of class {c} in the allow-list" for k, c in kinds.items()
                if not any(r["kind"] == k and r["class"] == c for r in rules)]
    if problems:
        return problems
    text, _, lines = undo_push(PUSH_REF, PUSH_OUT, rules)
    if text != PUSH_REF or lines != {"push-bound-first": 11, "push-general": 2, "isinteger-once": 2}:
        problems.append(f"the push and integer-test rewrites are not undone to the reference's bytes: {lines}")
    for kind, cls in kinds.items():
        counts, unexplained, _, _, _ = classify_text(PUSH_REF, PUSH_OUT, [r for r in rules if r["kind"] != kind])
        if not unexplained:
            problems.append(f"without the {kind} rule the change is hidden: {counts}")
    fixed = "    bucket = _js_m_get(facts, u)\n    if bucket is _JS_UNDEFINED:\n        bucket = []\n"
    once = "    bucket = _js_m_get(facts, u)\n"
    first = "    _js_v1 = read(u)\n"
    guard = "    _JS_FROZEN and _js_frozen_write(out, len(out))\n    out.append(_js_v1)\n"
    store = "        _js_v3 = read(x)\n"
    made = "    out = []\n"

    def after(line):
        return PUSH_REF.replace(made, made + line), PUSH_OUT.replace(made, made + line)

    own = "    bucket = _js_m_get(facts, u)\n    def g():\n        bucket = 1\n        return bucket\n"
    for ref, out, label in (
        (*after("    xs and (out := xs)\n"), "an item bound first for an array `:=` rebinds"),
        (*after("    with u as out:\n        pass\n"), "an item bound first for an array `with` rebinds"),
        (*after("    for (a, out) in xs:\n        pass\n"), "an item bound first for an array a `for` over pairs rebinds"),
        (*after("    out += xs\n"), "an item bound first for an array `+=` rebinds"),
        (*after("    a, *out = xs\n"), "an item bound first for an array a starred target rebinds"),
        (PUSH_REF.replace("out.append(read(u))", "out.append(read((out := u)))"), PUSH_OUT.replace("_js_v1 = read(u)", "_js_v1 = read((out := u))"),
         "an item bound first that rebinds its array"),
        (PUSH_REF.replace(fixed, own), PUSH_OUT.replace(fixed, own), "a general push to an array only a nested `def` has a namesake of"),
        (PUSH_REF, PUSH_OUT.replace("_js_v1 = read(u)", "_js_v1 = read(xs)"), "another item bound first"),
        (PUSH_REF, PUSH_OUT.replace("_js_v2 = (read(u), 1,)", "_js_v2 = (1, read(u),)"), "the items of one push exchanged"),
        (PUSH_REF, PUSH_OUT.replace("        return out\n", "        return _js_v1\n"), "a bound item read again"),
        (PUSH_REF, PUSH_OUT.replace("out.extend(_js_v2)", "out.extend(_js_v1)"), "a push that reads another push's item"),
        (PUSH_REF, PUSH_OUT.replace("out.append(_js_v1)", "xs.append(_js_v1)"), "a push to another array than the one tested"),
        (PUSH_REF, PUSH_OUT.replace(first + guard, guard.split("\n")[0] + "\n" + first + guard.split("\n")[1] + "\n"), "an item bound after the frozen test"),
        (PUSH_REF, PUSH_OUT.replace(store, store.replace("read(x)", "read(u)")), "another item of the guarded store"),
        (PUSH_REF.replace("    out = []\n", "    out = []\n    out = xs\n"), PUSH_OUT.replace("    out = []\n", "    out = []\n    out = xs\n"),
         "an item bound first for an array whose name is assigned"),
        (PUSH_REF.replace(fixed, once), PUSH_OUT.replace(fixed, once), "a general push to an array nothing assigns"),
        (PUSH_REF, PUSH_OUT.replace("_js_m_push(bucket, read(facts))", "_js_m_push(bucket, read(u))"), "another item of a general push"),
        (PUSH_REF, PUSH_OUT.replace("_js_m_push(bucket, read(facts))", "_js_m_push(bucket, read(facts), 1)"), "one more item of a general push"),
        (PUSH_REF, PUSH_OUT.replace("_js_v4 := u[1]", "_js_v4 := u[2]"), "the integer test of another element"),
        (PUSH_REF, PUSH_OUT.replace("-2**53 <= _js_v4 <= 2**53", "-2**53 <= _js_v4 <= 2**31"), "another range of the integer test"),
        (PUSH_REF, PUSH_OUT.replace("        return out\n", "        return _js_v4\n"), "a tested element read again"),
        (PUSH_REF, PUSH_OUT.replace("_js_number_is_integer(r[3]) for", "_js_number_is_integer(r[2]) for"), "the helper given another element"),
        (PUSH_REF, PUSH_OUT.replace("    _js_m_push(bucket, read(facts))\n", ""), "a push left out"),
    ):
        if (ref, out) == (PUSH_REF, PUSH_OUT):
            problems.append(f"{label}: the near miss is the good text")
            continue
        counts, unexplained, _, _, _ = classify_text(ref, out, rules)
        if not unexplained:
            problems.append(f"{label} is hidden: {counts}")
        elif not all(1 <= no <= len((out if side == "added" else ref).splitlines()) for side, no, _ in unexplained):
            problems.append(f"{label}: an unexplained line carries no line number of its file")
    return problems


RECEIVER_REF = """from ._ts2py_runtime import (
    _js_m_slice,
)


def f(v, o, xs, u):
    a = _js_m_slice(v, read(u))
    b = _js_m_slice((o["b"] if "b" in o else None), read(u), 2)
    c = _js_invoke(host(o), "save", read(u))
    d = _js_m_concat(_js_m_slice(o["s"], read(1)), _js_m_slice(v, read(2)))
    e = [_js_m_indexOf(x, 1) for x in _js_m_concat(o["l"], read(u))]
    for x in u:
        if type(xs) is list and not (_JS_FROZEN and id(xs) in _JS_FROZEN):
            xs.append(read(x))
        else:
            _js_m_push(xs, read(x))
    return _js_m_slice(o["s"], 1)
"""
RECEIVER_OUT = """from ._ts2py_runtime import (
    _JS_UNDEFINED,
    _js_get,
    _js_m_slice,
    _js_recv,
)


def f(v, o, xs, u):
    a = _js_m_slice(v if v is not None and v is not _JS_UNDEFINED else _js_get(v, "slice"), read(u))
    b = _js_m_slice(_js_o1 if (_js_o1 := (o["b"] if "b" in o else None)) is not None and _js_o1 is not _JS_UNDEFINED else _js_get(_js_o1, "slice"), read(u), 2)
    c = _js_invoke(_js_o2 if (_js_o2 := host(o)) is not None and _js_o2 is not _JS_UNDEFINED else _js_get(_js_o2, "save"), "save", read(u))
    d = _js_m_concat(_js_o4 if (_js_o4 := _js_m_slice(_js_o3 if (_js_o3 := o["s"]) is not None and _js_o3 is not _JS_UNDEFINED else _js_get(_js_o3, "slice"), read(1))) is not None and _js_o4 is not _JS_UNDEFINED else _js_get(_js_o4, "concat"), _js_m_slice(v, read(2)))
    e = [_js_m_indexOf(x, 1) for x in _js_m_concat(_js_recv(o["l"], "concat"), read(u))]
    for x in u:
        if xs is None or xs is _JS_UNDEFINED:
            _js_get(xs, "push")
        _js_v1 = read(x)
        if type(xs) is list and not (_JS_FROZEN and id(xs) in _JS_FROZEN):
            xs.append(_js_v1)
        else:
            _js_m_push(xs, _js_v1)
    return _js_m_slice(o["s"], 1)
"""


def selftest_receiver(allow, rules):
    """J105-LMF5b: `receiver-first` (`undo_receiver`) gives the reference's bytes back in each of its four forms, the names it
    imports included; without its rule, and on each wrong neighbour, the file is red."""
    if not any(r["kind"] == "receiver-first" and r["class"] == "receiver-first" for r in rules):
        return ["no `receiver-first` rule of class receiver-first in the allow-list"]
    problems = []
    ref, good = RECEIVER_REF, RECEIVER_OUT
    text, _, lines = undo_rewrites(ref, good, rules)
    if text != ref or lines != {"receiver-first": 7, "push-bound-first": 5}:
        problems.append(f"the receiver checks are not undone to the reference's bytes: {lines}")
    counts, unexplained, _, _, _ = classify_text(ref, good, [r for r in rules if r["kind"] != "receiver-first"])
    if not unexplained:
        problems.append(f"without the receiver-first rule the change is hidden: {counts}")
    name = 'v if v is not None and v is not _JS_UNDEFINED else _js_get(v, "slice")'
    bound = '_js_o2 if (_js_o2 := host(o)) is not None and _js_o2 is not _JS_UNDEFINED else _js_get(_js_o2, "save")'
    stmt = '        if xs is None or xs is _JS_UNDEFINED:\n            _js_get(xs, "push")\n'
    item = "        _js_v1 = read(x)\n"
    swaps = (
        (f"({name}, read(u))", '(u if u is not None and u is not _JS_UNDEFINED else _js_get(u, "slice"), read(u))', "a check of another receiver"),
        (name, name.replace("v is not None", "u is not None"), "a check that tests another name for null"),
        (name, name.replace("v is not _JS", "u is not _JS"), "a check that tests another name for undefined"),
        (name, name.replace("_js_get(v,", "_js_get(u,"), "a check that throws for another name"),
        (name, name.replace('"slice"', '"splice"'), "a check that names another method"),
        (name, name.replace("v is not None and v", "v is not None or v"), "a check with another operator"),
        (f"({name}, read(u))", f"(v, {name}, read(u))", "a check after the receiver"),
        (f"({name}, read(u))", f"(read(u), {name})", "a check after an argument"),
        (f"({name}, read(u))", f"({name}, read(v))", "another argument"),
        (f"({name}, read(u))", f"({name}, u)", "a check before an argument that does nothing"),
        ("read(u), 2)", "2, read(u))", "two arguments exchanged"),
        (bound, bound.replace("_js_o2 is not _JS", "_js_o1 is not _JS"), "a check of another temporary"),
        (bound, bound.replace("_js_get(_js_o2", "_js_get(_js_o1"), "a check that throws for another temporary"),
        (bound, bound.replace("host(o)", "host(u)"), "another receiver bound"),
        (bound, bound.replace('"save"', '"load"'), "a bound check that names another method"),
        ('"save", read(u))', '"load", read(u))', "a call of another method than its check names"),
        ('    return _js_m_slice(o["s"], 1)', "    return _js_m_slice(_js_o2, 1)", "a bound receiver read again"),
        ('_js_recv(o["l"], "concat")', '_js_recv(o["l"], "slice")', "the helper given another method name"),
        ('_js_recv(o["l"], "concat")', '_js_recv(o["m"], "concat")', "the helper given another receiver"),
        ('return _js_m_slice(o["s"], 1)', 'return _js_m_slice(_js_recv(o["s"], "slice"), 1)', "an extra check no argument needs"),
        ("_js_m_slice(v, read(2))", f"_js_m_slice(u, read(2)) if ({name}) else None", "a check outside a call"),
        (stmt, stmt.replace('"push"', '"splice"'), "a statement that names another method"),
        (stmt, stmt.replace("xs", "u"), "a statement that tests another name"),
        (stmt + item, item + stmt, "a statement after the item"),
        (stmt, stmt + stmt, "a statement written twice"),
        (stmt, stmt.replace("_js_get(xs", "_js_get(u"), "a statement that throws for another name"),
        ("    _js_get,\n", "    _js_get,\n    _js_put,\n", None),
    )
    for old, new, label in swaps:
        out = good.replace(old, new, 1)
        if out == good:
            problems.append(f"{label}: the near miss is the good text")
            continue
        if label is None:
            # the import block is its own class's: this one drops only the names its checks needed
            if "    _js_put,\n" not in undo_rewrites(ref, out, rules)[0]:
                problems.append("an imported name no check needs is dropped")
            continue
        if undo_rewrites(ref, out, rules)[0] == ref:
            problems.append(f"{label} is undone to the reference")
        counts, unexplained, _, _, _ = classify_text(ref, out, rules)
        if not unexplained:
            problems.append(f"{label} is hidden: {counts}")
        elif not all(1 <= no <= len((out if side == "added" else ref).splitlines()) for side, no, _ in unexplained):
            problems.append(f"{label}: an unexplained line carries no line number of its file")
    # a check left out where the compiler writes one is the reference's own line: nothing changed, so nothing to explain
    return problems


ASKED_REF = """from ._ts2py_runtime import (
    _js_m_toString,
)


def f(v, o, xs, u):
    a = _js_m_toString(v, 16)
    b = _js_m_trim(_js_m_toString(host(o), "hex", u))
    c = _js_m_toString(o["n"], read(u))
    d = _js_dispatch(v, "toString", _js_m_toString, 2)
    _js_m_push(xs, *read(u))
    _js_m_push(o["l"], *read(u))
    e = _js_fn_call(v, "v.call", None, 1)
    return _js_m_toString(u, 8)
"""
ASKED_OUT = """from ._ts2py_runtime import (
    _JS_UNDEFINED,
    _js_call_member,
    _js_get,
    _js_m_toString,
)


def f(v, o, xs, u):
    a = (_js_call_member(v, "toString", "v.toString", 1)(16) if ("toString" in v if type(v) is dict else isinstance(v, dict)) else _js_m_toString(v, 16))
    b = _js_m_trim((_js_call_member(_js_o1, "toString", "host(...).toString", 2)("hex", u) if ("toString" in _js_o1 if type(_js_o1 := host(o)) is dict else isinstance(_js_o1, dict)) else _js_m_toString(_js_o1, "hex", u)))
    c = (_js_call_member(_js_o2, "toString", "o.n.toString", 1)(read(u)) if ("toString" in _js_o2 if type(_js_o2 := o["n"]) is dict else isinstance(_js_o2, dict)) else _js_m_toString(_js_o2 if _js_o2 is not None and _js_o2 is not _JS_UNDEFINED else _js_get(_js_o2, "toString"), read(u)))
    d = (_js_call_member(v, "toString", "v.toString", 1)(2) if ("toString" in v if type(v) is dict else isinstance(v, dict)) else _js_dispatch(v, "toString", _js_m_toString, 2))
    (_js_call_member(xs, "push", "xs.push", -1)(*read(u)) if isinstance(xs, dict) else _js_m_push(xs if xs is not None and xs is not _JS_UNDEFINED else _js_get(xs, "push"), *read(u)))
    (lambda _js_o: _js_call_member(_js_o, "push", "o.l.push", -1) if isinstance(_js_o, dict) else lambda *_js_a: _js_m_push(_js_o, *_js_a))(_js_o3 if (_js_o3 := o["l"]) is not None and _js_o3 is not _JS_UNDEFINED else _js_get(_js_o3, "push"))(*read(u))
    e = (_js_call_member(v, "call", "v.call", 2)(None, 1) if isinstance(v, dict) else _js_fn_call(v, "v.call", None, 1))
    return _js_m_toString(u, 8)
"""


def selftest_asked(allow, rules):
    """J105-LMF6b: `own-method-asked` (`undo_asked`) gives the reference's bytes back in each of its forms, with the receiver's
    check in it and the import it needs; without its rule, and on each wrong neighbour, the file is red."""
    if not any(r["kind"] == "own-method-asked" and r["class"] == "own-method-asked" for r in rules):
        return ["no `own-method-asked` rule of class own-method-asked in the allow-list"]
    problems = []
    ref, good = ASKED_REF, ASKED_OUT
    text, _, lines = undo_rewrites(ref, good, rules)
    if text != ref or lines != {"own-method-asked": 7, "receiver-first": 3}:
        problems.append(f"the questions are not undone to the reference's bytes: {lines}")
    counts, unexplained, _, _, _ = classify_text(ref, good, [r for r in rules if r["kind"] != "own-method-asked"])
    if not unexplained:
        problems.append(f"without the own-method-asked rule the change is hidden: {counts}")
    test = '("toString" in v if type(v) is dict else isinstance(v, dict))'
    swaps = (
        ("_js_call_member(v,", "_js_call_member(u,", "an own method of another receiver"),
        ("_js_m_toString(v, 16))", "_js_m_toString(u, 16))", "a plain call of another receiver"),
        (test, test.replace("in v", "in u"), "a test of another object's keys"),
        (test, test.replace("type(v)", "type(u)"), "a test of another object's type"),
        (test, test.replace("isinstance(v", "isinstance(u"), "a test of another object's class"),
        (test, test.replace('"toString"', '"valueOf"'), "a test for another name"),
        (test, test.replace(" in ", " not in "), "a test turned round"),
        (test, "isinstance(v, dict)", "the test of the other names"),
        (test, "isinstance(v, list)", "a test of another type"),
        ('"toString", "v.toString", 1)(16)', '"valueOf", "v.toString", 1)(16)', "an own method of another name"),
        ('"v.toString", 1)(16)', '"v.valueOf", 1)(16)', "an error text of another method"),
        ("1)(16)", "2)(16)", "another count of arguments"),
        ("1)(16)", "1)(8)", "another argument of the own method"),
        ("_js_m_toString(v, 16))", "_js_m_toString(v, 8))", "another argument of the plain call"),
        ("_js_m_toString(v, 16))", "_js_m_valueOf(v, 16))", "a plain call of another method"),
        ("_js_m_toString(v, 16))", "_js_m_toString(v, 16) + 1)", "more than the plain call"),
        ('("hex", u) if', '(u, "hex") if', "two arguments exchanged"),
        ("(_js_o1 := host(o))", "(_js_o1 := host(u))", "another receiver bound"),
        ("isinstance(_js_o1,", "isinstance(_js_o2,", "a test of another temporary"),
        ("    return _js_m_toString(u, 8)", "    return _js_m_toString(_js_o1, 8)", "a bound receiver read again"),
        ('_js_get(_js_o2, "toString")', '_js_get(_js_o2, "valueOf")', "a receiver's check that names another method"),
        ('_js_dispatch(v, "toString", _js_m_toString, 2)', '_js_dispatch(v, "toString", _js_m_trim, 2)', "a dispatch to another helper"),
        ('_js_dispatch(v, "toString",', '_js_dispatch(v, "valueOf",', "a dispatch of another name"),
        ('_js_fn_call(v, "v.call", None', '_js_fn_call(v, "u.call", None', "a plain call with another error text"),
        ("lambda *_js_a: _js_m_push(", "lambda *_js_a: _js_m_unshift(", "a bound question of another method"),
        ("(_js_o3 := o[", "(_js_o3 := u[", "a bound question of another receiver"),
        ("isinstance(_js_o, dict)", "not isinstance(_js_o, dict)", "a bound question turned round"),
        ("return _js_m_toString(u, 8)", 'return _js_call_member(u, "toString", "u.toString", 1)(8)', "an own method called unasked"),
        ("    _js_get,\n", "    _js_get,\n    _js_put,\n", None),
    )
    for old, new, label in swaps:
        out = good.replace(old, new, 1)
        if out == good:
            problems.append(f"{label}: the near miss is the good text")
            continue
        if label is None:
            # the import block is its own class's: this one drops only the names its questions needed
            if "    _js_put,\n" not in undo_rewrites(ref, out, rules)[0]:
                problems.append("an imported name no question needs is dropped")
            continue
        if undo_rewrites(ref, out, rules)[0] == ref:
            problems.append(f"{label} is undone to the reference")
        counts, unexplained, _, _, _ = classify_text(ref, out, rules)
        if not unexplained:
            problems.append(f"{label} is hidden: {counts}")
        elif not all(1 <= no <= len((out if side == "added" else ref).splitlines()) for side, no, _ in unexplained):
            problems.append(f"{label}: an unexplained line carries no line number of its file")
    return problems


HOLE_REF = """def f(rec):
    _, root = install(rec)
    return root
"""
HOLE_OUT = HOLE_REF.replace("_, root = install(rec)", "_js_hole, root = install(rec)")


def selftest_hole_name(allow, rules):
    """J105-EXX: `hole-name` explains only the reserved `_js_hole` written for a hole in an assignment target; a changed
    call, exchanged targets or the name read as a value are red."""
    if "hole-name" not in {c["name"] for c in allow["class"]}:
        return ["no class hole-name in the allow-list"]
    problems = []
    counts, unexplained, _ = classify_file(HOLE_REF, HOLE_OUT, rules)
    if unexplained or "hole-name" not in counts:
        problems.append(f"the hole name is not explained: {counts} {unexplained}")
    for out, label in (
        (HOLE_OUT.replace("install(rec)", "install(ref)"), "a changed call by the hole"),
        (HOLE_OUT.replace("_js_hole, root = install(rec)", "root, _js_hole = install(rec)"), "targets exchanged"),
        (HOLE_OUT.replace("    return root\n", "    return _js_hole\n"), "the hole name read as a value"),
    ):
        counts, unexplained, _ = classify_file(HOLE_REF, out, rules)
        if not unexplained:
            problems.append(f"{label} is hidden: {counts}")
    return problems


RETHROW_REF = """def load(path):
    _js_caught0 = None
    try:
        rec = parse(path)
    except Exception as _js_error1:
        _js_caught0 = _js_catch(_js_error1)
    if _js_caught0 is not None:
        if not known(_js_caught0):
            raise _js_caught0
        raise fail(path)
    return rec
"""
RETHROW_OUT = RETHROW_REF.replace("raise _js_caught0", "raise _js_throw(_js_caught0)")


def selftest_rethrow(allow, rules):
    """J105-GF3: `rethrow-value` explains only `raise <caught>` written `raise _js_throw(<the same caught>)`."""
    if "rethrow-value" not in {c["name"] for c in allow["class"]}:
        return ["no class rethrow-value in the allow-list"]
    problems = []
    counts, unexplained, _ = classify_file(RETHROW_REF, RETHROW_OUT, rules)
    if unexplained or "rethrow-value" not in counts:
        problems.append(f"the rethrow is not explained: {counts} {unexplained}")
    for out, label in (
        (RETHROW_OUT.replace("_js_throw(_js_caught0)", "_js_throw(rec)"), "another value"),
        (RETHROW_OUT.replace("raise fail(path)", "raise _js_throw(fail(path))"), "a wrapped throw that is no rethrow"),
        (RETHROW_OUT.replace("_js_throw(_js_caught0)", "_js_throw(_js_caught0, path)"), "a second argument"),
        (RETHROW_OUT.replace("raise _js_throw(_js_caught0)", "_js_throw(_js_caught0)"), "a rethrow that raises nothing"),
        (RETHROW_OUT.replace("known(_js_caught0)", "known(_js_throw(_js_caught0))"), "a wrap outside `raise`"),
    ):
        counts, unexplained, _ = classify_file(RETHROW_REF, out, rules)
        if not unexplained:
            problems.append(f"{label} is hidden: {counts}")
    return problems


AFFIX_REF = """def f(name):
    return name.startswith("a-") and (name.endswith(".b") if type(name) is str else _js_m_endsWith(name, ".b"))
"""
AFFIX_OUT = AFFIX_REF.replace('("a-")', '(("a-",))').replace('endswith(".b")', 'endswith((".b",))')


AFFIX_CAREFUL_REF = """def f(command):
    return _js_m_includes(command, "x") or (command.endswith(" -h") if type(command) is str else _js_m_endsWith(command, " -h"))
"""
AFFIX_CAREFUL_OUT = """def f(command):
    return _js_or(_js_m_includes(command, "x"), lambda: (command.endswith((" -h",)) if type(command) is str else _js_m_endsWith(command, " -h")))
"""


def selftest_affix_tuple(allow, rules):
    """J105-MYC2: `affix-tuple` explains only the one literal of a `startswith` / `endswith` written as a tuple of one, in a file
    it names; another literal, a second one, the other method or another file is red."""
    name = "affix-tuple"
    if name not in {c["name"] for c in allow["class"]}:
        return [f"no class {name} in the allow-list"]
    problems = []
    counts, unexplained, _ = classify_file(AFFIX_REF, AFFIX_OUT, rules, "skills.py")
    if unexplained or name not in counts:
        problems.append(f"the tuple is not explained: {counts} {unexplained}")
    if not classify_file(AFFIX_REF, AFFIX_OUT, rules, "store.py")[1]:
        problems.append("a file the class does not name is explained")
    for out, label in (
        (AFFIX_OUT.replace('("a-",)', '("b-",)'), "another literal"),
        (AFFIX_OUT.replace('("a-",)', '("a-", "b-")'), "a second literal"),
        (AFFIX_OUT.replace('("a-",)', "(name,)"), "a name for the literal"),
        (AFFIX_OUT.replace("name.startswith", "name.endswith"), "the other method"),
        (AFFIX_OUT.replace('(("a-",))', '(("a-",), 1)'), "an added position"),
        (AFFIX_OUT.replace(" and ", " or "), "another change on the line"),
    ):
        if not classify_file(AFFIX_REF, out, rules, "skills.py")[1]:
            problems.append(f"{label} is hidden")
    if classify_text(AFFIX_CAREFUL_REF, AFFIX_CAREFUL_OUT, rules, None, "skills.py")[1]:
        problems.append("the tuple inside a careful `or` is not explained")
    for out, name in ((AFFIX_CAREFUL_OUT, "store.py"), (AFFIX_CAREFUL_OUT.replace('(" -h",)', '(" -v",)'), "skills.py")):
        if not classify_text(AFFIX_CAREFUL_REF, out, rules, None, name)[1]:
            problems.append(f"the tuple inside a careful `or` is hidden in {name}")
    return problems


SWAPT_REF = """def gcd(a, b):
    while b:
        a, b = [b, _js_mod(a, b)]
    value, pos = _read(front, pos)
    return a
"""
SWAPT_OUT = SWAPT_REF.replace("a, b = [b, _js_mod(a, b)]", "a, b = b, _js_mod(a, b)")


def selftest_swap_tuple(allow, rules):
    """J105-EXX: `swap-tuple` explains only a list display on the right of a tuple assignment written as Python's tuple (as
    many items as names); any other change is red."""
    if "swap-tuple" not in {c["name"] for c in allow["class"]}:
        return ["no class swap-tuple in the allow-list"]
    problems = []
    counts, unexplained, _ = classify_file(SWAPT_REF, SWAPT_OUT, rules)
    if unexplained or "swap-tuple" not in counts:
        problems.append(f"the tuple swap is not explained: {counts} {unexplained}")
    for out, label in (
        (SWAPT_OUT.replace("a, b = b, _js_mod(a, b)", "a, b = b, _js_mod(b, a)"), "a changed item"),
        (SWAPT_OUT.replace("a, b = b, _js_mod(a, b)", "a, b = b, a, _js_mod(a, b)"), "more items than names"),
        (SWAPT_OUT.replace("a, b = b, _js_mod(a, b)", "a, b = (b, _js_mod(a, b))"), "a parenthesized tuple"),
        (SWAPT_OUT.replace("a, b = b, _js_mod(a, b)", "a, b = *b, _js_mod(a, b)"), "a starred item"),
        (SWAPT_OUT.replace("value, pos = _read(front, pos)", "value, pos = _read(front, pos), 1"), "a call made a tuple"),
    ):
        counts, unexplained, _ = classify_file(SWAPT_REF, out, rules)
        if not unexplained:
            problems.append(f"{label} is hidden: {counts}")
    return problems


DGUARD_REF = """def f(o, g):
    w = _js_get(o, "w")
    _js_obj0 = g()
    n = (_js_obj0["now"] if "now" in _js_obj0 else _JS_UNDEFINED)
    return w + n
"""
DGUARD_OUT = (DGUARD_REF.replace('    w = _js_get(o, "w")\n', '    _js_destructure_guard(o, "o", "w")\n    w = _js_get(o, "w")\n')
             .replace('    n = (', '    _js_destructure_guard(_js_obj0, "g(...)", "now")\n    n = ('))


def selftest_destructure_guard(allow, rules):
    """J105-SCX: `destructure-guard` explains only a pure addition of the guard line right before the read it guards; the
    same file is red without the rule, and on every near miss."""
    name = "destructure-guard"
    if name not in {c["name"] for c in allow["class"]}:
        return [f"no class {name} in the allow-list"]
    problems = []
    counts, unexplained, _ = classify_file(DGUARD_REF, DGUARD_OUT, rules)
    if unexplained or name not in counts:
        problems.append(f"the guard lines are not explained: {counts} {unexplained}")
    counts, unexplained, _ = classify_file(DGUARD_REF, DGUARD_OUT, [r for r in rules if r["class"] != name])
    if not unexplained:
        problems.append(f"the guard lines are explained without the rule: {counts}")
    w_guard = '    _js_destructure_guard(o, "o", "w")\n'
    for out, label in (
        (DGUARD_OUT.replace('(o, "o", "w")', '(o, "o", "x")'), "a guard naming another key than the read"),
        (DGUARD_OUT.replace('(o, "o", "w")', '(g, "o", "w")'), "a guard of another source than the read"),
        (DGUARD_OUT.replace(w_guard, "        " + w_guard.lstrip()), "a guard at another indent"),
        (DGUARD_OUT.replace('(o, "o", "w")', '(o, "o", "w", 1)'), "a guard with an extra argument"),
        (DGUARD_OUT.replace('(o, "o", "w")', '(o, o, "w")'), "a guard whose text is no string"),
        (DGUARD_OUT.replace('(o, "o", "w")', '(o, "o", None)'), "a guard with no key"),
        (DGUARD_OUT.replace('(o, "o", "w")', '(o, None, "w")'), "a guard with no source text"),
        (DGUARD_OUT.replace("_js_destructure_guard(o,", "_js_destructure_guardx(o,"), "another call of a similar name"),
        (DGUARD_OUT.replace(w_guard, "").replace('    w = _js_get(o, "w")\n', '    w = _js_get(o, "w")\n' + w_guard),
         "a guard after the read it names"),
        (DGUARD_OUT.replace('    w = _js_get(o, "w")\n', ""), "a guard that replaces the read"),
        (DGUARD_OUT.replace('    w = _js_get(o, "w")\n', '    w = _js_get(o, "v")\n'), "a changed read after the guard"),
        (DGUARD_OUT.replace('    w = _js_get(o, "w")\n', '    w = _js_get(o, "w")\n    w = 0\n'), "an extra line beside the guard"),
        (DGUARD_OUT.replace("return w + n", "return w - n"), "another change in the same file"),
    ):
        counts, unexplained, _ = classify_file(DGUARD_REF, out, rules)
        if not unexplained:
            problems.append(f"{label} is hidden: {counts}")
    return problems


DEFHEAD_REF = """def pick(a, b=_JS_UNDEFINED):
    return a


def _pick__typed(a, b=_JS_UNDEFINED):
    return a


def other(x):
    return x
"""
DEFHEAD_OUT = (DEFHEAD_REF.replace("def pick(a, b=_JS_UNDEFINED):", "def pick(a=_JS_UNDEFINED, b=_JS_UNDEFINED, *_js_extra):")
               .replace("def _pick__typed(a, b=_JS_UNDEFINED):",
                        "def _pick__typed(a=_JS_UNDEFINED, b=_JS_UNDEFINED, *_js_extra):"))


def selftest_def_arity_head(allow, rules):
    """J105-FMX (driver ruling `def-arity-head`): the class explains only the `def` head of a function it names for the file
    (and its twin), each parameter gaining `=_JS_UNDEFINED` and `*_js_extra` appended; a renamed or reordered parameter, another
    default, a body line or a function it does not name is red."""
    name = "def-arity-head"
    if name not in {c["name"] for c in allow["class"]}:
        return [f"no class {name} in the allow-list"]
    if not any(r["kind"] == name for r in rules):
        return [f"no {name} rule in the allow-list"]
    mine = [r for r in rules if r["kind"] != name] + [{"class": name, "kind": name, "functions": {"t.py": ["pick"]}}]
    problems = []
    counts, unexplained, _ = classify_file(DEFHEAD_REF, DEFHEAD_OUT, mine, "t.py")
    if unexplained or counts.get(name) != 2:
        problems.append(f"the def heads are not explained: {counts} {unexplained}")
    counts, unexplained, _ = classify_file(DEFHEAD_REF, DEFHEAD_OUT, mine, "u.py")
    if not unexplained:
        problems.append(f"a file the class does not name is explained: {counts}")
    head = "def pick(a=_JS_UNDEFINED, b=_JS_UNDEFINED, *_js_extra):"
    for out, label in (
        (DEFHEAD_OUT.replace(head, "def pick(c=_JS_UNDEFINED, b=_JS_UNDEFINED, *_js_extra):"), "a renamed parameter"),
        (DEFHEAD_OUT.replace(head, "def pick(b=_JS_UNDEFINED, a=_JS_UNDEFINED, *_js_extra):"), "reordered parameters"),
        (DEFHEAD_OUT.replace(head, "def pick(a=_JS_UNDEFINED, b=None, *_js_extra):"), "another default value"),
        (DEFHEAD_OUT.replace(head, "def pick(a=_JS_UNDEFINED, b=_JS_UNDEFINED, *_js_more):"), "another rest name"),
        (DEFHEAD_OUT.replace(head + "\n    return a", head + "\n    return a, *_js_extra"), "a body line"),
        (DEFHEAD_OUT.replace("def other(x):", "def other(x=_JS_UNDEFINED, *_js_extra):"), "a function not read as a value"),
    ):
        if out == DEFHEAD_OUT:
            problems.append(f"the near miss {label} did not change the output")
            continue
        counts, unexplained, _ = classify_file(DEFHEAD_REF, out, mine, "t.py")
        if not unexplained:
            problems.append(f"{label} is hidden: {counts}")
    return problems


PRD_REF = """def f(custom, fmt_id, counts, t):
    code = _js_dispatch(custom, "get", _js_m_get, fmt_id)
    if _js_truthy(_js_dispatch(custom, "has", _js_m_has, fmt_id)):
        n = _js_coalesce_value(_js_dispatch(counts, "get", _js_m_get, t), 0)
    return code
"""
PRD_OUT = (PRD_REF.replace('_js_dispatch(custom, "get", _js_m_get, fmt_id)',
                           "(custom._entries.get(fmt_id, _JS_UNDEFINED) if type(custom) is _JsMap and (type(fmt_id) is str or type(fmt_id)"
                           " is int and -9007199254740992 <= fmt_id <= 9007199254740992) else _js_m_get(custom, fmt_id))")
           .replace('_js_truthy(_js_dispatch(custom, "has", _js_m_has, fmt_id))',
                    "(fmt_id in custom._entries if type(custom) is _JsMap else _js_m_has(custom, fmt_id))")
           .replace('_js_dispatch(counts, "get", _js_m_get, t)', "_js_m_get(counts, t)"))


def selftest_proven_receiver_direct(allow, rules):
    """J105-TF2X row 5: `proven-receiver-direct` explains a Map `get`/`has` taken directly instead of through `_js_dispatch`,
    only in a file it names; another method, another receiver or key in the inline form, or another file are red."""
    if "proven-receiver-direct" not in {c["name"] for c in allow["class"]}:
        return ["no class proven-receiver-direct in the allow-list"]
    problems = []
    own = [r for r in rules if r["class"] == "proven-receiver-direct"]
    if not own or any(r.get("only_files") is None for r in own):
        problems.append("a proven-receiver-direct rule names no files (`only_files`)")
    named = min((f for r in own for f in r.get("only_files") or ()), default="docread.py")
    counts, unexplained, _ = classify_file(PRD_REF, PRD_OUT, rules, named)
    if unexplained or "proven-receiver-direct" not in counts:
        problems.append(f"the direct Map call is not explained: {counts} {unexplained}")
    for out, name, label in (
        (PRD_OUT, "other.py", "a file the class does not name"),
        (PRD_OUT.replace("_js_m_get(counts, t)", "_js_m_set(counts, t)"), named, "another method"),
        (PRD_OUT.replace("else _js_m_get(custom, fmt_id)", "else _js_m_get(counts, fmt_id)"), named, "another receiver in the fallback"),
        (PRD_OUT.replace("custom._entries.get(fmt_id,", "custom._entries.get(t,"), named, "another key in the inline read"),
        (PRD_OUT.replace("fmt_id in custom._entries", "fmt_id not in custom._entries"), named, "a negated membership"),
    ):
        counts, unexplained, _ = classify_file(PRD_REF, out, rules, name)
        if not unexplained:
            problems.append(f"{label} is hidden: {counts}")
    return problems


def selftest_class_call_check(allow, rules):
    """J105-G1IN item 2: `class-call-check` explains the question before a call of a name that may hold a class, only in the
    file it names; another callee, another name in the question, a turned test or another argument are red."""
    if "class-call-check" not in {c["name"] for c in allow["class"]}:
        return ["no class class-call-check in the allow-list"]
    problems = []
    own = [r for r in rules if r["class"] == "class-call-check"]
    if not own or any(r.get("only_files") is None for r in own):
        problems.append("a class-call-check rule names no files (`only_files`)")
    named = min((f for r in own for f in r.get("only_files") or ()), default="shiftworkcore.py")
    ref = "def check(shape, other, doc):\n    schema = shape(doc)\n    return schema\n"
    ask = (
        '(shape if not isinstance(shape, type) or shape is _JS_ERROR_CLASS or "_js_own_methods" not in shape.__dict__ '
        "else lambda *_, _js_c=shape: _js_ob_reflect_apply(_js_c, None, []))"
    )
    good = ref.replace("shape(doc)", ask + "(doc)")
    counts, unexplained, _ = classify_file(ref, good, rules, named)
    if unexplained or "class-call-check" not in counts:
        problems.append(f"the checked call is not explained: {counts} {unexplained}")
    for out, name, label in (
        (good, "other.py", "a file the class does not name"),
        (good.replace("(shape if", "(other if"), named, "another callee"),
        (good.replace("_js_c=shape", "_js_c=other"), named, "another class in the fallback"),
        (good.replace("not isinstance", "isinstance"), named, "a turned test"),
        (good.replace("))(doc)", "))(other)"), named, "another argument"),
    ):
        counts, unexplained, _ = classify_file(ref, out, rules, name)
        if not unexplained:
            problems.append(f"{label} is hidden: {counts}")
    return problems


def selftest_kept_arrow_defaults(allow, rules):
    """J105-OC3 item 2c: `kept-arrow-defaults` explains the default of a lambda's one parameter in a dispatched call, only in the
    file it names; another call, another body, another parameter or another default are red."""
    if "kept-arrow-defaults" not in {c["name"] for c in allow["class"]}:
        return ["no class kept-arrow-defaults in the allow-list"]
    problems = []
    if any(r.get("only_files") is None for r in rules if r["class"] == "kept-arrow-defaults"):
        problems.append("a kept-arrow-defaults rule names no files (`only_files`)")
    ref = 'def f(doc):\n    return _js_dispatch(_js_get(doc, "omissions"), "find", _js_m_find, lambda o, *_: _js_get(o, "subject") == CAP)\n'
    good = ref.replace("lambda o,", "lambda o=_JS_UNDEFINED,")
    counts, unexplained, _ = classify_file(ref, good, rules, "docread.py")
    if unexplained or "kept-arrow-defaults" not in counts:
        problems.append(f"the kept arrow's default is not explained: {counts} {unexplained}")
    plain = 'def f(doc):\n    return _js_m_find(doc, lambda o, *_: o == CAP)\n'
    for before, out, name, label in (
        (ref, good, "other.py", "a file the class does not name"),
        (ref, good.replace("== CAP", "!= CAP"), "docread.py", "another body"),
        (ref, good.replace("lambda o=", "lambda p="), "docread.py", "another parameter"),
        (ref, good.replace("o=_JS_UNDEFINED", "o=None"), "docread.py", "another default"),
        (ref, good.replace("_js_m_find", "_js_m_filter"), "docread.py", "another helper"),
        (plain, plain.replace("lambda o,", "lambda o=_JS_UNDEFINED,"), "docread.py", "a call no class may answer"),
    ):
        counts, unexplained, _ = classify_file(before, out, rules, name)
        if not unexplained:
            problems.append(f"{label} is hidden: {counts}")
    return problems


def selftest(allow, rules):
    """The red proof of the per-line rule (J105-CGR B1) on a tiny module, with the real allow-list: the allowed wrapper changes
    are explained; the same change plus ONE flipped comparison on a neighbouring line is not, and names that line."""
    problems = []
    counts, unexplained, _ = classify_file(SELFTEST_REF, SELFTEST_ALLOWED, rules)
    if unexplained or not counts:
        problems.append(f"allowed wrapper changes not explained: {counts} {unexplained}")
    for flipped, label in (
        (SELFTEST_ALLOWED.replace("d != 0", "d == 0"), "flipped comparison"),
        (SELFTEST_ALLOWED.replace("return d\n", "return not d\n"), "negated return"),
        (SELFTEST_ALLOWED.replace("== 3", "== 4"), "changed constant"),
    ):
        counts, unexplained, _ = classify_file(SELFTEST_REF, flipped, rules)
        if not unexplained:
            problems.append(f"{label} next to an allowed change is hidden")
    # order (J105-CH1): in a typed-twin file the same statements in another order are not "explained by relocate"
    counts, unexplained, _ = classify_file(SWAP_REF, SWAP_OUT, rules)
    if unexplained or not counts:
        problems.append(f"typed-twin copy not explained: {counts} {unexplained}")
    for swapped, label in (
        (SWAP_OUT.replace("    x = a + 1\n    y = a + 2\n", "    y = a + 2\n    x = a + 1\n"), "two adjacent statements exchanged"),
        (SWAP_OUT.replace("    y = a + 2\n    z = a + 3\n", "    z = a + 3\n    y = a + 2\n"), "two later statements exchanged"),
    ):
        counts, unexplained, _ = classify_file(SWAP_REF, swapped, rules)
        if not unexplained:
            problems.append(f"{label} in a typed-twin file is hidden")
        elif not all(isinstance(no, int) for _, no, _ in unexplained):
            problems.append(f"{label}: unexplained lines carry no line number")
    return (problems + selftest_zones(rules) + selftest_import_order(allow, rules) + selftest_destructure_text(allow, rules)
            + selftest_for_of_wrap(allow, rules) + selftest_this_field_call(allow, rules)
            + selftest_sort_rows(allow, rules)
            + selftest_push(allow, rules) + selftest_receiver(allow, rules) + selftest_asked(allow, rules)
            + selftest_destructure_guard(allow, rules) + selftest_hole_name(allow, rules)
            + selftest_affix_tuple(allow, rules)
            + selftest_swap_tuple(allow, rules) + selftest_def_arity_head(allow, rules)
            + selftest_proven_receiver_direct(allow, rules) + selftest_class_call_check(allow, rules)
            + selftest_kept_arrow_defaults(allow, rules)
            + selftest_weak_claim(allow, rules) + selftest_rethrow(allow, rules))


def selftest_weak_claim(allow, rules):
    """J105-LM8c: the cases of weak_claim_cases.py, red with the rule taken away, and the imports `receiver-first` lost (LMR6 m1)."""
    spec = importlib.util.spec_from_file_location("corpus_weak_claim_cases", HERE / "weak_claim_cases.py")
    cases = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(cases)
    order = next((r["class"] for r in rules if r["kind"] == "import-order"), None)
    problems = cases.selftest(lambda ref, out: classify_text(ref, out, rules, order)[:2])
    without = [r for r in rules if r["kind"] != "weak-claim"]
    if not classify_text(cases.REF, cases.OUT, without, order)[1]:
        problems.append("weak-claim: the careful output is explained without the class")
    head = "from ._ts2py_runtime import (\n    _JS_UNDEFINED,\n    _js_get,\n    _js_m_slice,\n    _js_recv,\n)\n\n\ndef f(v, o, u):\n"
    ref = head.replace("    _JS_UNDEFINED,\n    _js_get,\n", "").replace("    _js_recv,\n", "") + "    return _js_m_slice(v, read(u))\n"
    ref += '\n\ndef g(o):\n    return _js_m_slice(o["l"], read(o))\n'
    out = head + '    return _js_m_slice(v if v is not None and v is not _JS_UNDEFINED else _js_get(v, "slice"), read(u))\n'
    out += '\n\ndef g(o):\n    return _js_m_slice(_js_recv(o["l"], "slice"), read(o))\n'
    if classify_text(ref, out, rules, order)[1]:
        problems.append(f"receiver-first with its imports is not explained: {classify_text(ref, out, rules, order)[1]}")
    for name in ("_js_get", "_JS_UNDEFINED", "_js_recv"):
        if not classify_text(ref, out.replace(f"    {name},\n", "", 1), rules, order)[1]:
            problems.append(f"receiver-first: the dropped import of {name} is hidden")
    return problems


def f_is_sidecar(entry):
    return "sidecar" in entry["classes"] and entry["status"] == "new"


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--crabpot")
    parser.add_argument("--work", help="fresh work directory (must not exist)")
    parser.add_argument("--repo", action="append", metavar="NAME=CLONE")
    parser.add_argument("--from-github", action="store_true")
    parser.add_argument("--python", help="interpreter for the import check (default CRABPOT_PYTHON)")
    parser.add_argument("--allow", default=str(ALLOW))
    parser.add_argument("--selftest", action="store_true", help="red proof of the per-line rule on a tiny module; no compiler needed")
    parser.add_argument("--out", help="result JSON path")
    args = parser.parse_args(argv)
    if args.selftest:
        allow, rules = load_allow(args.allow)
        problems = selftest(allow, rules)
        for problem in problems:
            print(f"SELFTEST FAIL {problem}")
        print("G6 selftest", "FAIL" if problems else "OK")
        return 1 if problems else 0
    if not args.crabpot or not args.work:
        parser.error("--crabpot and --work are required")
    crabpot, work = Path(args.crabpot).resolve(), Path(args.work).resolve()
    try:
        if not crabpot.is_file():
            raise Setup(f"no compiler at {crabpot}")
        if work.exists():
            raise Setup(f"{work} exists; the member gate needs a fresh work directory")
        work.mkdir(parents=True)
        run = lib.load_sibling("run")
        stage = run.load_stage()
        spec = stage.load_member("bantamkit")
        pin = spec["repo"][0]["sha"]
        allow, rules = load_allow(args.allow)
        # J105-RTS (RFR m2): the runtime submodule files are the compiler's own list, not one kept by hand
        submodules = lib.runtime_submodule_files(crabpot)
        for c in allow["class"]:
            if c.get("new_runtime_files"):
                c["new_files"] = [*c.get("new_files", []), *submodules]
                c["files"] += len(submodules)
        spec["outputs"] += len(submodules)
        if allow["pin"] != pin:
            raise Setup(f"allow-list pins {allow['pin']}, the member pins {pin}: re-pin both in one PR")
        try:
            row = run.run_member(stage, spec, crabpot, work, stage.parse_clones(args.repo), args.from_github)
        except run.Setup as error:
            raise Setup(str(error)) from error
        out = work / "members" / "bantamkit" / "out"
        reference = work / "members" / "bantamkit" / "stage" / REFERENCE
        python = lib.interpreter(args.python)
        result = {
            "member": "bantamkit", "gate": "G6", "pin": pin, "compiler_exit": row["exit"],
            "commands": row["commands"], "refusal_lines": len(row["refusals"]), "refusals": row["refusals"][:20],
            "other_stderr": row["other_stderr"][:20], "outputs": len(row["outputs"]), "expected_outputs": spec["outputs"],
        }
        complete = row["exit"] == 0 and not row["refusals"] and len(row["outputs"]) == spec["outputs"]
        result["state"] = "compiles" if complete else "refused"
        if complete:
            modules = sorted(p.stem for p in out.glob("*.py"))
            result["imports"] = lib.import_all(out, "_generated", modules, python, work)
            result["imports"]["modules"] = len(modules)
            result["classification"] = classify(out, reference, allow, rules)
        result["ok"] = bool(
            complete and not result["imports"]["failed"] and not result["classification"]["problems"])
    except Setup as error:
        print(f"member_bantamkit.py: {error}", file=sys.stderr)
        return 2
    text = json.dumps(result, indent=1, ensure_ascii=False) + "\n"
    (Path(args.out) if args.out else work / "g6.json").write_text(text, encoding="utf-8")
    if result["state"] == "refused":
        print(f"G6 bantamkit: REFUSED, exit {result['compiler_exit']}, {result['refusal_lines']} refusal line(s), "
              f"{result['outputs']}/{result['expected_outputs']} outputs")
        return 1
    c, i = result["classification"], result["imports"]
    print(f"G6 bantamkit: 0 refusals, {result['outputs']} outputs; imports {i['imported']}/{i['modules']} under "
          f"Python {i['python']}; identical {c['identical']}, changed {c['changed']}, unexplained {c['unexplained']}; "
          + ", ".join(f"{k} {v['files']}" for k, v in c["classes"].items()))
    for problem in c["problems"][:20]:
        print(f"  PROBLEM {problem}")
    for failure in i["failed"][:20]:
        print(f"  IMPORT FAILED {failure['module']}: {failure['error']} ({failure['where']})")
    print("G6", "OK" if result["ok"] else "FAIL")
    return 0 if result["ok"] else 1


if __name__ == "__main__":
    sys.exit(main())

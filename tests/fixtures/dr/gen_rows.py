#!/usr/bin/env python3
"""DR-T14 (#48), DR14: writes rows.json, the research rows R1-R22 of
docs/research/dependencies-and-regex.md Appendix A as probe bodies, once with regex literals and once
with dynamic `new RegExp(p, f)`. Node's answers are pinned from it by pin_rows.mjs.
  python3 gen_rows.py > rows.json
A row is (id, verdict, regexes [(source, flags)], body template). `{n}` stands for regex n. The body
returns a JSON string. `literal` is False for a row whose literal form would not compile in Node.
"""
import json

ROWS = [
    ("R1", "answer", [(r"\d", "u")], r'return JSON.stringify([{0}.test("\u0661")]);'),
    ("R2", "answer", [(r"\w", "u")], r'return JSON.stringify([{0}.test("\u00e9")]);'),
    ("R3", "answer", [(r"\s", "u")],
     r'return JSON.stringify([{0}.test("\ufeff"), {0}.test("\x1c"), {0}.test("\x85")]);'),
    ("R4", "answer", [(r"\b", "u")], r'return JSON.stringify([{0}.test("\u00e9")]);'),
    ("R5", "answer", [(r"[a-z]", "i"), (r"[a-z]", "iu")],
     r'return JSON.stringify([{0}.test("\u017f"), {1}.test("\u017f")]);'),
    ("R6", "answer", [(".", ""), (".", "s")],
     r'return JSON.stringify([{0}.test("\r"), {0}.test("\u2028"), {0}.test("\x85"), {1}.test("\n")]);'),
    ("R7", "answer", [("a$", "")], r'return JSON.stringify([{0}.test("a\n")]);'),
    ("R7b", "answer", [("^b", "m")], r'return JSON.stringify([{0}.test("a\rb"), {0}.test("a\u2028b")]);'),
    ("R8", "answer", [(r"(?<n>a)\k<n>", "")], r'return JSON.stringify([{0}.test("aa")]);'),
    ("R9", "answer", [(r"\u{61}", "u"), (r"\u{61}", "")],
     r'return JSON.stringify([{0}.test("a"), {1}.test("a")]);'),
    ("R10", "refused", [(r"\p{L}", "u")], r'return JSON.stringify([{0}.test("a")]);'),
    ("R11", "answer", [("(?<=a+)b", ""), (r"(?<=(\d+)(\d+))$", "")],
     r'const m = {1}.exec("1053"); '
     r'return JSON.stringify([{0}.test("aab"), m === null ? null : [m[1], m[2]]]);'),
    ("R12", "answer", [(r"(?:(a)|b)\1", ""), (r"\1(a)", "")],
     r'return JSON.stringify([{0}.test("b"), {1}.test("a")]);'),
    ("R12b", "answer", [("(?:(a)|b)*", "")],
     r'const m = {0}.exec("ab"); '
     r'return JSON.stringify(m === null ? null : [[...m], m.index, m.input, m.groups]);'),
    ("R13", "answer", [(r"\u017f", "i"), (r"\u017f", "iu"), (r"\u212a", "iu"), (r"\u00df", "iu")],
     r'return JSON.stringify([{0}.test("s"), {1}.test("s"), {2}.test("k"), {3}.test("SS")]);'),
    ("R14", "answer", [("(?:)", "gu"), ("(?:)", "g"), ("x*", "g")],
     r'return JSON.stringify(["\ud83d\ude04".replace({0}, "-"), "\ud83d\ude04".replace({1}, "-"), '
     r'"abxd".replace({2}, "-")]);'),
    ("R15", "answer", [("a", "y")],
     r'const r = {0}; r.lastIndex = 1; const a = r.test("ba"); const b = r.lastIndex; '
     r'const c = r.test("ba"); return JSON.stringify([a, b, c, r.lastIndex]);'),
    ("R16", "answer", [("[]", ""), ("[^]", "")],
     r'return JSON.stringify([{0}.test("a"), {1}.test("\n")]);'),
    ("R17", "answer", [(r"\A", ""), (r"\Z", "")],
     r'return JSON.stringify([{0}.test("A"), {1}.test("Z")]);'),
    ("R18d", "answer", [("a(b)", "d")],
     r'const m = {0}.exec("ab"); return JSON.stringify(m === null ? null : (m as any).indices[1]);'),
    ("R18v", "refused", [(r"[\p{L}--[a-z]]", "v")], r'return JSON.stringify([{0}.test("a")]);'),
    ("R19", "answer", [("^.$", ""), ("^.$", "u")],
     r'return JSON.stringify(["\ud83d\ude04".length, {0}.test("\ud83d\ude04"), {1}.test("\ud83d\ude04")]);'),
    ("R20", "answer", [("a{,2}", "")], r'return JSON.stringify([{0}.test("a{,2}")]);'),
    ("R21", "answer", [(r"\cJ", ""), (r"\0", ""), (r"[\b]", "")],
     r'return JSON.stringify([{0}.test("\n"), {1}.test("\0"), {2}.test("\b")]);'),
    ("R22a", "answer", [("(?i)a", "")], None),
    ("R22b", "answer", [("(?i:a)", "")], r'return JSON.stringify([{0}.test("A")]);'),
]


def literal(source, flags):
    return "/" + source.replace("/", "\\/") + "/" + flags


def dynamic(source, flags):
    return "new RegExp(%s, %s)" % (json.dumps(source), json.dumps(flags))


def body(template, regexes, form):
    make = literal if form == "literal" else dynamic
    out = template
    for n, (source, flags) in enumerate(regexes):
        out = out.replace("{%d}" % n, make(source, flags))
    return out


rows = []
for rid, verdict, regexes, template in ROWS:
    row = {"id": rid, "verdict": verdict}
    if template is None:
        # `(?i)a` is a SyntaxError in Node, so only the dynamic form can run
        row["dynamic"] = (
            "try { new RegExp(%s, \"\"); return JSON.stringify(\"no error\"); } "
            "catch (e) { return JSON.stringify([(e as Error).name, e instanceof SyntaxError]); }"
            % json.dumps(regexes[0][0])
        )
    else:
        row["literal"] = body(template, regexes, "literal")
        row["dynamic"] = body(template, regexes, "dynamic")
    rows.append(row)
print("[\n" + ",\n".join(json.dumps(r, ensure_ascii=True) for r in rows) + "\n]")

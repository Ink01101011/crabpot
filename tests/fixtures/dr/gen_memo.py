#!/usr/bin/env python3
"""DR19 (E19.2): writes `memo_cases.json` (the DR-T15 catastrophic set and the B19.2 patterns at n of 8, 16
and 24, each on a failing and a matching subject) and `memo_equiv.json` (the same patterns at n = 100,000,
each beside the linear pattern Node can run instead: `for` is the pattern under test, `p` its equivalent).
Pin both with `node pin.mjs <file>`. Run as `python3 gen_memo.py <dir>`."""
import json
import os
import sys

# (pattern, flags, tails that fail, tail that matches, the linear pattern Node can run instead)
PATTERNS = [
    ("(a*)*b", "s", ["c", "cb"], "b", "a*b"),
    ("(a+)+b", "s", ["c", "cb"], "b", "a+b"),
    ("(a|aa)+$", "s", ["b"], "", "a+$"),
    ("(a|a)*b", "", ["c", "cb"], "b", "a*b"),
    (r"^(\w+\s?)*$", "s", ["!"], "", r"^[\w\s]*$"),
    ("a*a*a*[bc]", "s", ["d"], "b", "a*[bc]"),
]


def subject(pattern, n, tail):
    unit, count = ("ab ", n // 3) if pattern.startswith("^(") else ("a", n)
    return {"rep": [unit, count, tail]}


def lines(cases):
    return "[\n" + ",\n".join(json.dumps(case, ensure_ascii=True) for case in cases) + "\n]\n"


def main():
    out = sys.argv[1]
    cases = []
    # B19.1: the DR-T15 catastrophic set
    for pattern, flags, n, tail in [
        ("(a*)*b", "s", 20, "cb"),
        ("(a|a)*b", "", 20, "cb"),
        ("(a+)+b", "s", 20, "cb"),
        ("(a|aa)+$", "s", 24, "b"),
    ]:
        cases.append({"p": pattern, "f": flags, **subject(pattern, n, tail)})
    for pattern, flags, fails, matches, _ in PATTERNS:
        for n in (8, 16, 24):
            for tail in fails + [matches]:
                cases.append({"p": pattern, "f": flags, **subject(pattern, n, tail)})
    with open(os.path.join(out, "memo_cases.json"), "w") as handle:
        handle.write(lines(cases))
    equiv = []
    for pattern, flags, fails, matches, linear in PATTERNS:
        for tail in fails + ([matches] if pattern == "a*a*a*[bc]" else []):
            equiv.append({"p": linear, "f": "s", "op": "test", "for": pattern, **subject(pattern, 100_000, tail)})
    with open(os.path.join(out, "memo_equiv.json"), "w") as handle:
        handle.write(lines(equiv))


main()

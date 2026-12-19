# DR-T13 (AT2): grows tests/fixtures/dr/syntax_corpus.json with the cases the task names, in order,
# without touching the lines already there (so their pinned lines in the .node.jsonl stay valid):
#   python3 gen_syntax_corpus.py <syntax_corpus.json>      then:  node pin.mjs <syntax_corpus.json>
# - "t": "flags"  the nine flag-validation cases over the pattern `a` (tagged here)
# - "t": "r"      the pattern of every research row R1-R22, each under "" and "u"
# - "t": "x"      X1-X4 under "" and "u"
# - "t": "gen"    120 patterns of the T2 generator (the LCG of tests/dr_agreement_fast.rs, seed 4848),
#                 each under "" and "u"
import json
import sys

R_ROWS = {
    "R1": ["\\d"], "R2": ["\\w"], "R3": ["\\s"], "R4": ["\\b"],
    "R5": ["[a-z]"], "R13": ["\\u017f", "\\u212a", "\u00df", "\u017f"],
    "R6": ["."], "R7": ["a$"], "R7b": ["^b"],
    "R8": ["(?<n>a)\\k<n>"], "R9": ["\\u{61}"], "R10": ["\\p{L}"],
    "R11": ["(?<=a+)b", "(?<=(\\d+)(\\d+))$"],
    "R12": ["(?:(a)|b)\\1", "\\1(a)"], "R12b": ["(?:(a)|b)*"],
    "R14": ["(?:)", "x*"], "R19": ["^.$"], "R15": ["a"],
    "R16": ["[]", "[^]"], "R17": ["\\A", "\\Z"], "R18": ["[\\p{L}--[a-z]]", "a(b)"],
    "R20": ["a{,2}"], "R21": ["\\cJ", "\\0", "[\\b]"], "R22": ["(?i)a", "(?i:a)"],
}
R_FLAGS = {"R5": ["", "u", "i", "iu"], "R13": ["", "u", "i", "iu"], "R18": ["", "u", "v", "d", "du"],
           "R14": ["", "u", "g", "gu"], "R15": ["", "u", "y", "yu"], "R6": ["", "u", "s", "su"],
           "R7b": ["", "u", "m", "mu"]}
X = [
    "^([0-9a-f]{40}|[0-9a-f]{64})$",
    "^[A-Za-z0-9][A-Za-z0-9._-]*$",
    "^sha256:[0-9a-f]{64}$",
    "^\\d{4}-\\d{2}-\\d{2}T\\d{2}:\\d{2}:\\d{2}\\.\\d{3}Z$",
]
TOKENS = [
    "a", "b", "0", "9", "_", "-", ",", ":", "/", "^", "$", ".", "|", "*", "+", "?", "(", ")", "[",
    "]", "{", "}", "\\d", "\\w", "\\s", "\\D", "\\W", "\\S", "\\b", "\\B", "\\n", "\\x41",
    "\\u0041", "(?:", "(?=", "(?!", "(?<=", "(?<!", "{2}", "{1,3}", "{2,}", "[a-c]", "[^0-9]",
    "\\u00e9",
]


def generated(seed, count):
    x = seed
    def nxt():
        nonlocal x
        x = (x * 6364136223846793005 + 1442695040888963407) % (1 << 64)
        return x >> 33
    out = []
    for _ in range(count):
        n = 1 + nxt() % 8
        out.append("".join(TOKENS[nxt() % 44] for _ in range(n)))
    return out


def main():
    path = sys.argv[1]
    cases = json.load(open(path, encoding="utf-8"))
    seen = {(c["p"], c["f"]) for c in cases}
    for c in cases:
        if c["p"] == "a" and "t" not in c:
            c["t"] = "flags"
    new = []

    def add(p, f, t, **extra):
        if (p, f) in seen:
            return
        seen.add((p, f))
        c = {"p": p, "f": f, "op": "new", "t": t}
        c.update(extra)
        new.append(c)

    for row, patterns in R_ROWS.items():
        for p in patterns:
            for f in R_FLAGS.get(row, ["", "u"]):
                refused = "v" in f or ("u" in f and "\\p{" in p)
                add(p, f, "r", **({"expect": "refused"} if refused else {}))
    for p in X:
        for f in ("", "u"):
            add(p, f, "x")
    for p in generated(4848, 120):
        for f in ("", "u"):
            add(p, f, "gen")
    cases += new
    with open(path, "w", encoding="utf-8") as handle:
        handle.write("[\n" + ",\n".join(json.dumps(c, ensure_ascii=True) for c in cases) + "\n]\n")
    print(len(cases), "cases,", len(new), "new")


main()

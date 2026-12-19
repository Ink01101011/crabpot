# DR-T14 (#48): a grid of patterns around the places V8's regexp tiers have differed (flag-scoped
# groups, `\b`, back references, case folding, astral subjects), as a corpus of pin_ops.mjs cases.
#   python3 gen_tier.py <out.json> [stride]      stride > 1 keeps every stride-th case
#   python3 gen_tier.py <out.json> nested <count> [seed]
#       DR-T14F1 (I1): random patterns of nested modifier groups under a negative lookahead (the
#       shape V8's tiers answer differently), over literal characters
import itertools
import json
import sys

PREFIX = ["", "(?i:a)", "(?-i:a)", "(?i:\\b)", "(?:)", "(?=.)", "(?<=a)", "(?<!a)", "(?:a|)", "^", "$", "(?s:.)"]
ATOM = [
    ".", "\\w", "\\W", "\\b", "\\B", "[a-z]", "[^a]", "(.)\\1", "(.)\\k<x>", "\\1(.)", "(?<x>.)\\k<x>", "[\\w]",
    "[\\W]", "\\u{1F600}", "[^]", "\\S", "$", "a*", "(?:a|b)+", "[\\u017f\\u212a]", "(?<=(.))\\1", "(?=(.))\\1",
]
SUFFIX = ["", "$", "(.)\\1", "\\b", "(?!.)"]
FLAGS = ["", "i", "u", "iu", "m", "um", "ium", "s", "us", "gu", "yu", "gi"]
SUBJECTS = ["aA", "Aa", "\u017fs", "k\u212a", "\U0001F600", "a\U0001F600", "\U0001F600\U0001F600", "a b", "\ud800a", "aa", "ab\n", "A"]

if len(sys.argv) > 2 and sys.argv[2] == "nested":
    import random

    rng = random.Random(int(sys.argv[4]) if len(sys.argv) > 4 else 1)

    def literal():
        return "".join(rng.choice("aAbB") for _ in range(rng.randint(1, 3)))

    def group(depth):
        mod = rng.choice(["i", "-i", "i", "-i", "s", "m", "i-s", "s-i"])
        parts = []
        for _ in range(rng.randint(1, 3)):
            if depth < 3 and rng.random() < 0.45:
                parts.append(group(depth + 1))
            else:
                parts.append(literal())
        return "(?" + mod + ":" + "".join(parts) + ")"

    out = []
    for _ in range(int(sys.argv[3])):
        pre = rng.choice(["", "(?!b)", "(?=a|A)", "(?!B)", "(?:)", "^"])
        body = group(0) if rng.random() < 0.9 else literal() + group(0) + literal()
        suf = rng.choice(["", "", "$", "\\b"])
        subject = rng.choice(["aA", "aa", "AA", "Aa", "ab", "aAa", "AaA", "bB", "aBb", "abAB"])
        out.append({"p": pre + body + suf, "f": rng.choice(["", "i", "u", "iu", "g"]), "s": subject, "ops": ["exec"]})
    with open(sys.argv[1], "w", encoding="utf-8") as handle:
        json.dump(out, handle, ensure_ascii=True)
    print(len(out))
    sys.exit(0)

stride = int(sys.argv[2]) if len(sys.argv) > 2 else 1
cases = []
n = 0
for prefix, atom, suffix, flags in itertools.product(PREFIX, ATOM, SUFFIX, FLAGS):
    for subject in SUBJECTS:
        n += 1
        if n % stride:
            continue
        cases.append({"p": prefix + atom + suffix, "f": flags, "s": subject, "ops": ["exec"]})
with open(sys.argv[1], "w", encoding="utf-8") as handle:
    json.dump(cases, handle, ensure_ascii=True)
print(len(cases))

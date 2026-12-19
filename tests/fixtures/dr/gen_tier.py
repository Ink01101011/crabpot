# DR-T14 (#48): a grid of patterns around the places V8's regexp tiers have differed (flag-scoped
# groups, `\b`, back references, case folding, astral subjects), as a corpus of pin_ops.mjs cases.
#   python3 gen_tier.py <out.json> [stride]      stride > 1 keeps every stride-th case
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

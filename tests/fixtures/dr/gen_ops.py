# DR-T11 (#48): writes a corpus of operation sequences for tests/fixtures/dr/pin_ops.mjs.
#   python3 gen_ops.py <seed> <count> <out.json>     one case per line, as tests/dr_support/mod.rs reads
# Every pattern x flag set x lastIndex value is drawn at random from the lists below; the first
# lines of the file are the directed grid of DR-T10R I1 (twelve `lastIndex` values on the
# `(?<!.)` / u split) so that a small `count` still holds them.
import itertools
import json
import random
import sys

PATTERNS = [
    "a", "a*", "a+?", "", "(a)|b", "(?<n>a)|(?<m>b)", "\\b", "\\B", "^", "$", "^a", "a$", ".", "[^]",
    "(?<!.)", "(?<=a)b", "(?=a)", "(?!a)", "(a)\\1", "\\u{1F600}", ".", "[a-z]+", "\\w+", "x*?",
    "(?:)", "a|ab", "(a*)*", "(a|b)*c", "\\p{L}", "[\\u{1F600}-\\u{1F64F}]", "\\d+", "é", "ß", "\\s",
    "(?i:a)b", "[^a]", "a{2}", "a{1,2}?", "(?<=\\ud83d)\\ude00", "\\ude00",
]
SUBJECTS = [
    "", "a", "aaa", "abab", "ab c", "a😀😀b", "😀", "x\ud83dy", "\ude00a", "éÉßẞ", "a\nb", "AbaB",
    "aaaa b", "ab\n", "xyz1 23",
]
LAST_INDEX = [
    None, 0, 1, 2, 3, 5, 100, -1, -5, 0.5, 1.5, "NaN", "-0", "Infinity", "-Infinity", 2147483647,
    2147483648, 4294967296, 9007199254740992, "undefined", "null", "true", "'1", "'abc",
]
OPS = ["exec", "test", "match", "matchAll", "replace", "replaceAll", "split", "search", "props"]
FLAGS = "dgimsuy"


def flag_set(rng):
    pick = [f for f in FLAGS if rng.random() < 0.4]
    rng.shuffle(pick)
    return "".join(pick)


def main():
    seed, count, out = int(sys.argv[1]), int(sys.argv[2]), sys.argv[3]
    rng = random.Random(seed)
    cases = []
    # DR-T10R I1: the twelve values that send V8's split to the sticky splitter, and the Smi ones.
    for value in [0, 1, 100, 2147483647, "-0", -1, -5, 0.5, 1.5, "NaN", "'1", "undefined", 2147483648,
                  4294967296, 9007199254740992, "Infinity"]:
        cases.append({"p": "(?<!.)", "f": "u", "s": "a😀😀b", "li": value, "ops": ["split", "split"]})
    # every flag set, with and without u, on a few patterns, every lastIndex value
    for flags in ("".join(p) for n in range(0, 4) for p in itertools.combinations(FLAGS, n)):
        for u in ("", "u"):
            f = "".join(sorted(set(flags + u), key="dgimsuy".index))
            case = {"p": rng.choice(PATTERNS), "f": f, "s": rng.choice(SUBJECTS), "ops": OPS}
            li = rng.choice(LAST_INDEX)
            if li is not None:
                case["li"] = li
            cases.append(case)
    while len(cases) < count:
        case = {"p": rng.choice(PATTERNS), "f": flag_set(rng), "s": rng.choice(SUBJECTS),
                "ops": [rng.choice(OPS) for _ in range(rng.randint(1, 4))]}
        li = rng.choice(LAST_INDEX)
        if li is not None:
            case["li"] = li
        cases.append(case)
    with open(out, "w", encoding="utf-8") as handle:
        handle.write("[\n" + ",\n".join(json.dumps(c, ensure_ascii=True) for c in cases) + "\n]\n")


main()

//! Inline expansions and the index facts that thin their guards (docs/compiler/subset.md): inside a
//! loop body `m.get(k)`, `===`, `!==` and `+` are written with a fast arm under an exact-type guard
//! and the helper call as the slow arm; a counted loop's variable and a length are indices, and a
//! `new Map()` receiver is a Map. Held three ways: to what Node v26.13.0 printed for
//! `tests/fixtures/inline_expansions.ts` (`probe()` and `fuzz(3000)`, whose first number counts the
//! cases where a fast function and its guarded twin differ); to the helpers, and the twins to each
//! other, on Python values no JS program can build (ints past 2**53, bools, BigInts, `-0.0`); and
//! each guard is shown to matter by a mutation of it.

mod node_probe;
use node_probe::{PROBE_AND_FUZZ, compile, mutated, run};

const SOURCE: &str = include_str!("fixtures/inline_expansions.ts");
const NODE: &str = include_str!("fixtures/inline_expansions.node.txt");

/// A number is compared by its value and the sign of a zero (an int or a float is no JS fact).
const EQUAL_TO_THE_HELPERS: &str = r#"
import itertools, math, random
from pkg import m as P, _crabpot_runtime as R

class NotAMap:
    _keys = None
    def __init__(self):
        self._entries = {"a": "not a Map"}

class SubMap(R._JsMap):
    pass

POOL = [
    "a", "1", "", "\U0001F600", "\ud83d", 0, 1, -1, 2, 7, -0.0, 0.0, 0.5, 1.0, 1.5, float("nan"),
    float("inf"), True, False, None, R._JS_UNDEFINED, R._JsBigInt(5), R._JsBigInt(2**70),
    2**52 - 1, 2**52, 2**52 + 1, -(2**52), -(2**52) - 1, 2**53 - 1, 2**53, 2**53 + 1, -(2**53) - 1,
    2**60, 10**30, 2.0**53, 1e21,
]

def norm(v):
    if isinstance(v, float) and v != v:
        return ("nan",)
    if type(v) is int or isinstance(v, float):
        return ("number", v, math.copysign(1.0, v))
    return (type(v), v)

def answer(fn, *args):
    try:
        return norm(fn(*args))
    except Exception as err:
        return ("raise", type(err).__name__, str(err))

assert answer(lambda: 0) == answer(lambda: 0.0) != answer(lambda: -0.0) != answer(lambda: False)
bad = 0

def check(label, got, want):
    global bad
    if got != want:
        bad += 1
        if bad < 6:
            print("DIFF", label, got, want)

for a, b in itertools.product(POOL, POOL):
    check(("add", a, b), answer(P.add_in, a, b), answer(R._js_add, a, b))
    check(("eq", a, b), answer(P.eq_in, a, b), answer(R._js_strict_eq, a, b))
    check(("ne", a, b), answer(P.ne_in, a, b), answer(lambda: not R._js_strict_eq(a, b)))
for a in POOL:
    check(("add1", a), answer(P.add_one_in, a), answer(R._js_add, a, 1))

def maps():
    plain, sub = R._JsMap(), SubMap()
    for key in POOL:
        plain.set(key, key)
    sub.set("a", 1)
    return [plain, sub, NotAMap(), {"a": 1}, None]

for m in maps():
    for k in POOL + ["missing"]:
        check(("get", m, k), answer(P.get_in, m, k), answer(R._js_m_get, m, k))

rng = random.Random(91)
for case in range(1500):
    xs = [rng.choice(POOL) for _ in range(rng.randrange(9))]
    addable = [v for v in xs if type(v) in (str, int, float)]
    for name, args in [("map", (xs,)), ("counted", (xs,)), ("sums", (xs[:2], addable))]:
        fast, guarded = getattr(P, name + "_fast"), getattr(P, name + "_guarded")
        check((name, xs), answer(fast, *args), answer(guarded, *args))
print("bad", bad)
"#;

#[test]
fn expansions_and_index_facts_answer_like_node_and_like_the_helpers() {
    let code = compile("m", SOURCE).code;
    for taken in [
        // the expansions themselves
        "._entries.get(k, _JS_UNDEFINED) if type(m) is _JsMap and",
        "a == b if type(a) is type(b) is str or",
        "a != b if type(a) is type(b) is str or",
        "if type(a) is int and type(b) is int and -4503599627370496 <= b <= 4503599627370496",
        // a `new Map()` receiver and a counted index: no key test
        "got = (m._entries.get(i, _JS_UNDEFINED) if type(m) is _JsMap else _js_m_get(m, i))",
        // a counted index: no sign test; `i - 1` may be -1 and keeps it
        "(xs[i] if type(i) is int and i < len(xs) else _js_list_at(xs, i))",
        "(xs[j] if type(j) is int and 0 <= j < len(xs) else _js_list_at(xs, j))",
        // a safe int that is not an index is added as before
        "_js_num(big + 2)",
    ] {
        assert!(code.contains(taken), "`{taken}` missing in:\n{code}");
    }
    let runtime = crabpot::runtime_single();
    assert_eq!(
        run("expand", runtime, &code, PROBE_AND_FUZZ),
        NODE.trim_end()
    );
    assert_eq!(
        run("expand-ref", runtime, &code, EQUAL_TO_THE_HELPERS),
        "bad 0"
    );
    // Seen by Node's answers: a test left out where no fact answers it.
    for (test, from, to) in [
        (
            "expand-sign",
            "(xs[j] if type(j) is int and 0 <= j < len(xs)",
            "(xs[j] if type(j) is int and j < len(xs)",
        ),
        (
            "expand-key",
            "if type(m) is _JsMap and (type(k) is str or type(k) is int and -9007199254740992 <= k <= 9007199254740992) else",
            "if type(m) is _JsMap else",
        ),
    ] {
        let mutant = mutated(&code, from, to);
        assert_ne!(
            run(test, runtime, &mutant, PROBE_AND_FUZZ),
            NODE.trim_end(),
            "{test}"
        );
    }
    // Seen only by Python values: an expansion's guard looser than the helper's own first branch.
    for (test, from, to) in [
        (
            "expand-add",
            " and -4503599627370496 <= b <= 4503599627370496",
            "",
        ),
        (
            "expand-eq",
            "a == b if type(a) is type(b) is str or",
            "a == b if type(a) in (str, bool, float) or",
        ),
    ] {
        let mutant = mutated(&code, from, to);
        assert_ne!(
            run(test, runtime, &mutant, EQUAL_TO_THE_HELPERS),
            "bad 0",
            "{test}"
        );
    }
}

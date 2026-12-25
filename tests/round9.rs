//! `_js_py_round_float9`, the runtime helper a host's adapters use: its fast path against CPython.

mod node_probe;
use node_probe::{compile, mutated, run};

/// `_js_py_round_float9` is CPython's `round(x, 9)`; its fast path must answer the same. The listed
/// values are also what Node v26.13.0 printed for `Number(x.toFixed(9))` (none is an exact tie,
/// where the two differ), in `fixtures/round9.node.json`.
const ROUND9: &str = r#"
import json, math, random, struct
from pkg import _crabpot_runtime as r
fast = r._js_py_round_float9

def same(got, want):
    return type(got) is type(want) and (got != got and want != want or got == want
        and math.copysign(1, got) == math.copysign(1, want))

node = [(x, want) for x, want in json.loads(sys.argv[2])]
off = [(x, fast(float(x))) for x, want in node if fast(float(x)) != want]
random.seed(9)
pool = [0.0, -0.0, 1.0, -1.0, 0.5, 1e-9, 5e-10, 1099.511627775, 1099.511627776, 1099.511627777,
        float("inf"), -float("inf"), float("nan"), 0.1, 7, -7, 0]
gens = [lambda: random.random(), lambda: random.random() * 1000, lambda: random.uniform(0, 1e-6),
        lambda: -random.random() * 50,
        lambda: (random.randrange(10**12) + 0.5) / 1e9,
        lambda: (random.randrange(10**12) + 0.4989) / 1e9,
        lambda: (random.randrange(10**12) + 0.5011) / 1e9,
        lambda: struct.unpack("d", struct.pack("Q", random.getrandbits(62)))[0]]
for g in gens:
    pool += [g() for _ in range(5000)]
bad = [(x, fast(x), round(x, 9)) for x in pool if not same(fast(x), round(x, 9))]
print(off[:3], bad[:3])
"#;

#[test]
fn round_float9_is_cpythons_round() {
    let runtime = crabpot::runtime_single();
    let code = compile("m", "export const a = 1;\n").code;
    let node = include_str!("fixtures/round9.node.json").trim_end();
    let script = ROUND9.replace("sys.argv[2]", &format!("'{node}'"));
    assert_eq!(run("round9", runtime, &code, &script), "[] []");
    // The fast path taken too near a half.
    let mutant = mutated(runtime, "if abs(frac - 0.5) > 1e-3:", "if frac >= 0.0:");
    assert_ne!(run("round9-wide", &mutant, &code, &script), "[] []");
}

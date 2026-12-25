//! A `dict` subclass or a module namespace turned into a string or a number (a Python caller hands
//! compiled code the first; `import * as ns` makes the second).

mod node_probe;
use node_probe::{compile, mutated, run};

/// A `dict` subclass is a plain object: no conversion of it recurses, and each answers as the
/// `dict` does. A module namespace, a `dict` too, inherits no `toString`: Node's TypeError.
/// List, str, int and float subclasses answer as their base; a tuple refuses in words, as before.
const SUBCLASSES: &str = r#"
import collections
from pkg import _crabpot_runtime as r

class D(dict): pass
class L(list): pass
class T(tuple): pass
class S(str): pass
class I(int): pass
class F(float): pass

OPS = [
    r._js_str, r._js_to_string, r._js_to_primitive, r._js_number, lambda v: r._js_add(v, ""),
    lambda v: r._js_add(v, 1), lambda v: r._js_mul(v, 2), lambda v: r._js_lt(v, 1),
    lambda v: r._js_gt(v, 1),
]

def answer(op, value):
    try:
        return repr(op(value))
    except RecursionError:
        return "RECURSION"
    except Exception as err:
        return type(err).__name__ + ": " + str(err)

bad = []
def same(value, base):
    for n, op in enumerate(OPS):
        got, want = answer(op, value), answer(op, base)
        if got != want:
            bad.append((type(value).__name__, n, got, want))

for value in [D(a=1), D(), collections.OrderedDict(a=1), collections.defaultdict(int, a=1),
              collections.Counter("ab")]:
    same(value, dict(value))
for own in [{"toString": lambda *a: "t"}, {"valueOf": lambda *a: 5}, {"toString": 1}]:
    same(D(own), own)
    same(collections.defaultdict(int, own), own)
same(L([1, 2]), [1, 2])
same(S("7"), "7")
same(I(7), 7)
same(F(7.5), 7.5)
print(bad[:3], r._js_str(D()), r._js_number(D()), answer(r._js_str, T((1,))))
"#;

const NAMESPACE: &str = r#"
from pkg import _crabpot_runtime as r
ns = r._JsModuleNs(a=1)
for op in (r._js_str, r._js_number, lambda v: r._js_add(v, "")):
    try:
        print(op(ns))
    except RecursionError:
        print("RECURSION")
    except Exception as err:
        print("TypeError: " + str(err))
"#;

#[test]
fn a_dict_subclass_converts_as_a_plain_object() {
    let runtime = crabpot::runtime_single();
    let code = compile("m", "export const a = 1;\n").code;
    let want = "[] [object Object] nan TypeError: crabpot: String() of T is outside the subset";
    assert_eq!(run("subclasses", runtime, &code, SUBCLASSES), want);
    // Node v26.13.0: `String(ns)`, `Number(ns)` and `ns + ''` of `import * as ns`.
    let node = "TypeError: Cannot convert object to primitive value";
    assert_eq!(
        run("namespace", runtime, &code, NAMESPACE),
        [node; 3].join("\n")
    );
    // Without the subclass test the conversion recurses; without the namespace's, it has a
    // `toString` it does not inherit.
    let mutant = mutated(
        runtime,
        "if kind is dict or kind is not _JsObj and kind is not _JsNullProto and isinstance(value, dict):",
        "if kind is dict:",
    );
    assert_ne!(run("subclasses-old", &mutant, &code, SUBCLASSES), want);
    let mutant = mutated(runtime, " and kind is not _JsModuleNs:", ":");
    assert_ne!(
        run("namespace-old", &mutant, &code, NAMESPACE),
        [node; 3].join("\n")
    );
}

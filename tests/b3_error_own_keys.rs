//! ADLC B3 (#27), R2.12 fix round: an Error's own `message` is not enumerable, so every route that
//! lists own keys (`Object.keys` / `values` / `entries`, spread, object rest, `JSON.stringify`,
//! `Object.assign`) answers as Node 26.13.0 does; fields a subclass declares and properties
//! assigned later stay enumerable.
mod b3_support;

const SOURCE: &str = r####"class E2 extends Error { code = 5; }
class E3 extends Error { message = "own"; }
function show(label: string, e: Error): unknown[] {
  const { ...r } = e;
  return [label, Object.keys(e), Object.values(e), Object.entries(e), { ...e }, r, e.message, "message" in e];
}
export function probe(): string {
  const a = new Error("m");
  const b = new E2("z");
  const c = new Error("c1");
  (c as any).code = 7;
  const d = new Error("m4");
  const f = new Error("m5");
  f.message = "changed";
  const g = new E3("zz");
  const out: unknown[] = [show("plain", a), show("sub", b), show("assigned", c), show("cause", d), show("reassigned", f), show("fieldmsg", g)];
  const keys: string[] = [];
  out.push(keys);
  return JSON.stringify(out);
}
"####;
const NODE: &str = r####"[["plain",[],[],[],{},{},"m",true],["sub",["code"],[5],[["code",5]],{"code":5},{"code":5},"z",true],["assigned",["code"],[7],[["code",7]],{"code":7},{"code":7},"c1",true],["cause",[],[],[],{},{},"m4",true],["reassigned",[],[],[],{},{},"changed",true],["fieldmsg",["message"],["own"],[["message","own"]],{"message":"own"},{"message":"own"},"own",true],[]]
"####;

#[test]
fn error_own_keys_answer_as_node() {
    let got = b3_support::run("t12f", &[("src/t12f.ts", SOURCE)], "t12f");
    assert_eq!(got, NODE);
}

/// `JSON.stringify(err)` and `Object.assign({}, err)` are `{}` in Node; the runtime refuses both,
/// loudly (not a wrong answer).
#[test]
fn json_stringify_and_assign_from_an_error_stay_refused_at_run_time() {
    for body in [
        "JSON.stringify(new Error(\"m\"))",
        "JSON.stringify(Object.assign({}, new Error(\"m\")))",
    ] {
        let source = format!("export function probe(): string {{\n  return {body};\n}}\n");
        let err = b3_support::try_run("t12j", &[("src/t12j.ts", &source)], "t12j").unwrap_err();
        assert!(err.contains("is outside the subset"), "{err}");
    }
}

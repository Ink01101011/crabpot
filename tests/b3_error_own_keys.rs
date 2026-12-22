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

/// `Object.assign({}, err)` is `{}` in Node; the runtime refuses it, loudly (not a wrong answer).
#[test]
fn json_stringify_and_assign_from_an_error_stay_refused_at_run_time() {
    let body = "JSON.stringify(Object.assign({}, new Error(\"m\")))";
    let source = format!("export function probe(): string {{\n  return {body};\n}}\n");
    let err = b3_support::try_run("t12j", &[("src/t12j.ts", &source)], "t12j").unwrap_err();
    assert!(err.contains("is outside the subset"), "{err}");
}

/// J105-RF1 (object model 3.3, o75): `JSON.stringify` of an error, as of any class instance, is
/// its own enumerable keys (Node v26.13.0): `{}` for a plain one, an assigned `code` kept.
#[test]
fn json_stringify_of_an_error_answers_its_enumerable_own_keys() {
    let source = "export function probe(): string {\n  const e: any = new Error(\"m\");\n  e.code = 5;\n  return [JSON.stringify(new Error(\"m\")), JSON.stringify(e), JSON.stringify(new TypeError(\"x\"))].join(\"|\");\n}\n";
    let got = b3_support::run("t12k", &[("src/t12k.ts", source)], "t12k");
    assert_eq!(got.trim_end(), r#"{}|{"code":5}|{}"#);
}

/// Built-in subclasses, a later-assigned `cause` (own, enumerable) and `stack` (kept
/// non-enumerable), pinned from Node 26.13.0.
const BUILTIN: &str = r####"function show(label: string, e: Error): unknown[] {
  const { ...r } = e;
  return [label, Object.keys(e), Object.values(e), { ...e }, r, e.message];
}
export function probe(): string {
  const t = new TypeError("t1");
  const g = new RangeError("r1");
  const c = new Error("c1");
  (c as any).cause = 1;
  const s = new Error("s1");
  (s as any).stack = "custom";
  return JSON.stringify([show("type", t), show("range", g), show("cause", c), show("stack", s)]);
}
"####;
const BUILTIN_NODE: &str = r####"[["type",[],[],{},{},"t1"],["range",[],[],{},{},"r1"],["cause",["cause"],[1],{"cause":1},{"cause":1},"c1"],["stack",[],[],{},{},"s1"]]
"####;

#[test]
fn builtin_errors_and_assigned_cause_answer_as_node() {
    let got = b3_support::run("t12g", &[("src/t12g.ts", BUILTIN)], "t12g");
    assert_eq!(got, BUILTIN_NODE);
}

//! ADLC B3 (#27), R2.8: computed property keys.
mod b3_support;

const SOURCE: &str = include_str!("fixtures/b3/t08_computed_key.ts");
const NODE: &str = include_str!("fixtures/b3/t08_computed_key.node.txt");

#[test]
fn t08_computed_key() {
    let got = b3_support::run("t08", &[("src/t08.ts", SOURCE)], "t08");
    assert_eq!(got, NODE);
}

const ORDER: &str = r#"export function probe(): string {
  const log: string[] = [];
  const f = (): string => { log.push("f"); return "a"; };
  const g = (): number => { log.push("g"); return 1; };
  const h = (): string => { log.push("h"); return "b"; };
  const i = (): number => { log.push("i"); return 2; };
  const o = { [f()]: g(), [h()]: i() };
  const d = { x: 1, [("y")]: 2, ["x"]: 3 };
  const k = { [NaN]: 1, [1e21]: 2, [true]: 3, [null as unknown as string]: 4, [undefined as unknown as string]: 5, [1.0]: 6, [10]: 7, [2]: 8, b: 9 };
  return JSON.stringify([log, o, d, Object.keys(d), k, { ...k }]);
}
"#;

#[test]
fn keys_evaluate_in_source_order_and_stringify_as_node() {
    let got = b3_support::run("t08o", &[("src/t08o.ts", ORDER)], "t08o");
    assert_eq!(
        got,
        include_str!("fixtures/b3/t08_computed_key_order.node.txt")
    );
}

/// J105-SY2 (PM2 q07): a plain method under a computed key compiles (`tests/sy2_heritage.rs`,
/// `q07_computed_method_key`). J105-FMX (merge of SY #87 into FM): since FM3 an object method that
/// names `this` compiles too (FM1 spec 3.2), so under a computed key it answers as Node: `this` is
/// the receiver of a member call, and a detached call reads `undefined`'s property (TypeError).
#[test]
fn a_computed_method_key_that_uses_this_answers_as_node() {
    let source = "export const o = { n: 1, ['m'](): number { return this.n; } };\nexport function probe(): string {\n  const f = o.m;\n  let r = '';\n  try { r = String(f()); } catch (e) { r = 'E:' + (e as Error).constructor.name; }\n  return [o.m(), o['m'](), r].join(',');\n}\n";
    // Node v26.13.0 answered `1,1,E:TypeError` (probe x10 of J105-FMX).
    assert_eq!(
        b3_support::run("t08m_this", &[("src/t08m.ts", source)], "t08m"),
        "1,1,E:TypeError\n"
    );
}

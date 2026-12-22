//! ADLC B3 (#27), R2.12: `const { a, ...rest } = o`.
mod b3_support;

const SOURCE: &str = include_str!("fixtures/b3/t12_object_rest.ts");
const NODE: &str = include_str!("fixtures/b3/t12_object_rest.node.txt");

#[test]
fn answers_as_node() {
    let got = b3_support::run("t12", &[("src/t12.ts", SOURCE)], "t12");
    assert_eq!(got, NODE);
}

/// Pinned from Node 26.13.0 (`node --no-warnings`, the source run as written).
const EDGES: &str = r####"class Point {
  x = 1;
  y = 2;
  sum(): number {
    return this.x + this.y;
  }
}

function msg(f: () => unknown): string {
  try {
    f();
    return "no error";
  } catch (e) {
    return (e as Error).message;
  }
}

export function probe(): string {
  const out: unknown[] = [];
  // a string, an array with a hole, a Map, a number, a class instance (own fields only)
  const { ...fromString } = "ab";
  const { ...fromArray } = [1, 2, 3];
  const { ...fromMap } = new Map<string, number>([["k", 1]]);
  const { ...fromNumber } = 5 as unknown as object;
  const { x, ...fromPoint } = new Point();
  out.push(fromString, fromArray, fromMap, fromNumber, x, fromPoint);
  // a frozen source: the rest is a fresh, unfrozen plain object
  const frozen = Object.freeze({ a: 1, b: 2 });
  const { a: fa, ...thawed } = frozen;
  thawed.c = 3;
  out.push(fa, thawed, Object.isFrozen(thawed), Object.isFrozen(frozen));
  // integer-like keys first, then insertion order
  const { b: _b, ...ordered } = { b: 1, z: 2, a: 4 } as Record<string, number>;
  out.push(Object.keys(ordered));
  // defaults run only for undefined, in order, before the rest is copied
  const log: string[] = [];
  const dflt = (name: string, v: number): number => {
    log.push(name);
    return v;
  };
  const src: Record<string, number | undefined | null> = { a: undefined, b: null, c: 3, d: 4 };
  const { a = dflt("first", 10), b = dflt("second", 11), e = dflt("third", 12), ...others } = src;
  out.push(a, b, e, others, log);
  const mutated: Record<string, number> = { p: 1, q: 2 };
  const { p = 0, ...afterDefault } = mutated;
  out.push(p, afterDefault);
  // each iteration's rest is its own
  const getters: Array<() => unknown> = [];
  for (const item of [{ id: 1, tag: "x" }, { id: 2, tag: "y" }] as Array<{ id: number; tag: string }>) {
    const { id, ...restItem } = item;
    getters.push(() => [id, restItem]);
  }
  out.push(getters.map((g) => g()));
  // a nullish source
  const nothing: { a?: number; b?: number } | null = null as { a?: number; b?: number } | null;
  const holder = { inner: null as { a?: number } | null };
  out.push(
    msg(() => {
      const { a, ...r } = nothing!;
      return [a, r];
    }),
    msg(() => {
      const { ...r } = nothing!;
      return r;
    }),
    msg(() => {
      const { a, ...r } = holder.inner!;
      return [a, r];
    }),
    msg(() => {
      const { a = 1, ...r } = nothing!;
      return [a, r];
    }),
  );
  return JSON.stringify(out);
}
"####;
const EDGES_NODE: &str = r####"[{"0":"a","1":"b"},{"0":1,"1":2,"2":3},{},{},1,{"y":2},1,{"b":2,"c":3},false,true,["z","a"],10,null,12,{"c":3,"d":4},["first","third"],1,{"q":2},[[1,{"tag":"x"}],[2,{"tag":"y"}]],"Cannot destructure property 'a' of 'nothing' as it is null.","Cannot destructure 'nothing' as it is null.","Cannot destructure property 'a' of 'holder.inner' as it is null.","Cannot read properties of null (reading 'a')"]
"####;

#[test]
fn edges_answer_as_node() {
    let got = b3_support::run("t12e", &[("src/t12e.ts", EDGES)], "t12e");
    assert_eq!(got, EDGES_NODE);
}

#[test]
fn a_nullish_source_it_cannot_name_raises_outside_the_subset() {
    let source = r#"
function make(): { a?: number } | undefined {
  return undefined;
}
export function probe(): string {
  const { a, ...rest } = make()!;
  return JSON.stringify([a, rest]);
}
"#;
    // J105-SCX (SCR m1): V8 prints a call as `make(...)` (`v8_render`), so this one is named
    // now: Node v26.13.0's text.
    let err = b3_support::try_run("t12n", &[("src/t12n.ts", source)], "t12n").unwrap_err();
    assert!(
        err.contains("Cannot destructure property 'a' of 'make(...)' as it is undefined."),
        "{err}"
    );
}

#[test]
fn what_cannot_be_exact_stays_refused() {
    let computed = "const k = \"a\";\nexport function probe(): string {\n  const { [k]: v, ...rest } = { a: 1, b: 2 };\n  return JSON.stringify([v, rest]);\n}\n";
    // J105-SCX (SCR m1): a computed key compiles now (Node v26.13.0's answer).
    assert_eq!(
        b3_support::run("r1c", &[("src/r1c.ts", computed)], "r1c"),
        "[1,{\"b\":2}]\n"
    );
    let own = "export function probe(): string {\n  const o: Record<string, number> = { a: 1 };\n  const { a = rest, ...rest } = o;\n  return JSON.stringify([a, rest]);\n}\n";
    b3_support::refused(
        &[("src/r2.ts", own)],
        "destructuring default that names its own binding",
    );
    let nested = "export function probe(): string {\n  const o = { a: { b: 1 }, c: 2 };\n  const { a: { b }, ...rest } = o;\n  return JSON.stringify([b, rest]);\n}\n";
    // J105-SC1: a nested pattern compiles now (Node v26.13.0's answer).
    assert_eq!(
        b3_support::run("r3n", &[("src/r3n.ts", nested)], "r3n"),
        "[1,{\"c\":2}]\n"
    );
    let looped = "export function probe(): string {\n  const fns: Array<() => unknown> = [];\n  for (const o of [{ a: 1, b: 2 }]) {\n    let { a, ...rest } = o;\n    rest = { b: 3 };\n    fns.push(() => rest);\n  }\n  return JSON.stringify(fns.map((f) => f()));\n}\n";
    // J105-SCX (SCR M2): the closure reads the iteration's cell (Node v26.13.0's answer).
    assert_eq!(
        b3_support::run("r4l", &[("src/r4l.ts", looped)], "r4l"),
        "[{\"b\":3}]\n"
    );
}

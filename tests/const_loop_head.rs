//! `for (const end = f(); test; update)`: the head's constants are bound once, before the loop, and nothing writes them.
//! `NODE` is what Node v26.13.0 answered for `PROBE`, recorded once.
mod b3_support;
mod dr_support;

const PROBE: &str = r##"const lines: string[] = [];
const say = (...xs: unknown[]) => { lines.push(xs.map(String).join(" ")); };
function down(n: number, deepest: number): string {
  let at = n; let s = "";
  for (const end = Math.max(0, at - deepest); at > end; ) { s += at; at--; }
  return s;
}
say(down(5, 2), down(2, 9), down(0, 1) === "");
function two(xs: string[]): string[] {
  const out: string[] = []; let i = 0;
  for (const a = xs.length, b = "-"; i < a; i++) out.push(xs[i] + b);
  for (const a = 1, [c, d] = ["p", "q"]; i > a; i--) { if (i === 2) continue; out.push(c + d + i + a); if (i < -3) break; }
  return out;
}
say(two(["x", "y", "z", "w"]).join());
function shadow(end: number): number[] {
  const r: number[] = []; let k = 0;
  for (const end = 2; k < end; k++) { const end = 7; r.push(end); }
  r.push(end);
  for (const end = k + 2; k < end; k++) for (const end = k + 1, z = k; k < end; k++) r.push(end, z);
  r.push(end); return r;
}
say(shadow(99).join());
function caught(): number[] {
  const fs: Array<() => number> = []; let i = 0;
  for (const o = { n: 0 }; i < 3; i++) { o.n++; fs.push(() => o.n * 10 + i); }
  return fs.map((f) => f());
}
say(caught().join());
function* gen(n: number) { let i = 0; for (const m = n * 2; i < m; i++) yield i; }
say([...gen(2)].join());
let m = 0;
for (const top = 3, s = `t${top}`; m < top; m++) say(s, m);
let count = 0;
for (const _ = count++; m > 0; m--) {}
say(count, m);
function none(): string { let i = 0; outer: for (const e = 3; ; ) { while (true) { if (++i > e) break outer; continue outer; } } return "i" + i; }
say(none());
try { let q = 0; for (const x = (null as any).y; q < 1; q++) say(x); } catch (e) { say((e as Error).message); }
export function probe(): string { return lines.join("\n"); }
"##;

const NODE: &str = "54 21 true\n\
x-,y-,z-,w-,pq41,pq31\n\
7,7,99,3,2,99\n\
33,33,33\n\
0,1,2,3\n\
t3 0\n\
t3 1\n\
t3 2\n\
1 0\n\
i4\n\
Cannot read properties of null (reading 'y')\n";

#[test]
fn a_const_head_is_bound_once_and_answers_like_node() {
    let sources = [("src/probe.ts", PROBE)];
    assert_eq!(
        b3_support::try_run_inlined("const_head", &sources, "probe").as_deref(),
        Ok(NODE)
    );
    assert_eq!(
        b3_support::try_run_split("const_head", &sources, "probe").as_deref(),
        Ok(NODE)
    );
}

#[test]
fn a_write_to_a_const_head_is_refused() {
    for (source, why) in [
        (
            "export function probe() { for (const i = 0; i < 3; i++) {} }",
            "assignment to the const binding `i`",
        ),
        (
            "export function probe() { let k = 0; for (const [a] = [1]; k < 1; k++) { a = 2; } }",
            "assignment to the const binding `a`",
        ),
        (
            "export function probe() { let k = 0; for (using r = null; k < 1; k++) {} }",
            "other than a let declaration",
        ),
    ] {
        let compiled =
            crabpot::compile_modules(&[("src/probe.ts", source)], &b3_support::options());
        let lines = compiled
            .err()
            .unwrap_or_else(|| panic!("compiled: {source}"));
        assert!(lines.iter().any(|l| l.contains(why)), "{source}: {lines:?}");
    }
}

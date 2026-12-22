//! ADLC B3 (#27), R2.17: `do ... while`.
mod b3_support;

const SOURCE: &str = include_str!("fixtures/b3/t17_do_while.ts");
const NODE: &str = include_str!("fixtures/b3/t17_do_while.node.txt");

#[test]
fn t17_do_while() {
    let got = b3_support::run("t17", &[("src/t17.ts", SOURCE)], "t17");
    assert_eq!(got, NODE);
}

/// Pinned against Node 26.13.0: `continue` jumps to the test (never the top), `break`, nested
/// do-whiles, a side-effecting test, a body binding captured per iteration (with and without a
/// `continue`), unbraced bodies and truthiness of the test.
const PROBE: &str = r####"export function probe(): string {
  const out: unknown[] = [];
  // continue goes to the condition
  let i = 0; let tests = 0;
  do { i++; if (i < 3) continue; out.push("body" + i); } while ((tests = tests + 1, i < 5));
  out.push(i, tests);
  // continue + never-true condition: body once
  let a = 0;
  do { a++; continue; } while (false);
  out.push(a);
  // break
  let b = 0;
  do { b++; if (b === 2) break; } while (b < 10);
  out.push(b);
  // nested with continue/break
  const log: string[] = [];
  let x = 0;
  do {
    x++;
    let y = 0;
    do { y++; if (y === 2) continue; if (y > 3) break; log.push(x + ":" + y); } while (y < 5);
    if (x === 1) continue;
  } while (x < 3);
  out.push(log.join(","));
  // closure per iteration
  const fs: Array<() => number> = [];
  let k = 0;
  do { const v = k * 10; fs.push(() => v); k++; } while (k < 3);
  out.push(fs.map(f => f()));
  // closure + continue
  const gs: Array<() => number> = [];
  let m = 0;
  do { m++; const w = m * 100; gs.push(() => w); if (m % 2) continue; } while (m < 4);
  out.push(gs.map(f => f()));
  // side effect cond / walrus
  let c = 0, d = 0;
  do { d += 2; } while ((c = c + 1) < 3);
  out.push(c, d);
  // ASI no braces
  let z = 0;
  do z++; while (z < 3)
  out.push(z);
  // truthiness
  let s = "ab";
  do { s = s.slice(1); } while (s);
  out.push(JSON.stringify(s));
  let arr = [1, 2];
  do { arr.pop(); } while (arr.length);
  out.push(arr.length);
  // return inside
  const f = (n: number): number => { do { if (n > 2) return n; n++; } while (n < 10); return -1; };
  out.push(f(0), f(20));
  // shadow: body let with same name as an outer variable read in cond
  let q = 3;
  do { let q2 = q; q--; out.push(q2); } while (q > 1);
  return JSON.stringify(out);
}
"####;
const PROBE_NODE: &str = r####"["body3","body4","body5",5,5,1,2,"1:1,1:3,2:1,2:3,3:1,3:3",[0,10,20],[100,200,300,400],3,6,3,"\"\"",0,3,20,3,2]"####;

#[test]
fn t17_continue_runs_the_test() {
    let sources = [("src/t17p.ts", PROBE)];
    let got = b3_support::run("t17p", &sources, "t17p");
    assert_eq!(got.trim_end(), PROBE_NODE);
}

/// A loop-body binding follows the loop rules for a closure exactly as in a `while` body. J105-SCX
/// (SCR M2): a `let` the iteration assigns after a closure reads it is a per-iteration cell, so this
/// compiles (it was refused, `a \`let\` the loop assigns after declaring it`); Node v26.13.0's
/// answer is recorded in the fixture.
#[test]
fn t17_body_closures_follow_the_loop_rules() {
    const SOURCE: &str = include_str!("fixtures/b3/t17c_do_while_body_closures.ts");
    const NODE: &str = include_str!("fixtures/b3/t17c_do_while_body_closures.node.txt");
    let got = b3_support::run("t17c", &[("src/t17c.ts", SOURCE)], "t17c");
    assert_eq!(got.trim_end(), NODE.trim_end());
}

/// J105-CF1 (C10): a labelled do-while compiles; `continue label` from a nested loop runs its test
/// (it was refused here; Node's answer: `tests/cf1_control_flow.rs`, fixture `cf1/p16`).
#[test]
fn t17_labelled_do_while_compiles() {
    let source = "export function probe(): string {\n  let n = 0;\n  lbl: do { n++; } while (n < 2);\n  return String(n);\n}\n";
    let got = b3_support::run("t17l", &[("src/t17l.ts", source)], "t17l");
    assert_eq!(got.trim(), "2");
}

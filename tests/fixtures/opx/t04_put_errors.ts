// J105-OPX M4: a write through a string, a primitive, null / undefined or a Map's size throws the
// catchable TypeError, as a statement and as a value.
function show(f: () => any): string {
  try { const r = f(); return "no throw " + String(r); } catch (e) { return (e as Error).name + ": " + (e as Error).message; }
}
export function probe(): string {
  const out: string[] = [];
  const s: any = "abc";
  out.push("s0 " + show(() => (s[0] = "z")));
  out.push("s0stmt " + show(() => { s[0] = "z"; }));
  out.push("s7 " + show(() => (s[7] = "z")));
  out.push("slen " + show(() => (s.length = 1)));
  out.push("sfoo " + show(() => (s.foo = 1)));
  out.push("sone " + show(() => { s["1"] = 1; }));
  out.push("sadd " + show(() => { s[0] += "z"; }));
  const m: any = new Map();
  const st: any = new Set();
  out.push("msize " + show(() => (m.size = 3)));
  out.push("msizestmt " + show(() => { m.size = 3; }));
  out.push("ssize " + show(() => (st.size = 3)));
  out.push("mkey " + String(m.size));
  const n: any = null;
  const u: any = undefined;
  out.push("null " + show(() => { n.x = 1; }));
  out.push("nullval " + show(() => (n.x = 1)));
  out.push("undef " + show(() => { u.x = 1; }));
  out.push("nullidx " + show(() => { n[0] = 1; }));
  out.push("undefkey " + show(() => (u["k"] = 1)));
  const num: any = 5;
  const flag: any = true;
  const big: any = 12n;
  out.push("num " + show(() => { num.x = 1; }));
  out.push("bool " + show(() => (flag.x = 1)));
  out.push("big " + show(() => { big.x = 1; }));
  // a write that works still works, and the value is the one assigned
  const o: any = { a: 1 };
  out.push("ok " + show(() => (o.a = 2)) + " " + String(o.a));
  const xs: any = [1, 2];
  out.push("okel " + show(() => (xs[1] = 9)) + " " + String(xs));
  return out.join("\n");
}

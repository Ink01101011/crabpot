// J105-OPX M1: `-=` on an unproven member: ToNumeric of both sides, BigInt exactly, a mix throws.
let calls = 0;
function k(): string { calls++; return "v"; }
function ki(): number { calls++; return 1; }
function show(f: () => any): string {
  try { return String(f()); } catch (e) { return (e as Error).name + ": " + (e as Error).message; }
}
export function probe(): string {
  const out: string[] = [];
  const o: any = { v: "12" };
  o.v -= 1;
  out.push("str " + String(o.v));
  o.v = null; o.v -= 1;
  out.push("null " + String(o.v));
  o.v = undefined; o.v -= 1;
  out.push("undef " + String(o.v));
  o.v = [5]; o.v -= 1;
  out.push("arr " + String(o.v));
  o.v = 1n; o.v -= 1n;
  out.push("big " + String(o.v) + " " + typeof o.v);
  o.v = 1n;
  out.push("mix " + show(() => { o.v -= 1; return o.v; }));
  o.v = 1;
  out.push("mix2 " + show(() => { o.v -= 1n; return o.v; }));
  o.v = -0; o.v -= 0;
  out.push("negzero " + String(Object.is(o.v, -0)));
  o.v = 0; o.v -= -0;
  out.push("poszero " + String(Object.is(o.v, 0)));
  o.v = 2.5; o.v -= 0.5;
  out.push("float " + String(o.v));
  o.v = true; o.v -= true;
  out.push("bool " + String(o.v));
  o.v = "x"; o.v -= 1;
  out.push("nan " + String(o.v));
  // as a value
  o.v = "12";
  out.push("val " + String(o.v -= 1) + " " + String(o.v));
  o.v = null;
  out.push("valnull " + String(o.v -= 1));
  o.v = undefined;
  out.push("valundef " + String(o.v -= 1));
  o.v = 1n;
  out.push("valbig " + String(o.v -= 1n) + " " + typeof o.v);
  o.v = 1n;
  out.push("valmix " + show(() => (o.v -= 1)));
  // on an element, the key evaluated once
  const xs: any = ["12", null, undefined, [5], 1n];
  calls = 0;
  xs[ki()] -= 1;
  out.push("el " + String(xs[1]) + " calls " + String(calls));
  xs[0] -= 2;
  out.push("el0 " + String(xs[0]));
  xs[2] -= 1;
  out.push("el2 " + String(xs[2]));
  xs[3] -= 1;
  out.push("el3 " + String(xs[3]));
  xs[4] -= 1n;
  out.push("el4 " + String(xs[4]) + " " + typeof xs[4]);
  calls = 0;
  const r = (xs[ki()] -= 1);
  out.push("elval " + String(r) + " " + String(xs[1]) + " calls " + String(calls));
  // a computed string key, once
  const rec: any = { v: "12" };
  calls = 0;
  rec[k()] -= 1;
  out.push("key " + String(rec.v) + " calls " + String(calls));
  calls = 0;
  const rv = (rec[k()] -= 1);
  out.push("keyval " + String(rv) + " " + String(rec.v) + " calls " + String(calls));
  return out.join("\n");
}

// J105-BIX (owner ruling 2026-12-22): `**` and `**=` of operands not proven numbers or BigInts,
// through `_js_pow` (V8's math::pow: `x ** 2` is `x * x`, `x ** 0.5` is `sqrt(x + 0)`).
function show(v: unknown): string {
  if (typeof v === "bigint") return String(v) + "n";
  if (typeof v === "string") return JSON.stringify(v);
  if (typeof v === "number" && Object.is(v, -0)) return "-0";
  return String(v);
}
function t(f: () => unknown): string {
  try { return show(f()); } catch (e) { const x = e as Error; return x.name + ": " + x.message; }
}
function p(a: any, b: any): any { return a ** b; }
function pa(a: any, b: any): any { let c = a; c **= b; return c; }
function box(n: any): any { return { valueOf() { return n; } }; }
export function probe(): string {
  const out: string[] = [];
  out.push(t(() => p(2, 0.5)));
  out.push(t(() => p(0.9999999999999999, 0.5)));
  out.push(t(() => p(1.7976931348623157e308, 0.5)));
  out.push(t(() => p(-19.149364316521712, 2)));
  out.push(t(() => p(7.55736559588561, 0.5)));
  out.push(t(() => p(-0, 0.5)));
  out.push(t(() => p(-Infinity, 0.5)));
  out.push(t(() => p(-8, 1 / 3)));
  out.push(t(() => p(1, Infinity)));
  out.push(t(() => p(-1, -Infinity)));
  out.push(t(() => p(NaN, 0)));
  out.push(t(() => p(0, -1)));
  out.push(t(() => p(-0, -3)));
  out.push(t(() => p(-2, 1025)));
  out.push(t(() => p(2, -1075)));
  out.push(t(() => p(-2, -1075)));
  out.push(t(() => p(1.0000001, 1e9)));
  out.push(t(() => p(10, 22)));
  out.push(t(() => p(10, -5)));
  out.push(t(() => p(3, 40)));
  out.push(t(() => p("2", "3")));
  out.push(t(() => p(null, 2)));
  out.push(t(() => p(undefined, 2)));
  out.push(t(() => p([3], 2)));
  out.push(t(() => p(box(9), 0.5)));
  out.push(t(() => p(2n, 64n)));
  out.push(t(() => p(-3n, 3n)));
  out.push(t(() => p(2n, -1n)));
  out.push(t(() => p(2n, 1)));
  out.push(t(() => p(2, 1n)));
  out.push(t(() => p(box(2n), 10n)));
  out.push(t(() => p(0n, 0n)));
  out.push(t(() => pa(1.1, 2)));
  out.push(t(() => pa(5n, 3n)));
  out.push(t(() => pa(4, 0.5)));
  out.push(t(() => pa("x", 2)));
  return out.join("\n");
}

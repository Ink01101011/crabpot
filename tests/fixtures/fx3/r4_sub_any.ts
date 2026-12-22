// J105-FX3 row 4: `a - b` and `c -= d` on values not proven numbers, through `_js_sub`.
function sub(a: any, b: any): any { return a - b; }
function dec(c: any, d: any): any { c -= d; return c; }
function t(f: () => unknown): string {
  try { const v = f(); return typeof v + ":" + (Object.is(v, -0) ? "-0" : String(v)); } catch (e) { return "throws " + (e as Error).name + ": " + (e as Error).message; }
}
export function probe(): string {
  const pairs: [unknown, unknown][] = [
    [5n, 2n], ["3", 1n], [1n, "3"], [-0, 0], [0, -0], [-0, -0], [2 ** 53, -1], [0.5, -0.5], [1e21, 1],
    ["0x10", "1e1"], [" 7 ", "\n"], [[2], [1]], [null, undefined], [true, false],
    [{ valueOf: () => 9 }, { toString: () => "4" }], [Number.NaN, Number.POSITIVE_INFINITY],
  ];
  const out: string[] = [];
  for (const [a, b] of pairs) out.push(t(() => sub(a, b)) + " | " + t(() => dec(a, b)));
  const m = new Map<string, unknown>([["k", "8"]]);
  out.push(t(() => sub(m.get("k"), 3)) + " | " + t(() => sub(3, m.get("none"))));
  return out.join("\n");
}

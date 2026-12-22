// J105-OPR: binary - and -= on values not proven numbers (known item); ** on variables.
function t(f: () => unknown): string {
  try { const v = f(); return typeof v + ":" + String(v); } catch (e) { return "throws " + (e as Error).name + ": " + (e as Error).message; }
}
function dec(c: any): any { c -= 1; return c; }
function pw(c: any): any { c **= 2; return c; }
export function probe(): string {
  const out: string[] = [];
  const vals: unknown[] = ["12", true, false, null, undefined, [5], [], {}, "", " 3 ", 4, 1n, new Set([1, 2])];
  for (const v of vals) {
    const a: any = v;
    const s2: any = new Set([1]);
    out.push([t(() => a - 1), t(() => 1 - a), t(() => dec(a)), t(() => a - s2), t(() => pw(a))].join(" | "));
  }
  return out.join("\n");
}

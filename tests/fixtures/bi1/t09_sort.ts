// J105-BIX (M2): a sort comparator's answer is read with ToNumber (SortCompare), so a BigInt is
// V8's TypeError, a numeric string orders, NaN and a non-numeric string are 0.
function show(v: unknown): string {
  if (typeof v === "bigint") return String(v) + "n";
  if (typeof v === "string") return JSON.stringify(v);
  return String(v);
}
function t(f: () => unknown): string {
  try { return show(f()); } catch (e) { const x = e as Error; return x.name + ": " + x.message; }
}
function box(n: any): any { return { valueOf() { return n; } }; }
export function probe(): string {
  const out: string[] = [];
  out.push(t(() => [3n, 1n, 2n].sort((x: any, y: any) => x - y).join(",")));
  out.push(t(() => [3n, 1n, 2n].sort((x: any, y: any) => (x < y ? -1n : 1n)).join(",")));
  out.push(t(() => [3, 1, 2].sort((x: any, y: any) => String(x - y) as any).join(",")));
  out.push(t(() => [3, 1, 2].sort((x: any, y: any) => (x > y) as any).join(",")));
  out.push(t(() => [3, 1, 2].sort((x: any, y: any) => "x" as any).join(",")));
  out.push(t(() => [3, 1, 2].sort((x: any, y: any) => box(x - y)).join(",")));
  out.push(t(() => [3n, 1n, 2n].sort((x: any, y: any) => Number(x - y)).join(",")));
  return out.join("\n");
}

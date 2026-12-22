// J105-BIX (m2): ToBigInt of a Symbol is V8's TypeError with the Symbol's text.
function show(v: unknown): string {
  if (typeof v === "bigint") return String(v) + "n";
  if (typeof v === "string") return JSON.stringify(v);
  return String(v);
}
function t(f: () => unknown): string {
  try { return show(f()); } catch (e) { const x = e as Error; return x.name + ": " + x.message; }
}
export function probe(): string {
  const out: string[] = [];
  out.push(t(() => BigInt.asIntN(8, Symbol("x") as any)));
  out.push(t(() => BigInt.asUintN(8, Symbol() as any)));
  out.push(t(() => BigInt(Symbol("y") as any)));
  return out.join("\n");
}

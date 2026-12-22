// J105-BI1: DataView's BigInt64 / BigUint64 getters and setters.
function show(v: unknown): string {
  if (typeof v === "bigint") return String(v) + "n";
  if (typeof v === "string") return JSON.stringify(v);
  return String(v);
}
function t(f: () => unknown): string {
  try { return show(f()); } catch (e) { const x = e as Error; return x.name + ": " + x.message; }
}
function pow(base: bigint, n: number): bigint {
  let v = 1n;
  for (let i = 0; i < n; i++) { v = v * base; }
  return v;
}
export function probe(): string {
  const out: string[] = [];
  const d = new DataView(new ArrayBuffer(16));
  d.setBigUint64(0, -1n);
  out.push(t(() => d.getBigUint64(0)));
  out.push(t(() => d.getBigInt64(0)));
  d.setBigInt64(0, pow(2n, 63));
  out.push(t(() => d.getBigInt64(0)));
  d.setBigInt64(8, 258n, true);
  out.push(t(() => d.getUint8(8) * 1000 + d.getUint8(9)));
  out.push(t(() => d.getBigUint64(8, true)));
  out.push(t(() => d.setBigInt64(0, 1 as any)));
  out.push(t(() => d.getBigInt64(9)));
  d.setBigInt64(0, "12" as any);
  out.push(t(() => d.getBigInt64(0)));
  d.setUint32(0, 1);
  out.push(t(() => d.getBigUint64(0)));
  return out.join("\n");
}

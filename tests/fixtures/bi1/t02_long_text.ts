// J105-BI1: BigInts and strings past Python's 4,300-digit int/str conversion limit.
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
  const big = pow(10n, 4400);
  out.push(t(() => String(big).length));
  out.push(t(() => `${big}`.length));
  out.push(t(() => ("" + big).length));
  out.push(t(() => big.toString().length));
  out.push(t(() => String(-big).slice(0, 4)));
  out.push(t(() => String(big + 7n).slice(-3)));
  out.push(t(() => [big].join(",").length));
  out.push(t(() => BigInt("1".repeat(5000)) % 7n));
  out.push(t(() => BigInt("-" + "9".repeat(4500)) < -(pow(10n, 4499))));
  out.push(t(() => BigInt(" " + "3".repeat(4301) + " ") % 1000n));
  out.push(t(() => Number(BigInt("1".repeat(5000)))));
  out.push(t(() => (pow(10n, 5000)).toString(16).length));
  out.push(t(() => (pow(2n, 70)).toString(36)));
  out.push(t(() => (-(pow(2n, 70))).toString(7)));
  return out.join("\n");
}

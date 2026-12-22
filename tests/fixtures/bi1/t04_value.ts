// J105-BI1: the BigInt global read as a value, BigInt.prototype, asIntN / asUintN.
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
  out.push(t(() => typeof BigInt));
  const intrinsic = typeof BigInt === "undefined" ? undefined : BigInt;
  out.push(t(() => typeof intrinsic));
  const bigIntValueOf = typeof BigInt === "function" ? BigInt.prototype.valueOf : null;
  out.push(t(() => typeof bigIntValueOf));
  const B = BigInt;
  out.push(t(() => B === BigInt));
  out.push(t(() => B(12)));
  out.push(t(() => B("0x1f")));
  out.push(t(() => B(1.5)));
  out.push(t(() => B.name + " " + B.length));
  out.push(t(() => typeof BigInt.prototype));
  out.push(t(() => BigInt.prototype.constructor === BigInt));
  out.push(t(() => (5n).constructor === BigInt));
  out.push(t(() => String(BigInt)));
  out.push(t(() => JSON.stringify({ f: BigInt })));
  const v = BigInt.prototype.valueOf;
  out.push(t(() => v()));
  out.push(t(() => B.asUintN(4, 31n)));
  out.push(t(() => BigInt.asIntN(8, 255n)));
  out.push(t(() => BigInt.asUintN(8, -1n)));
  out.push(t(() => BigInt.asIntN(64, 2n ** 63n)));
  out.push(t(() => BigInt.asUintN(64, 2n ** 64n + 5n)));
  out.push(t(() => BigInt.asIntN(0, -5n)));
  out.push(t(() => BigInt.asIntN(1, 1n)));
  out.push(t(() => BigInt.asIntN(-1, 5n)));
  out.push(t(() => BigInt.asIntN(2 ** 53, 1n)));
  out.push(t(() => BigInt.asIntN(8.7, 255n)));
  out.push(t(() => BigInt.asIntN(8, 5 as any)));
  out.push(t(() => BigInt.asIntN(8, "x" as any)));
  out.push(t(() => BigInt.asUintN(8, "255" as any)));
  out.push(t(() => BigInt.asUintN(8, undefined as any)));
  out.push(t(() => BigInt.asUintN(2 ** 31, -1n)));
  return out.join("\n");
}

// J105-BIX (M3): huge BigInts in time near Node's: power-of-two radix text, decimal text past a
// million bits, a radix-36 text, and an exponent whose answer is past V8's maximum (its RangeError
// before any work).
function show(v: unknown): string {
  if (typeof v === "bigint") return String(v) + "n";
  if (typeof v === "string") return JSON.stringify(v);
  return String(v);
}
function t(f: () => unknown): string {
  try { return show(f()); } catch (e) { const x = e as Error; return x.name + ": " + x.message; }
}
function lead(s: string): string { return s.length + ":" + s.slice(0, 12) + ".." + s.slice(-12); }
export function probe(): string {
  const big = 2n ** 1000000n;
  const ten = 10n ** 300000n;
  const out: string[] = [];
  out.push(t(() => lead(big.toString(16))));
  out.push(t(() => lead((big - 1n).toString(2))));
  out.push(t(() => lead((big / 3n).toString(4))));
  out.push(t(() => lead((-big / 7n).toString(8))));
  out.push(t(() => lead((big / 5n).toString(32))));
  out.push(t(() => lead(String(ten + 12345n))));
  out.push(t(() => lead(String(-(big / 3n)))));
  out.push(t(() => lead((7n ** 30000n).toString(36))));
  out.push(t(() => lead((-(7n ** 30000n)).toString(3))));
  out.push(t(() => 3n ** 678000000n));
  out.push(t(() => (-3n) ** 678000001n));
  out.push(t(() => lead(String(2n ** 3000000n % (10n ** 50n)))));
  out.push(t(() => String(1n ** 1000000000000n) + "," + String((-1n) ** 1000000000001n) + "," + String(0n ** 1000000000000n)));
  out.push(t(() => lead(String(BigInt("9".repeat(100000)) + 1n))));
  return out.join("\n");
}

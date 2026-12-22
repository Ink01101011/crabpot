// J105-BI1: `**` with an operand proven a BigInt (`_js_pow`'s BigInt branch).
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
  out.push(t(() => 2n ** 100n));
  out.push(t(() => (-2n) ** 63n));
  out.push(t(() => (-1n) ** 3n));
  out.push(t(() => 0n ** 0n));
  out.push(t(() => 2n ** -1n));
  out.push(t(() => 2n ** 1073741824n));
  const a: any = 2;
  out.push(t(() => a ** 3n));
  out.push(t(() => 3n ** a));
  const p = 2n ** 3n;
  out.push(t(() => p + 1n));
  let q = 3n;
  q = q ** 2n;
  out.push(t(() => q * 2n));
  out.push(t(() => 10n ** 20n / 3n));
  out.push(t(() => Number(2n ** 64n)));
  out.push(t(() => Number(2n ** 53n + 1n)));
  out.push(t(() => Number(-(2n ** 1024n))));
  out.push(t(() => Number(2n ** 1024n - 2n ** 970n)));
  out.push(t(() => Number(2n ** 1024n - 2n ** 971n)));
  return out.join("\n");
}

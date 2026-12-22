// J105-BI1: a BigInt compared with a string (StringToBigInt, undefined where it is none) and a number.
function show(v: unknown): string {
  if (typeof v === "bigint") return String(v) + "n";
  if (typeof v === "string") return JSON.stringify(v);
  return String(v);
}
function t(f: () => unknown): string {
  try { return show(f()); } catch (e) { const x = e as Error; return x.name + ": " + x.message; }
}
function lt(a: any, b: any): unknown { return a < b; }
function ge(a: any, b: any): unknown { return a >= b; }
function gt(a: any, b: any): unknown { return a > b; }
function le(a: any, b: any): unknown { return a <= b; }
function pow(base: bigint, n: number): bigint {
  let v = 1n;
  for (let i = 0; i < n; i++) { v = v * base; }
  return v;
}
export function probe(): string {
  const out: string[] = [];
  out.push(t(() => lt(1n, "2")));
  out.push(t(() => lt("10", 9n)));
  out.push(t(() => ge("10", 9n)));
  out.push(t(() => gt(2n, "x")));
  out.push(t(() => le(2n, "x")));
  out.push(t(() => lt(1n, " 0x10 ")));
  out.push(t(() => lt(-1n, "")));
  out.push(t(() => gt(1n, "1.5")));
  out.push(t(() => le(1n, "1e3")));
  out.push(t(() => lt(5n, "-0b1")));
  out.push(t(() => lt(pow(10n, 4400), "1" + "0".repeat(4399) + "1")));
  out.push(t(() => gt(pow(10n, 4400), "9".repeat(4400))));
  out.push(t(() => lt(1n, 1.5)));
  out.push(t(() => gt(pow(2n, 64), 18446744073709552000)));
  out.push(t(() => lt(1n, NaN)));
  out.push(t(() => lt(-1n, -Infinity)));
  return out.join("\n");
}

// J105-BIX (B1): a BigInt compared with an object whose primitive is a string. V8 v26.13.0 reads
// that string with ToNumber (not StringToBigInt) when the object is the source RIGHT operand of
// < <= > >= and the left primitive is a BigInt; every other placement follows the spec.
function show(v: unknown): string {
  if (typeof v === "bigint") return String(v) + "n";
  if (typeof v === "string") return JSON.stringify(v);
  return String(v);
}
function t(f: () => unknown): string {
  try { return show(f()); } catch (e) { const x = e as Error; return x.name + ": " + x.message; }
}
function o(s: any): any { return { valueOf() { return s; } }; }
function lt(a: any, b: any): unknown { return a < b; }
function le(a: any, b: any): unknown { return a <= b; }
function gt(a: any, b: any): unknown { return a > b; }
function ge(a: any, b: any): unknown { return a >= b; }
function eq(a: any, b: any): unknown { return a == b; }
function pow(base: bigint, n: number): bigint {
  let v = 1n;
  for (let i = 0; i < n; i++) { v = v * base; }
  return v;
}
export function probe(): string {
  const out: string[] = [];
  out.push(t(() => lt(1n, ["1.5"])));
  out.push(t(() => lt(1n, "1.5")));
  out.push(t(() => lt(1n, ["1e1"])));
  out.push(t(() => le(1n, o("1.5"))));
  out.push(t(() => le(2n, ["1.5"])));
  out.push(t(() => gt(1n, o("0.5"))));
  out.push(t(() => gt(2n, ["1.5"])));
  out.push(t(() => ge(1n, o("1.5"))));
  out.push(t(() => ge(1n, ["0.5"])));
  out.push(t(() => lt(1n, o("x"))));
  out.push(t(() => ge(1n, o("x"))));
  out.push(t(() => lt(1n, o(""))));
  out.push(t(() => lt(1n, o(" 2 "))));
  out.push(t(() => lt(15n, o("0x10"))));
  out.push(t(() => lt(1n, o("-0x5"))));
  out.push(t(() => lt(1n, o("Infinity"))));
  out.push(t(() => gt(1n, o("-Infinity"))));
  out.push(t(() => lt(1n, "Infinity")));
  out.push(t(() => lt(pow(10n, 30), o("1e30"))));
  out.push(t(() => gt(pow(10n, 30), o("1e30"))));
  out.push(t(() => lt(9007199254740993n, ["9007199254740993"])));
  out.push(t(() => lt(o(1n), o("1.5"))));
  out.push(t(() => gt(o(2n), o("1.5"))));
  out.push(t(() => lt(o("1.5"), 2n)));
  out.push(t(() => lt(o("1.5"), o(2n))));
  out.push(t(() => gt(["1.5"], 1n)));
  out.push(t(() => ge(["1.5"], 1n)));
  out.push(t(() => lt(["0.5"], 1n)));
  out.push(t(() => eq(1n, ["1.0"])));
  out.push(t(() => eq(1n, o("1"))));
  out.push(t(() => lt(1n, o(2))));
  out.push(t(() => lt(1n, o(2n))));
  return out.join("\n");
}

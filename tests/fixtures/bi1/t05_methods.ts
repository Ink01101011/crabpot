// J105-BI1: valueOf, toLocaleString, JSON.stringify, ~ and the bitwise operators through ToNumeric.
function show(v: unknown): string {
  if (typeof v === "bigint") return String(v) + "n";
  if (typeof v === "string") return JSON.stringify(v);
  return String(v);
}
function t(f: () => unknown): string {
  try { return show(f()); } catch (e) { const x = e as Error; return x.name + ": " + x.message; }
}
function vo(a: any): unknown { return a.valueOf(); }
function tl(a: any): unknown { return a.toLocaleString(); }
function inv(a: any): unknown { return ~a; }
function pow(base: bigint, n: number): bigint {
  let v = 1n;
  for (let i = 0; i < n; i++) { v = v * base; }
  return v;
}
export function probe(): string {
  const out: string[] = [];
  out.push(t(() => (5n).valueOf()));
  out.push(t(() => vo(-3n)));
  out.push(t(() => (1234567n).toLocaleString()));
  out.push(t(() => (-1000n).toLocaleString()));
  out.push(t(() => (999n).toLocaleString()));
  out.push(t(() => (0n).toLocaleString()));
  out.push(t(() => (pow(10n, 30)).toLocaleString("en-US")));
  out.push(t(() => tl(98765n)));
  out.push(t(() => JSON.stringify({ a: 1n })));
  out.push(t(() => JSON.stringify([1n])));
  out.push(t(() => JSON.stringify(1n)));
  out.push(t(() => inv(3n)));
  out.push(t(() => inv("7")));
  const o: any = { valueOf() { return 6n; } };
  out.push(t(() => o & 3n));
  out.push(t(() => ~o));
  out.push(t(() => o & 3));
  out.push(t(() => o << 2n));
  out.push(t(() => o >> 1n));
  let n = 0;
  const p: any = { valueOf() { n++; return 2n; } };
  out.push(t(() => String(p | 1n) + " " + n));
  const q: any = { valueOf() { return 6; } };
  out.push(t(() => q & 3));
  out.push(t(() => q ^ 5));
  return out.join("\n");
}

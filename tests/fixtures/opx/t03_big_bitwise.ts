// J105-OPX M3: bitwise compound operators and ++ / -- on an unproven BigInt.
function show(f: () => any): string {
  try { const r = f(); return String(r) + " " + typeof r; } catch (e) { return (e as Error).name + ": " + (e as Error).message; }
}
function band(a: any, b: any): any { a &= b; return a; }
function bor(a: any, b: any): any { a |= b; return a; }
function bxor(a: any, b: any): any { a ^= b; return a; }
function shl(a: any, b: any): any { a <<= b; return a; }
function sar(a: any, b: any): any { a >>= b; return a; }
function ushr(a: any, b: any): any { a >>>= b; return a; }
function vband(a: any, b: any): any { return (a &= b); }
function vshl(a: any, b: any): any { return (a <<= b); }
function eand(a: any, b: any): any { return a & b; }
function eor(a: any, b: any): any { return a | b; }
function exor(a: any, b: any): any { return a ^ b; }
function eshl(a: any, b: any): any { return a << b; }
function esar(a: any, b: any): any { return a >> b; }
function eushr(a: any, b: any): any { return a >>> b; }
export function probe(): string {
  const out: string[] = [];
  out.push("and " + show(() => band(6n, 3n)) + " | " + show(() => band(-6n, 3n)) + " | " + show(() => band(6n, 3)) + " | " + show(() => band(6, 3n)));
  out.push("or " + show(() => bor(6n, 3n)) + " | " + show(() => bor(-8n, 1n)) + " | " + show(() => bor(6n, "3")));
  out.push("xor " + show(() => bxor(6n, 3n)) + " | " + show(() => bxor(-1n, 5n)) + " | " + show(() => bxor(6n, true)));
  out.push("shl " + show(() => shl(7n, 2n)) + " | " + show(() => shl(7n, -1n)) + " | " + show(() => shl(7n, 2)) + " | " + show(() => shl(7, 2n)));
  out.push("sar " + show(() => sar(-7n, 1n)) + " | " + show(() => sar(7n, 70n)) + " | " + show(() => sar(-7n, 70n)) + " | " + show(() => sar(7n, 1)));
  out.push("ushr " + show(() => ushr(7n, 1n)) + " | " + show(() => ushr(7n, 1)) + " | " + show(() => ushr(7, 1n)));
  out.push("value " + show(() => vband(6n, 3n)) + " | " + show(() => vshl(1n, 4n)) + " | " + show(() => vband(6n, 3)));
  out.push("expr " + show(() => eand(12n, 10n)) + " | " + show(() => eor(12n, 10n)) + " | " + show(() => exor(12n, 10n)) + " | " + show(() => eshl(3n, 3n)) + " | " + show(() => esar(-9n, 1n)) + " | " + show(() => eushr(9n, 1n)));
  out.push("exprmix " + show(() => eand(12n, 10)) + " | " + show(() => eshl(3, 3n)) + " | " + show(() => eushr(9n, 1)));
  out.push("numbers " + show(() => band(6, 3)) + " | " + show(() => bor(2 ** 32 + 5, 0)) + " | " + show(() => shl(1, 33)) + " | " + show(() => ushr(-1, 0)) + " | " + show(() => bxor("7", null)));
  const o: any = { v: 6n };
  o.v &= 3n;
  out.push("member " + String(o.v));
  o.v |= 8n; o.v ^= 1n; o.v <<= 2n; o.v >>= 1n;
  out.push("member2 " + String(o.v) + " " + typeof o.v);
  out.push("memberushr " + show(() => { o.v >>>= 1n; return o.v; }));
  const xs: any = [5n, 7n];
  xs[1] &= 3n;
  out.push("elem " + String(xs[1]) + " " + typeof xs[1]);
  out.push("elemval " + show(() => (xs[0] <<= 2n)));
  // ++ / --
  let a: any = 1n;
  a++;
  out.push("inc " + String(a) + " " + typeof a);
  a--; a--;
  out.push("dec " + String(a) + " " + typeof a);
  let b: any = 5n;
  const r1 = b++;
  const r2 = ++b;
  const r3 = b--;
  const r4 = --b;
  out.push("val " + [r1, r2, r3, r4, b].map((x) => String(x) + typeof x).join(","));
  const p: any = { v: 5n };
  p.v++; ++p.v; p.v--;
  out.push("pmember " + String(p.v) + " " + typeof p.v);
  const pv = p.v++;
  const pw = --p.v;
  out.push("pmemberval " + String(pv) + " " + String(pw) + " " + String(p.v));
  const ys: any = [1n, 2n];
  ys[0]++; --ys[1];
  out.push("pelem " + String(ys[0]) + " " + String(ys[1]) + " " + typeof ys[1]);
  const n: any = "5";
  let c: any = n;
  c++;
  out.push("str " + String(c) + " " + typeof c);
  let d: any = null;
  d--;
  out.push("null " + String(d));
  return out.join("\n");
}

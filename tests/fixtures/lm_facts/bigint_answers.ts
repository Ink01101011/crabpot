// J105-LM8 (bigint_answers): `a - b`, `a & b`, ... of two values that may be BigInts is one where both are; the row
// says `any`. Each answer is used (truthiness, `==`): printing it hid the claim (J105-LMR4 B1).
const S = (v: any): string => JSON.stringify(v, (_k, x) => (typeof x === 'bigint' ? x + 'n' : x === undefined ? 'U' : typeof x === 'number' && !Number.isFinite(x) ? String(x) : Object.is(x, -0) ? '-0' : x));
const T = (f: () => any): string => { try { return S(f()); } catch (e: any) { return e.name; } };
function o0(a: any, b: any): any { const d = a - b; let e = a; e -= b; const g = (a - b) - (b - a); return [d ? 1 : 0, !d, d == 0, d == 2, a - b ? 1 : 0, !(a - b), e ? 1 : 0, g ? 1 : 0, T(() => (a - 1 ? 1 : 0))]; }
function o1(a: any, b: any): any { const d = a & b; let e = a; e &= b; const g = (a & b) - (b & a); return [d ? 1 : 0, !d, d == 0, d == 2, a & b ? 1 : 0, !(a & b), e ? 1 : 0, g ? 1 : 0, T(() => (a & 1 ? 1 : 0))]; }
function o2(a: any, b: any): any { const d = a | b; let e = a; e |= b; const g = (a | b) - (b | a); return [d ? 1 : 0, !d, d == 0, d == 2, a | b ? 1 : 0, !(a | b), e ? 1 : 0, g ? 1 : 0, T(() => (a | 1 ? 1 : 0))]; }
function o3(a: any, b: any): any { const d = a ^ b; let e = a; e ^= b; const g = (a ^ b) - (b ^ a); return [d ? 1 : 0, !d, d == 0, d == 2, a ^ b ? 1 : 0, !(a ^ b), e ? 1 : 0, g ? 1 : 0, T(() => (a ^ 1 ? 1 : 0))]; }
function o4(a: any, b: any): any { const d = a << b; let e = a; e <<= b; const g = (a << b) - (b << a); return [d ? 1 : 0, !d, d == 0, d == 2, a << b ? 1 : 0, !(a << b), e ? 1 : 0, g ? 1 : 0, T(() => (a << 1 ? 1 : 0))]; }
function o5(a: any, b: any): any { const d = a >> b; let e = a; e >>= b; const g = (a >> b) - (b >> a); return [d ? 1 : 0, !d, d == 0, d == 2, a >> b ? 1 : 0, !(a >> b), e ? 1 : 0, g ? 1 : 0, T(() => (a >> 1 ? 1 : 0))]; }
function o6(a: any, b: any): any { const d = a >>> b; let e = a; e >>>= b; const g = (a >>> b) - (b >>> a); return [d ? 1 : 0, !d, d == 0, d == 2, a >>> b ? 1 : 0, !(a >>> b), e ? 1 : 0, g ? 1 : 0, T(() => (a >>> 1 ? 1 : 0))]; }
function o7(a: any, b: any): any { const d = a * b; let e = a; e *= b; const g = (a * b) - (b * a); return [d ? 1 : 0, !d, d == 0, d == 2, a * b ? 1 : 0, !(a * b), e ? 1 : 0, g ? 1 : 0, T(() => (a * 1 ? 1 : 0))]; }
function o8(a: any, b: any): any { const d = a % b; let e = a; e %= b; const g = (a % b) - (b % a); return [d ? 1 : 0, !d, d == 0, d == 2, a % b ? 1 : 0, !(a % b), e ? 1 : 0, g ? 1 : 0, T(() => (a % 1 ? 1 : 0))]; }
function u(a: any): any { const d = ~a; return [d ? 1 : 0, !d, d == -1, d == 0, typeof d, d === -1n, ~a == -6, ~~a == 5, -a == -5, !(-a), -(-a) ? 1 : 0]; }
function count(i: bigint): any { let n = 0; while (true) { const left = i - 1n; n += 1; if (!left || n > 50) break; i = left; } return n; }
function bits(x: any): any { let n = 0; while (x) { n += Number(x & 1n); x = x >> 1n; if (n > 99) return 'forever'; } return n; }
function gcd(a: any, b: any): any { let k = 0; while (b) { const t = a % b; a = b; b = t; if (++k > 99) return 'forever'; } return a; }
function diff(a: any, b: any): any { let k = 0; while (a - b) { a = a - (a > b ? b - b + (a - b) : a); if (++k > 9) return 'forever'; } return k; }
function dec(x: any): any { let k = 0; while (x) { x--; if (++k > 99) return 'forever'; } return k; }
export function probe(): string {
  const pairs: any[] = [[5n, 5n], [5n, 3n], [0n, 1n], [5, 5], [5, 3], [5n, 3], ['7', '7'], ['7', 2n], [null, 1], [[5n], 5], [true, 1n], [NaN, 1]];
  const told: string[] = [];
  for (const [a, b] of pairs) {
    told.push([T(() => o0(a, b)), T(() => o1(a, b)), T(() => o2(a, b)), T(() => o3(a, b)), T(() => o4(a, b)), T(() => o5(a, b)), T(() => o6(a, b)), T(() => o7(a, b)), T(() => o8(a, b))].join(' '));
    told.push(T(() => u(a)));
  }
  told.push(S([count(5n), bits(255n), gcd(48n, 18n), diff(9n, 4n), dec(7n)]));
  return told.join('\n');
}

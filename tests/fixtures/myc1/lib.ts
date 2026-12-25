export function two(a: any, b: any): string { return String(a) + '|' + String(b); }
export function def(a: number, b: number = 5): number { return a + b; }
export function rest(a: any, ...more: any[]): string { return String(a) + ':' + more.length; }
export function who(this: any, a: any): string { return String(this && this.tag) + '/' + String(a); }
export const arrow = (a: any, b: any): string => String(a) + '~' + String(b);
export function Point(this: any, x: number, y: number) { this.x = x; this.y = y; }
Point.prototype.sum = function (this: any) { return this.x + this.y; };
export async function later(a: any, b: any): Promise<string> { await null; return String(a) + '&' + String(b); }
export function* gen(a: number) { yield a; yield a + 1; }
export function outer(k: string) {
  function inner(a: any, b: any) { return k + String(a) + String(b); }
  const lam = (a: any) => k + String(a);
  const blk = (a: any, b: any) => { const z = String(a); return k + z + String(b); };
  const fe = function (this: any, a: any) { return k + String(this && this.tag) + String(a); };
  return { inner, lam, blk, fe };
}
export function counter(this: any) { this.n = (this.n || 0) + 1; return this.n; }
export function defaults(a: any, b: any = 'B', ...c: any[]): string { return a + b + c.length; }
export function Tagged(this: any, t: string) { if (!new.target) return 'no new'; this.t = t; }
export function twice(flag: boolean) {
  if (flag) { const pick = (a: any) => 'one' + a; return pick; }
  const pock = (a: any, b: any) => 'two' + a + b; return pock;
}
export function pair(k: number) { return [(a: number) => a + k, (a: number, b: number) => a * b + k, (...r: number[]) => r.length + k]; }
export function make(k: string) { const f = function (this: any, x: any) { return k + String(this === undefined ? 'U' : this.tag) + x; }; return f; }
export const bag: any = { tag: 'bag', m(x: any, y: any) { return this.tag + String(x) + String(y); }, a: (x: any, y: any) => String(x) + String(y) };
export async function nothing(a: any) { return a === undefined ? 'undef' : 'got ' + a; }

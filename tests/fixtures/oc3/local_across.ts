import { run, sl, inl, th, has, st, push, tst, every } from './local_across_lib.ts';
const er = (f: any) => { try { return f(); } catch (e: any) { return e.name + ':' + e.message; } };
export function probe(): string {
  class R { n: number; constructor(n: number) { this.n = n; } find(v: any) { return ['f', this.n, v]; } slice(a: any) { return ['s', a]; } map(f: any) { return f(this.n); } some(f: any, t: any) { return [typeof f, t]; } indexOf(x: any) { return x === 'b' ? 3 : -1; } startsWith(a: any) { return ['sw', a]; } push(v: any) { this.n += v; return this.n; } test(x: any) { return x + '!'; } every(f: any) { return 'ev'; } }
  const a = new R(1), b = new R(2); const xs: any = [1, 2];
  return JSON.stringify([run(a, 5), run(b, 'q'), run(xs, (x: any) => x === 2), sl(a), sl('abc'), sl(xs), inl(a), inl(xs), th(a, 1, 2), th(xs, function (this: any, x: any) { return x === this.k; }, { k: 2 }), has(b), has('abc'), has(xs), st(a), st('abc'), push(a, 4), push(xs, 9), a.n, xs, tst(a), tst(/x/), every(xs, (x: any) => x > 0), er(() => run(undefined, 1))]);
}

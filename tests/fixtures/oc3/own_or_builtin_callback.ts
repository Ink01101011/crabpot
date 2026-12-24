const log: any[] = [];
const kept: any[] = [];
const o: any = { v: 3, some(f: any): any { kept.push(f); return this.v; }, map(f: any): any { return ['own', f(1, 2, 3), f()]; }, every: (f: any) => f(4) };
const er = (f: any) => { try { return f(); } catch (e: any) { return e.name + ':' + e.message; } };
function s(v: any, k: any): any { return v.some((x: any) => x === k); }
function m(v: any, k: any): any { return v.map((x: any) => x + k); }
function e(v: any): any { return v.every((x: any) => x); }
function fi(v: any, k: any): any { return v.filter((x: any) => x > k); }
function lp(v: any): any { const out: any[] = []; for (let i = 0; i < 3; i++) { const j = i * 2; out.push(v.some((x: any) => x === i + j)); } return out; }
function wh(v: any): any { let i = 0; const out: any[] = []; while (i < 3) { out.push(v.some((x: any) => x === i)); i++; } return out; }
function of(v: any): any { const out: any[] = []; for (const q of [1, 2]) { out.push(v.map((x: any) => [x, q])); } return out; }
function ifs(v: any): any { if (v.some((x: any) => x === 2) && !v.every((x: any) => x > 1)) return 'yes'; return 'no'; }
function under(_: any): any { return _.some((x: any) => x === 1); }
function outer(v: any): any { return v.map((x: any) => x) .length; }
function nest(v: any): any { return [1, 2].map((q) => v.some((x: any) => x === q)); }
function ctch(v: any): any { for (const z of [1, 2]) { try { throw z; } catch (err) { v.some((x: any) => x === err); } } return 1; }
export function probe(): string {
  const r: any[] = [s([1, 2], 2), s([1], 2), s(o, 2), m([1, 2], 1), m(o, 1), e([1, 0]), e([]), e(o), fi([1, 5], 2), lp([0, 3]), lp(o), wh([1]), wh(o), of([1]), of(o), ifs([1, 2]), ifs([3]), under([1]), under(o), outer([1, 2]), nest([2]), nest(o), ctch([1]), ctch(o), er(() => s(undefined, 1)), er(() => s(null, 1))];
  r.push(kept.map((f) => [f(0), f(1), f(2), f(3), f(6), f()]));
  return JSON.stringify(r);
}

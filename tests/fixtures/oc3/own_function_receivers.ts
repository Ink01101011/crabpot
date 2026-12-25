export const re = { test: (s: any) => s === 'x', exec: (s: any) => ['e', s], match: 5 };
const str: any = { slice(a: any, b: any) { return ['sl', a, b]; }, trim: () => 't', replace: (a: any, b: any) => [a, b], startsWith: (a: any) => ['sw', a], valueOf: () => 9 };
export function t(o: any, x: any) { return o.test(x); } export function sl(o: any) { return o.slice(1, 2); } export function sw(o: any) { return o.startsWith('a'); } export function vo(o: any) { return o.valueOf(); }
export function rep(o: any) { return o.replace('a', 'b'); } export function each(o: any, f: any) { return o.map(f); } export function each2(o: any, f: any, q: any) { return o.map(f, q); } export function tr(o: any) { return o.trim(); } export function srt(o: any, f?: any) { return o.sort(f); }
const er = (f: any) => { try { return f(); } catch (e: any) { return e.name + ':' + e.message; } };
const mk = (log: any[], v: any) => { log.push('r'); return v; };
class I { map(x: any) { return ['I', x]; } sort = (x: any) => ['srt', x]; }
export function probe(): string {
  const log: any[] = []; const m: any = { map: (...a: any[]) => a.length, k: 1 }; const late: any = {}; late.test = (x: any) => ['late', x];
  const rows: any[] = [m, [1, 2]]; const loop = rows.map((r: any) => each(r, (x: any) => x + 1));
  return JSON.stringify([t(re, 'x'), t(/x/, 'x'), t(re, 'y') ? 1 : 2, t(late, 1), sl(str), sl('abcd'), sl([1, 2, 3]), sw(str), sw('abc'), vo(str), vo(5), rep(str), rep('abc'), tr(str), tr(' q '), loop,
    each(new I(), 3), each(m, 'z'), each2(m, 1, 2), each2([1], function (this: any, x: any) { return [this.k, x]; }, { k: 5 }), each2(m, (x: any) => x, 3), srt({ sort: (f: any) => ['s', f] }, 4), srt([2, 1]), srt(new I(), 5), re.exec('q'),
    mk(log, re).test((log.push('a'), 'x')), log, t({ test: (s: any) => s }, null), er(() => t(undefined, 1)), er(() => t(null, mk(log, 1))), re.test('x') && !re.test('z'), [re, /z/].map((r: any) => r.test('z')), er(() => t(m, 1))]);
}

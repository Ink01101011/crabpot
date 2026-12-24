class K { static seek(x: any) { return ['s', x]; } static map: any = (x: any) => ['f', x]; find(x: any) { return x; } map(x: any) { return x; } sort(x: any) { return x; } }
const t = (f: any) => { try { return f(); } catch (e: any) { return e.name; } };
export function g(r: any, id: any) { return r.find(id); } export function s(r: any, c: any) { return r.sort(c); }
const mk = (r: any, log: any[]) => { log.push('r'); return r; };
export function probe(): string {
  const log: any[] = []; const k = new K(); const long = { aaaaaaaaaaaaaaaaaaaa: 1, bbbbbbbbbbbbbbbbbbbbbbbbbbb: 2, ccccccccccccccccccccccccc: 3 };
  const a = mk(k, log).find((log.push('a'), 5)); const nested = k.find(k.find(k.find(k.find(k.find({ aaaaaaaaaaaaaaa: 1, bbbbbbbbbbbbbbbbbb: 2 })))));
  const inl = [k, k].map((r: any) => mk(r, log).find('q')); const flt = [k].filter((r: any) => mk(r, log).find(1) === 1).length;
  return JSON.stringify([K.seek(1), K.map(2), a, nested, k.find(long) === long, inl, flt, log, s(k, undefined) === undefined, s([2, 1], undefined), s([1, 2], (x: any, y: any) => y - x), log.length,
    k.find(null), k.find(undefined) === undefined, [[3, 4], k].map((r: any) => g(r, (x: any) => x > 3)).length, k.map(k), k.find([1])[0], k.find(-1), k.find(!0), k.find(1 + 1), k.find(k), k.find(new K()), g({ find(q: any) { return q; } }, 'own'), k.find(K) === K]);
}

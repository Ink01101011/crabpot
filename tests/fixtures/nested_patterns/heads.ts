// heads
function heads() {
  const out: any[] = []; let a: any, b: any, c: any, r: any; const o: any = {}; const xs: any[] = [];
  for ([a, { b }] of [[1, { b: 2 }], [3, { b: 4 }]] as any[]) out.push(a, b);
  for ({ a, b: c = a, ...r } of [{ a: 1 }, { a: 2, b: 3, z: 9 }] as any[]) { if (a === 5) continue; out.push(a, c, r); }
  for ([o.x, , xs[0] = 7, ...r] of [[1, 2, 3, 4], [5]] as any[]) out.push(o.x, xs[0], r);
  for ({ ['a' + 1]: o['k'], q: [a = 'd'] = [] } of [{ a1: 1 }, { a1: 2, q: ['Q'] }] as any[]) { out.push(o.k, a); if (o.k === 2) break; }
  out.push(a, b, c); for ([a] of ['xy', 'zw'] as any[]) out.push(a); for ([a, b] of new Map([['k', 1]])) out.push(a + b); for ({} of [1]) out.push('e'); for ([] of [[1]]) out.push('f');
  return JSON.stringify(out);
}

// nullish
const t = (f: any) => { try { return JSON.stringify(f()); } catch (e: any) { return e.name + ': ' + e.message; } };
function nullish() {
  const out: any[] = []; let a: any, b: any;
  for (const v of [null, undefined, {}, { a: null }, 5, [null], [undefined], [{}]] as any[]) out.push(
    t(() => { for ({ a } of [v]) return a; }), t(() => { for ([a] of [v]) return a; }), t(() => { for ({ a: { b } } of [v]) return b; }), t(() => { for ([{ b }] of [v]) return b; }), t(() => { for ({ a: [b] } of [v]) return b; }), t(() => { for ({ a: { b } = {} } of [v]) return b; }), t(() => { for ({} of [v]) return 1; }));
  return JSON.stringify([out, t(() => { for ([a] of null as any) return a; })]);
}

// closures
function closures() {
  const fs: any[] = []; let i: any; let n = 0; const log: any[] = []; const d = (x: any) => (log.push(x), x);
  for ([i, n = d(9)] of [[1], [2, 3]] as any[]) fs.push(() => [i, n]);
  const g = () => { for ([n] of [[70]]) { } return n; }; const before = fs.map((f) => f()); g();
  for ({ a: i = d('da'), [d('k')]: n } of [{ k: 1 }, { a: 2, k: 2 }] as any[]) { const j = i; fs.push(() => j); }
  const cb = [[1, 2], [3, 4]].map((p) => { let x: any, y: any; for ([x, y] of [p]) { } return x * y; });
  outer: for ([i] of [[1], [2]] as any[]) { for ([n] of [[5], [6]] as any[]) { if (n === 6) continue outer; log.push(i, n); } }
  return JSON.stringify([before, n, fs.map((f) => f()), log, cb]);
}

export function probe(): string {
  return JSON.stringify([JSON.parse(heads()), JSON.parse(nullish()), JSON.parse(closures())]);
}

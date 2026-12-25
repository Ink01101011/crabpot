// order
function order() {
  const log: any[] = [];
  const g = (n: string, v: any) => { log.push(n); return v; };
  const src = (): any => ({ get a() { log.push('get a'); return undefined; }, get b() { log.push('get b'); return [undefined, { get c() { log.push('get c'); return undefined; } }]; }, get d() { log.push('get d'); return 4; } });
  const r = [src(), src()].map(({ a = g('da', 1), b: [x = g('dx', 2), { c = g('dc', 3) }], [g('k', 'd')]: d = g('dd', 5) }, i) => a + x + c + d + i);
  return JSON.stringify([r, log]);
}

// earlier
function earlier() {
  const f = [[1, undefined, {}], [1, 5, { c: 7 }]] as any[];
  return JSON.stringify(f.map(([a, b = a + 1, { c = a + b, d = [a, b, c] }]) => [a, b, c, d]));
}

// shadow-loop
function shadow_loop() {
  const x = 'outer'; const fns: any[] = [];
  for (const row of [[1, { x: 2 }], [3, { x: 4 }]] as any[]) {
    fns.push([row].map(([n, { x }]) => () => n + x)[0]);
    for (const [n, { x }] of [row]) fns.push(() => [n, x]);
    const [m, { x: y, x }] = row; fns.push(() => m * y * x);
  }
  return JSON.stringify([fns.map((f) => f()), x]);
}

// mutate-shared
function mutate_shared() {
  const o = { v: [1] }; const rows: any[] = [['a', { o }], ['b', { o }]];
  const got = rows.map(([k, { o: { v } }]) => { v.push(k as any); return v; });
  return JSON.stringify([got[0] === got[1], got[0] === o.v, o]);
}

// closeiter
function closeiter() {
  const log: any[] = [];
  const it = (): any => ({ [Symbol.iterator]() { let i = 0; return { next() { log.push('n' + i); return { value: i++ === 1 ? null : { b: i }, done: i > 6 }; }, return() { log.push('ret'); return {}; } }; } });
  const run = (f: any) => { try { return f(it()); } catch (e: any) { return e.message; } };
  const a = run((v: any) => [v].map(([{ b }]) => b)[0]);
  const b = run((v: any) => [v].map(([, { b }]) => b)[0]);
  const c = run((v: any) => [v].map(([{ b }, , ...[{ b: d }]]) => b + d)[0]);
  return JSON.stringify([a, b, log.length > 5]);
}

// methods
function methods() {
  const xs = [['a', { n: 1, t: [1, 2] }], ['b', { n: 2, t: [3] }], ['c', { n: 0, t: [] }]] as [string, any][];
  return JSON.stringify([
    xs.filter(([, { n }]) => n > 0).map(([k]) => k), xs.some(([, { n }]) => n === 2), xs.every(([, { n }]) => n < 2),
    xs.find(([, { t: [f] }]) => f === 3), xs.findIndex(([, { n }]) => n === 0), xs.flatMap(([k, { t }]) => t.map((q: any) => k + q)),
    [...xs].sort(([, { n: a }], [, { n: b }]) => a - b).map(([k]) => k), xs.reduce((s, [, { n, t: [f = 10] }]) => s + n * f, 0),
    Object.entries({ p: { q: 1 }, r: { q: 2 } }).map(([k, { q }]) => k + q), [...new Map([['m', { z: 9 }]])].map(([k, { z }]) => k + z),
    Array.from(new Map([['m', { z: 9 }]]), ([k, { z }]) => k + z), xs.findLast(([, { n }]) => n > 0)![0], xs.reduceRight((s, [k, { n }]) => s + k + n, ''),
  ]);
}

// map-foreach
function map_foreach() {
  const out: any[] = [];
  new Map([['k', { a: [1, 2] }]]).forEach(({ a: [, b] }, k) => out.push(k + b));
  new Set([[1, { z: 2 }]] as any[]).forEach(([a, { z }]) => out.push(a + z));
  [[1, { z: 2 }]].forEach(([a, { z }]: any, i, all) => out.push(a + z + i + all.length));
  return JSON.stringify(out);
}

// sortfact
function sortfact() {
  const xs = [{ v: 3 }, { v: 1 }];
  const s = xs.sort(({ v: a }, { v: b }) => ['p', 'q'].map((x) => x + a).join('') < ['p', 'q'].map((x) => x + b).join('') ? -1 : 1);
  return JSON.stringify(s);
}

// defaults-cb
function defaults_cb() {
  const f = (cb: any) => cb();
  let n = 0;
  return JSON.stringify([[undefined, 2, null].map((x: any = ++n) => x), [1].map((x, i, all = ['no']) => [x, i, all]), [[undefined]].map(([a = 'd'] = ['e']) => a), f((a = 1, { b = a } = {} as any) => a + b), n]);
}

// this-in-cb
class A { k = 10; m(xs: any[]) { return xs.map(([a, { b = this.k }]) => a + b + this.k); } static s(xs: any[]) { return xs.map(([a, { b }]) => new this().m([[a, { b }]])); } }
function this_in_cb() { return JSON.stringify([new A().m([[1, {}], [2, { b: 3 }]]), A.s([[1, {}]])]); }

// optional-chain
function optional_chain() {
  const o: any = { xs: [[1, { b: 2 }]] }; const u: any = {};
  return JSON.stringify([o.xs?.map(([a, { b }]: any) => a + b), u.xs?.map(([a, { b }]: any) => a + b) ?? 'none', o?.xs.map((r: any) => [r].map(([, { b }]) => b)[0])]);
}

// args-shadow
function args_shadow() {
  const _js_x = 1; const _ = 5; const id = 3; const list = 4;
  return JSON.stringify([[1, { id: 2, list: [6], _: 7 }]].map(([len, { id, list: [type], _ }]: any) => [len, id, type, _]).concat([[_, id, list]]));
}

// module-level
const T = { a: { command: 'x', d: 1 }, b: { command: 'y', d: 2 } };
const P = Object.entries(T).map(([name, { command }]) => `${name}:${command}`);
const Q = Object.entries(T).flatMap(([name, { d }]) => [d].map((q) => [q, name].map((z) => [[z]].map(([w]: any) => w))));
function module_level() { return JSON.stringify([P, Q]); }

// spread-entry
function spread_entry() {
  const rows = [['x', { n: 1, of: 2 }], ['y', { n: 2, of: 2 }]] as [string, any][];
  return JSON.stringify(rows.map(([id, { n, ...row }]) => ({ id, ...row, met: n === row.of })));
}

// tdz
function tdz() {
  const t: any[] = [];
  const g = (f: any) => { try { t.push(f()); } catch (e: any) { t.push(e.name + e.message); } };
  const x = 'o';
  g(() => [[{}]].map(([{ a = x }]: any) => { const x = 1; return a + x; }));
  g(() => { const f = ([a = x]: any) => { const x = 2; return a + x; }; return f([]); });
  g(() => { const f = ({ q: { a = x } }: any) => { const x = 2; return a + x; }; return f({ q: {} }); });
  return JSON.stringify(t);
}

// recursion
function recursion() {
  const walk = ([name, { kids = [] }]: any): any => [name, ...kids.map(([n, { kids: k }]: any) => walk([n, { kids: k }]))];
  return JSON.stringify(walk(['r', { kids: [['a', { kids: [['b', {}]] }], ['c', {}]] }]));
}

// keep-in-loop
function keep_in_loop() {
  const fs: any[] = [];
  for (let i = 0; i < 3; i++) { const o = { cb: null as any, on(f: any) { this.cb = f; } }; o.on(([a, { b }]: any) => a + b + i); fs.push(o.cb); }
  for (let i = 0; i < 2; i++) fs.push([i].map((q) => ([a, { b }]: any) => a * b + i + q)[0]);
  return JSON.stringify(fs.map((f) => f([1, { b: 1 }])));
}

// own-map
function own_map() {
  const o = { map(f: any) { return f([1, { b: 2 }], 7); } };
  return JSON.stringify([o.map(([a, { b }]: any, i: any) => a + b + i)]);
}

export function probe(): string {
  return JSON.stringify([JSON.parse(order()), JSON.parse(earlier()), JSON.parse(shadow_loop()), JSON.parse(mutate_shared()), JSON.parse(closeiter()), JSON.parse(methods()), JSON.parse(map_foreach()), JSON.parse(sortfact()), JSON.parse(defaults_cb()), JSON.parse(this_in_cb()), JSON.parse(optional_chain()), JSON.parse(args_shadow()), JSON.parse(module_level()), JSON.parse(spread_entry()), JSON.parse(tdz()), JSON.parse(recursion()), JSON.parse(keep_in_loop()), JSON.parse(own_map())]);
}

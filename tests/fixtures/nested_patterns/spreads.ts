// assign
function assign() {
  const T: any[] = [(c: any) => ({ a: c }), (c: any) => ({ b: c + 1, a: 9 })]; const none: any[] = [];
  const t: any = { z: 0 }; const u: any = undefined;
  return JSON.stringify([Object.assign({}, ...T.map((f) => f(1))), Object.assign({ q: 1 }, { a: 1 }, ...[{ a: 2 }, null, undefined, { c: 3 }], { c: 4 }, ...none), Object.assign({}, ...none),
    Object.assign(t, ...[{ y: 1 }]) === t, t, Object.assign({}, ...new Set([{ s: 1 }])), Object.assign({}, ...[...new Map([['k', 1]])].map(([k, v]: any) => ({ [k]: v }))), Object.assign(t, ...[t, t]) === t, Object.keys(Object.assign({}, { b: 1, 2: 1 }, ...[{ 1: 1, a: 1 }]))]);
}

// accessors
function accessors() {
  const log: any[] = [];
  const src: any = { get a() { log.push('get a'); return 1; }, get b() { log.push('get b'); return 2; } };
  const t: any = { set a(v: any) { log.push('set a ' + v); }, set b(v: any) { log.push('set b ' + v); } };
  const f = (n: any) => { log.push('arg ' + n); return src; };
  const r = Object.assign((log.push('t'), t), f(1), ...[f(2), f(3)], f(4)); const o: any = Object.assign({}, ...[src]);
  return JSON.stringify([r === t, log, o, Object.getOwnPropertyDescriptor(o, 'a')]);
}

// throws
function throws() {
  const t: any[] = []; const g = (f: any) => { try { t.push(f()); } catch (e: any) { t.push(e.name + ': ' + e.message); } };
  const n: any = null; const u: any = undefined; const five: any = 5; const ob: any = {};
  g(() => Object.assign({}, ...n)); g(() => Object.assign({}, ...u, {})); g(() => Object.assign({}, ...five)); g(() => Object.assign({}, ...ob)); g(() => Object.assign({}, ...ob.x)); g(() => Object.assign({}, ...ob, 1));
  g(() => [1].concat(...n)); g(() => Math.hypot(...n)); g(() => [1].unshift(...u));
  const tgt: any = {}; g(() => Object.assign(tgt, { a: 1 }, ...n)); t.push(tgt);
  g(() => Object.assign(Object.freeze({ a: 1 }) as any, ...[{ a: 2 }]));
  return JSON.stringify(t);
}

// arrays
function arrays() {
  const xs = [3, 4]; const ys: any[] = [[1], 2]; const e: any[] = []; const s = 'ab';
  const a = [9]; const n = a.unshift(...xs); const b = [0]; b.unshift(...e); b.unshift(1, ...xs, 2);
  const c = [1].concat(...xs, 5); const d = ([] as any[]).concat(...ys); const f = 's'.concat(...['p', 1] as any); const self = [1, 2]; self.unshift(...self); self.push(...self);
  const h = [1, 2, 3].toSpliced(...([1, 1, 'x', 'y'] as [any, any, any, any])); const i = [1, 2, 3].toSpliced(1, 0, ...xs);
  const any = (v: any, w: any) => v.concat(...w); const o: any = { concat: (...q: any[]) => q.length, unshift: (...q: any[]) => q.join('+') };
  return JSON.stringify([a, n, b, c, d, f, self, h, i, any([1], [[2], 3]), any('q', ['r', 's']), any(o, [1, 2, 3]), o.unshift(...xs, 7), [1].concat(...[[2, 3]]), b.unshift(...s as any), b, c.length + d.length, ([1, 2] as any[]).toSpliced(...e as [any])]);
}

// numbers
function numbers() {
  const xs = [3, 4]; const cs = [104, 105]; const none: number[] = [];
  return JSON.stringify([Math.hypot(...xs), Math.hypot(...none), Math.hypot(...xs, 12) + 1, String.fromCharCode(...cs) + '!', String.fromCodePoint(...cs, 0x1f600), String.fromCharCode(...none) === '', [...Uint8Array.of(...cs, 300)], Uint32Array.of(...xs).length, String.fromCharCode(...new Uint8Array([65, 66]))]);
}

// shadow
function shadow() {
  const Object = { assign: (...a: any[]) => a.length }; const Math = { hypot: (...a: any[]) => 'm' + a.length }; const String = { fromCharCode: (...a: any[]) => a };
  return JSON.stringify([Object.assign(...[1, 2, 3]), Math.hypot(...[1]), String.fromCharCode(...[1], 2)]);
}

// loop-gen
function* parts(n: number) { for (let i = 0; i < n; i++) yield { ['k' + i]: i }; }
function loop_gen() {
  const out: any[] = []; const base = {};
  for (const n of [0, 1, 2]) out.push(Object.assign({}, ...parts(n)), ((...a: any[]) => Object.assign(base, ...a))({ n }));
  return JSON.stringify([out, out[1] === out[3]]);
}

// inst
class P { a = 1; b?: number; constructor(...parts: any[]) { Object.assign(this, ...parts); } }
function inst() {
  const e: any = Object.assign(new Error('m'), ...[{ code: 'E' }]); const p = new P({ a: 2 }, { b: 3 });
  const f: any = Object.assign(() => 1, ...[{ k: 2 }]);
  return JSON.stringify([e.code, e.message, p, p instanceof P, f.k + f()]);
}

// dates-utc
function dates_utc() {
  const e: any[] = []; const T = Date.UTC(2024, 1, 29, 10, 20, 30, 456); const D = () => new Date(T); const n = [1]; const two = [2, 3]; const a = D(); const out: any[] = [];
  out.push(a.getUTCDate(...(n as any as [])), a.getUTCDay(...(n as any as [])), a.getUTCFullYear(...(n as any as [])), a.getUTCHours(...(n as any as [])), a.getUTCMilliseconds(...(n as any as [])), a.getUTCMinutes(...(n as any as [])), a.getUTCMonth(...(n as any as [])), a.getUTCSeconds(...(n as any as [])));
  out.push(D().setUTCDate(...(n as [number])), D().setUTCFullYear(...(two as [number, number])), D().setUTCHours(...(two as [number, number]), 4), D().setUTCMilliseconds(...(n as [number])), D().setUTCMinutes(...(two as [number, number])), D().setUTCMonth(...(two as [number, number])), D().setUTCSeconds(...(two as [number, number])));
  out.push(D().setTime(...(e as [number])), D().setUTCFullYear(...(e as [number])), D().toUTCString(...(e as [])), ({ a: 1 }).hasOwnProperty(...(['a'] as [string])), ({ a: 1 }).propertyIsEnumerable(...(['b'] as [string])), ({ undefined: 1 }).hasOwnProperty(...(e as [string])));
  const o: any = { getDate: (...x: any[]) => x.length }; out.push(o.getDate(...two, 1));
  return JSON.stringify(out);
}

export function probe(): string {
  return JSON.stringify([JSON.parse(assign()), JSON.parse(accessors()), JSON.parse(throws()), JSON.parse(arrays()), JSON.parse(numbers()), JSON.parse(shadow()), JSON.parse(loop_gen()), JSON.parse(inst()), JSON.parse(dates_utc())]);
}

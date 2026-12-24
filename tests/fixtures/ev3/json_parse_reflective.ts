// J105-EV3: probes of `json_parse_reflective`; the answers beside it are Node v26.13.0's.

// jp-assign
function p0(): string {
  let o: any; o = JSON.parse('{"a":1}'); const f = (x: any): any => { x.b = 2; return x; }; const g = f(o); Object.defineProperty(o, 'h', { get() { return this.b + 1; }, enumerable: true }); return JSON.stringify([g.h, g, o.h]);
}
// jp-define
function p1(): string {
  const o = JSON.parse('{"a":1,"2":[1,{"b":2}]}'); Object.defineProperty(o, '~s', { value: { v: 1 }, enumerable: false, writable: false });
  let t = ''; try { o['~s'] = 1; } catch (e) { t = (e as Error).message; }
  o.c = 3; delete o.a; return JSON.stringify([o, Object.keys(o), o['~s'].v + 1, '~s' in o, { ...o }, o[2][1].b + 1, t]);
}
// jp-direct
function p2(): string {
  const o: any = Object.defineProperty(JSON.parse('{"a":1}'), 'h', { value: 2 }); return JSON.stringify([o.h, o]);
}
// jp-either
function p3(): string {
  const r: any[] = []; for (let i = 0; i < 3; i++) { let o: any = { n: i }; if (i === 1) o = JSON.parse('{"n":9}'); Object.defineProperty(o, 'h', { value: i }); r.push(o.h + o.n, Object.keys(o)); } return JSON.stringify(r);
}
// jp-plain
function p4(): string {
  const o = JSON.parse('{"a":1}'); const l = JSON.parse('[1]'); Object.defineProperty(o, 'k', { value: 1, enumerable: true, writable: true, configurable: true }); return JSON.stringify([o, l, o.k + l[0]]);
}
// jp-proto
function p5(): string {
  const o = JSON.parse('{"__proto__":{"z":1},"a":1}'); const own = Object.keys(o); const q = JSON.parse('{"a":1}'); Object.setPrototypeOf(q, { inh: 5 }); Object.preventExtensions(o);
  return JSON.stringify([own, o.z === undefined, q.inh + 1, Object.keys(q), Object.isExtensible(o), q]);
}
// jp-shadow
function p6(): string {
  const JSON = { parse: (s: string): any => ({ s }) }; const o = JSON.parse('x'); Object.defineProperty(o, 'k', { value: 1 }); return o.s + o.k + Object.keys(o).length;
}
// jp-symbol
function p7(): string {
  const s = Symbol('s'); const o = JSON.parse('{"a":1}'); o[s] = 4; const p = o; p.a += 1; return JSON.stringify([o[s] + o.a, o, p === o, Object.getOwnPropertySymbols(o).length, s in p]);
}
export function probe(): string {
  return [
    'jp-assign ' + p0(),
    'jp-define ' + p1(),
    'jp-direct ' + p2(),
    'jp-either ' + p3(),
    'jp-plain ' + p4(),
    'jp-proto ' + p5(),
    'jp-shadow ' + p6(),
    'jp-symbol ' + p7(),
  ].join('\n');
}

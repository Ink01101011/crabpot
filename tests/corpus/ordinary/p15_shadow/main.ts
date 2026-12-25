import { Map, Error as MyError, Date } from './shapes.ts';
class Set {
  list: number[] = [];
  add(v: number) { this.list.push(v); return this; }
  has(v: number) { return this.list.includes(v); }
  get size() { return this.list.length; }
}
class Math_ { static max(a: number, b: number) { return Math.min(a, b); } }
function useParam(Math: { max: (a: number, b: number) => number }, Array: string[], String: (x: number) => string, len: number) {
  return [Math.max(1, 2), Array.length, Array.map((a) => a + len), String(5)];
}
function useLocal(n: number) {
  const Object = { keys: (o: unknown) => ['local', typeof o], assign: (a: number, b: number) => a - b };
  const Number = (s: string) => s.length;
  const JSON = { stringify: (v: unknown) => '<' + v + '>' };
  let parseInt = (s: string) => s + n;
  const Promise = [n];
  return [Object.keys({}), Object.assign(5, n), Number('abcd'), JSON.stringify([n, n]), parseInt('9'), Promise.length];
}
export function probe() {
  const out: unknown[] = [];
  const m = new Map().set('a', 1).set('a', 2);
  const s = new Set().add(1).add(1);
  out.push(m.get('a'), m.size, m.get('z') ?? 'no', s.size, s.has(1), [...s.list]);
  const e = new MyError('x');
  out.push(`${e}`, e.message, e instanceof MyError, Date.now(), new Date().getTime(), new Date().getTime() + Date.now());
  out.push(useParam(Math_, ['p', 'q'], (x) => 'str' + x, 2), Math.max(1, 2));
  for (let i = 0; i < 3; i++) out.push(useLocal(i));
  out.push(Object.keys({ z: 1 }), Number('12') + 1, parseInt('08'), String(12) + 1);
  {
    const Symbol = (d: string) => 'sym ' + d;
    out.push(Symbol('a'));
  }
  {
    class Boolean { v: number; constructor(v: number) { this.v = v; } valueOf() { return this.v; } }
    out.push(new Boolean(0) ? 'truthy' : 'falsy', new Boolean(4) + 1);
  }
  out.push(!!'', Boolean(''), typeof Symbol('k'));
  try { null!.toString(); } catch (er) { out.push(er instanceof globalThis.Error, er instanceof TypeError); }
  return JSON.stringify(out);
}

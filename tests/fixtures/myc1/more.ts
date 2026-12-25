import { two, def, rest, who, arrow, Point, later, outer, counter, defaults, Tagged, twice, pair, make, bag, nothing } from './lib';
import { Shape, Square, Job, Dflt, Lone } from './shape';
function attempt(f: () => any): string { try { return String(f()); } catch (e) { return (e as Error).name + ': ' + (e as Error).message; } }
export function probe(): string[] {
  const out: string[] = [];
  const fns: any[] = [two, def, rest, who, arrow, Point, outer, counter, defaults, later, nothing, outer('k').inner, outer('k').blk, outer('k').fe, bag.m, bag.a];
  out.push(fns.map((f) => f.name + '/' + f.length).join(' '));
  out.push(fns.map((f) => typeof f).join(' '));
  const boundTwo = (two as any).bind(null, 'x'); out.push(boundTwo(), boundTwo(1, 2), boundTwo.name + boundTwo.length);
  const o: any = { tag: 'T', who, make: make('m'), counter };
  out.push(o.make(1), String(o.counter() + o.counter()), (make('z') as any).call({ tag: 'c' }, 1, 2), (make('z') as any).apply({ tag: 'a' }, []), (make('z') as any)(3));
  out.push(attempt(() => (Tagged as any)('q')), new (Tagged as any)('q').t);
  out.push(twice(true)(1 as never, 2 as never), twice(false)(1 as never, 2 as never));
  const ps: any[] = pair(10); const p0 = ps[0], p1 = ps[1], p2 = ps[2]; out.push(ps.map((p) => p(1, 2, 3)).join(), ps.map((p) => p.length).join(), [3, 4].map(p0).join(), [3, 4].map(p1).join(), [3, 4].map(p2).join());
  out.push(bag.m(1), bag.a(1), bag.m.call({ tag: 'X' }, 1, 2, 3));
  const s: any = new Square('q'), l: any = new Lone(), d: any = new Dflt(undefined, undefined);
  out.push(d.x, new Dflt(1, 2, 3).x, String((Dflt as any).length), String((Shape as any).length), String((Square as any).length), String((Lone as any).length));
  const mk: any = Dflt.make; out.push(mk(5).x, mk.name);
  const un: any = l.first, st: any = l.store, pu: any = l.pure;
  out.push(attempt(() => un()), attempt(() => st(1)), un.call(l), un.bind(l)(), pu(1), attempt(() => un.call(null)), attempt(() => st.call(undefined, 2)));
  st.call(l, 'w'); out.push(l.v, String(l.first === un), String(new Lone().first === un));
  out.push(attempt(() => (0, Shape as any)('x')), String(s instanceof Shape), String(d instanceof (Shape as any)), String(s.constructor === Square));
  const f1: any = outer('1').inner, f2: any = outer('1').inner; f1.tag = 'own'; f1.k = 2;
  out.push(f1.tag, String(f2.tag), Object.keys(f1).join(), String('tag' in f1), String('tag' in f2), JSON.stringify({ ...f1 }), String(f1 === f2));
  for (let i = 0; i < 3; i++) { const fresh: any = outer(String(i)).inner; out.push(String(fresh.seen)); fresh.seen = i; }
  (two as any).extra = 1; out.push(String((two as any).extra), Object.keys(two).join(), String(delete (two as any).extra), String((two as any).extra));
  const m = new Map<any, string>([[f1, 'a'], [f2, 'b'], [Shape, 'c'], [l.first, 'd'], [two, 'e']]); out.push([f1, f2, Shape, l.first, two, arrow].map((k) => String(m.get(k))).join(), String(new Set<any>([f1, f1, f2]).size));
  const P: any = function (this: any, x: any) { this.x = x; }; P.prototype.get = function (this: any) { return this.x; };
  const p = new P(4); out.push(String(p.get()), String(p instanceof P), String(p.constructor === P), String(Object.getPrototypeOf(p) === P.prototype));
  out.push(attempt(() => new (arrow as any)(1)), attempt(() => new (later as any)(1)));
  out.push(JSON.stringify({ a: 1, b: [2] }, function (this: any, k: any, v: any) { return typeof v === 'number' ? v + 1 : v; }), JSON.stringify({ a: 1, b: 2 }, (k) => (k === 'b' ? undefined : 7)));
  out.push('a-b'.replace(/(a)-(b)/, ((x: any, y: any, z: any) => z + y) as any), [3, 1, 2].sort((a, b) => b - a).join(), [1, 2, 3].reduce(((a: any, b: any) => a + b) as any).toString());
  out.push(Object.prototype.toString.call(later), Object.prototype.toString.call(two), String(two), String(outer('k').lam));
  return out;
}

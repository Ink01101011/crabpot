// A property of a Map's or Set's method name given later to an instance of a class: the call runs it with its own arguments.
function own(...a: any[]): any { return a.length + ':' + a.join('|'); }
function bound(this: any, a: any): any { return a + this.v; }
class A { v = 2; late(f: any): void { const k = 'set'; (this as any)[k] = f; } }
class B extends A { w = 1; }
class E extends Error { v = 5; }
class M { v = 3; has(x: any): any { return 'm' + x + this.v; } }
function t(f: () => any): any {
  try {
    const r = f();
    return [typeof r, r + '!'];
  } catch (e: any) {
    return e.name;
  }
}
const calls = (o: any): any => [t(() => o.has(1, 2)), t(() => o.has()), t(() => o.set('k')), t(() => o.delete(1, 2, 3))];
const put = (o: any, k: any, f: any): void => { o[k] = f; };
export function probe(): string {
  const out: any[] = [];
  for (const make of [() => new A(), () => new B(), () => new E('x')]) {
    const o: any = make();
    o.has = own; put(o, 'set', bound); o['delete'] = own;
    out.push(calls(o));
    o.has = bound; Object.assign(o, { set: own }); Reflect.set(o, 'delete', bound);
    out.push(calls(o));
  }
  const d: any = new A();
  Object.defineProperty(d, 'has', { get() { return own; }, configurable: true });
  Object.defineProperties(d, { set: { value: own }, delete: { value: bound } });
  out.push(calls(d));
  const p: any = new B();
  [p.has, p.set] = [bound, own]; p.delete ??= own;
  out.push(calls(p));
  const s: any = new A();
  s.late(own);
  out.push(t(() => s.set('k')));
  const m: any = new M();
  const before = t(() => m.has(1, 2));
  m.has = own;
  out.push(before, t(() => m.has(1, 2)), t(() => new M().has(1)));
  for (const o of [new Map([['k', 1]]), new Set(['k'])] as any[]) out.push(t(() => o.has('k', 2)), t(() => o.delete('k', 1, 2)), o.size);
  return JSON.stringify(out);
}

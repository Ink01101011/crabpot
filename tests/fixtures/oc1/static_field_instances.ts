export function make(k: number): any {
  class L { static f: any = (x: number) => x + k; static o: any = { g: () => L.f(1), t: () => this.f(2) }; static n = k; v = L.n; }
  return L;
}
const s = 5;
class Sh { static a: any = (s: any) => { const k = s; return k; }; static b: any = (Sh: any) => Sh; static c: any = (String: any) => String + s; }
let count = 0;
class C { static inc: any = () => { count++; return count; }; static set: any = (v: number) => { count = v; }; }
class Tab { static ops: Record<string, (vm: any, a: any) => any> = { push: (vm, a) => vm.push(a), sum: (vm) => vm.reduce((a: any, b: any) => a + b), len: (vm) => vm.length }; }
export function probe(): string {
  const ls = [1, 2, 3].map((k) => make(k)); const a = ls[0], b = ls[1];
  C.inc(); C.inc(); C.set(10); C.inc(); const vm: any[] = [1, 2]; Tab.ops.push(vm, 5);
  return JSON.stringify([ls.map((l) => l.f(1)), ls.map((l) => l.o.g()), ls.map((l) => l.o.t()), a.f === b.f, new a().v, Sh.a(3), Sh.b(4), Sh.c('x'), count, Tab.ops.sum(vm, 0), Tab.ops.len(vm, 0)]);
}

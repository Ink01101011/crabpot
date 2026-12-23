class C { get g() { return 1; } set s(v) { this.t = v; } }
export function probe() {
  const T = Symbol.toStringTag, k = Symbol('k'), base = Object.defineProperty({ get q() { return 1; }, [k]: 1 }, 'ro', { value: 1 }), c = Object.create(base), x = new C(), out = [];
  for (const v of [new Map(), new Set()]) out.push(Reflect.set(v, T, 1), v[T]);
  out.push(Reflect.set(new Map(), 'size', 3), Reflect.set(c, 'ro', 2), Reflect.set(c, 'q', 2), Reflect.set(c, k, 5), c[k], base[k], Reflect.set(x, 'g', 1), Reflect.set(x, 's', 4), x.t, Reflect.set({ a: 1 }, 'a', 2), Reflect.set([1], 0, 2));
  return out.join();
}

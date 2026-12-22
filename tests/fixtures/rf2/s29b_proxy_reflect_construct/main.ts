const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
const j = (v) => JSON.stringify(v);
class K { constructor(n) { this.n = n; } }
export function probe() {
  const p = new Proxy(K, { construct(t, args) { return { made: args[0] }; } });
  const plain = new Proxy(K, {});
  return [j(Reflect.construct(p, [5])), Reflect.construct(plain, [7]).n, t(() => Reflect.construct(new Proxy(K, { construct() { return 1; } }), [1])), typeof p].join('|');
}

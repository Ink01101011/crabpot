const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
const j = (v) => JSON.stringify(v);
export function probe() {
  const f = function (a, b) { return a + b; };
  const p = new Proxy(f, { apply(t, th, args) { return 'ap:' + t(...args) + ':' + args.length; } });
  const plain = new Proxy(f, {});
  return [p(1, 2), plain(3, 4), typeof p, typeof plain, Reflect.apply(p, null, [5, 6])].join('|');
}

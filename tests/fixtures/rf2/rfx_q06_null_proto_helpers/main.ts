const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
const j = (v) => JSON.stringify(v);
export function probe() {
  const n = Object.create(null); n.b = 1; n.a = 2; n[1] = 3;
  const keys = []; for (const k in n) keys.push(k);
  const sp = { ...n };
  const as = Object.assign({}, n);
  return [j(n), j(keys), j(sp), j(as), j(Object.keys(n)), j(Object.entries(n)), j(Object.values(n)), 'a' in n, 'toString' in n, 'hasOwnProperty' in n,
    t(() => `${n}`), t(() => String(n)), t(() => n + ''), t(() => n == 1), Object.prototype.toString.call(n), Object.prototype.hasOwnProperty.call(n, 'a'),
    Object.hasOwn(n, 'b'), t(() => n.toString()), typeof n.valueOf, j(Object.getOwnPropertyNames(n))].join('|');
}

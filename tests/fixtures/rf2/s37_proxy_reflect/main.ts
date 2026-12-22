const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
const j = (v) => JSON.stringify(v);
export function probe() {
  const p = new Proxy({ a: 1 }, { get(t, k) { return 'g:' + String(k); }, has() { return true; } });
  return [Reflect.get(p, 'z'), Reflect.has(p, 'nope'), Reflect.set(p, 'q', 1), Reflect.deleteProperty(p, 'a'), j(Reflect.ownKeys(p)), Reflect.isExtensible(p), Reflect.preventExtensions(p), Reflect.isExtensible(p)].join('|');
}

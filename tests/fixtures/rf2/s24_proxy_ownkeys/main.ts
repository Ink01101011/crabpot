const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
const j = (v) => JSON.stringify(v);
export function probe() {
  const p = new Proxy({ a: 1, b: 2 }, { ownKeys(t) { return ['b', 'a', 'z']; } });
  const t2 = {};
  Object.defineProperty(t2, 'k', { value: 1 });
  return [j(Object.keys(p)), j(Reflect.ownKeys(p)), j(Object.getOwnPropertyNames(p)), t(() => Object.keys(new Proxy(t2, { ownKeys() { return []; } }))), t(() => Reflect.ownKeys(new Proxy({}, { ownKeys() { return [1]; } })))].join('|');
}

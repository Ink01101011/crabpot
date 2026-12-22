const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
const j = (v) => JSON.stringify(v);
export function probe() {
  const target = { a: 1, b: 2 };
  const log = [];
  const p = new Proxy(target, { deleteProperty(t, k) { log.push(k); delete t[k]; return true; } });
  delete p.a;
  return [j(target), log.join(','), t(() => delete new Proxy({}, { deleteProperty() { return false; } }).q)].join('|');
}

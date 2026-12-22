const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
const j = (v) => JSON.stringify(v);
export function probe() {
  const log = [];
  const target = {};
  const p = new Proxy(target, { defineProperty(t, k, d) { log.push(k + ':' + d.value); return Reflect.defineProperty(t, k, d); } });
  Object.defineProperty(p, 'x', { value: 1, enumerable: true });
  p.y = 2;
  const no = new Proxy({}, { defineProperty() { return false; } });
  return [log.join(','), j(target), t(() => Object.defineProperty(no, 'q', { value: 1 })), Reflect.defineProperty(no, 'q', { value: 1 })].join('|');
}

const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
const j = (v) => JSON.stringify(v);
export function probe() {
  const s = Symbol('s');
  const log = [];
  const p = new Proxy({ [s]: 1 }, { get(t, k) { log.push(typeof k); return t[k]; } });
  return [p[s], log.join(',')].join('|');
}

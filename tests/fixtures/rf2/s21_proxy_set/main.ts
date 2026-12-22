const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
const j = (v) => JSON.stringify(v);
export function probe() {
  const target = {};
  const p = new Proxy(target, { set(t, k, v) { t[k] = v * 2; return true; } });
  p.x = 2;
  const ro = new Proxy({}, { set() { return false; } });
  return [target.x, p.x, t(() => { ro.y = 1; return 'no'; })].join('|');
}

const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
const j = (v) => JSON.stringify(v);
class K { constructor(n) { this.n = n; } }
const cache = new WeakMap();
function memo(o) { if (!cache.has(o)) cache.set(o, o.n * 10); return cache.get(o); }
export function probe() {
  const wm = new WeakMap();
  const a = new K(1), b = new K(1);
  wm.set(a, 'a');
  return [wm.get(a), wm.get(b), wm.has(b), memo(a), memo(a), memo(b), cache.has(a), cache.delete(a), cache.has(a)].join('|');
}

const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
const j = (v) => JSON.stringify(v);
export function probe() {
  const p = new Proxy([1, 2, 3], {});
  return [Array.isArray(p), p.length, p[1], Object.prototype.toString.call(p), j(p), typeof p].join('|');
}

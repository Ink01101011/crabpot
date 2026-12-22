class K { constructor() { this.x = 1; } m() { return this.x; } n() { return 5; } }
export function probe() {
  const k = new K();
  const m = k.m;
  let r;
  try { r = m(); } catch (e) { r = e.constructor.name + ': ' + e.message; }
  return [r, k.n.call(null), m.call(k), m.name, m === new K().m].join('|');
}

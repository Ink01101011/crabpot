const o = { w: { k() { return this === o.w; } }, n: null };
export function probe() {
  const none = undefined;
  const out = [none?.w.k?.(), o?.w.k?.(), o.w?.k?.(), o?.n?.k?.(), String(none?.w[0]?.())];
  try { o?.n.k?.(); } catch (e) { out.push(e.constructor.name + ': ' + e.message); }
  return out.join(',');
}

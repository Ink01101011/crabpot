const o = { x: 5, u: undefined, call(v) { return 'own:' + v; } };
export function probe() {
  const out = [];
  try { o.x.call(); } catch (e) { out.push(e.constructor.name + ': ' + e.message); }
  try { o.u.call(); } catch (e) { out.push(e.constructor.name + ': ' + e.message); }
  try { o.x.bind(); } catch (e) { out.push(e.constructor.name + ': ' + e.message); }
  out.push(o.call(3));
  return out.join('|');
}

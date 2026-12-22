function setX() { this.x = 1; }
function getX() { return this.x; }
export function probe() {
  const out = [];
  try { setX(); } catch (e) { out.push(e.message); }
  try { getX.call(null); } catch (e) { out.push(e.message); }
  const o = {};
  setX.call(o);
  out.push(o.x);
  return out.join('|');
}

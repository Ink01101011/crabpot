const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
const j = (v) => JSON.stringify(v);
export function probe() {
  const o = Object.create(null);
  o.x = 1; o.y = 2;
  delete o.x;
  const c = { ...o };
  const a = Object.assign({}, o);
  return [j(o), j(c), j(a), 'y' in c, typeof c.toString, j(Object.values(o)), JSON.stringify(Object.create(null))].join('|');
}

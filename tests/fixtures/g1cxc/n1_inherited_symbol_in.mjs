export function probe() {
  const k = Symbol('k'), t = Symbol.toStringTag, p = { [k]: 1, [t]: 'P' }, c = Object.create(p), d = Object.freeze({ [k]: 2 });
  let r = [k in p, k in c, t in c, k in d, t in d, Object.prototype.toString.call(c), Object.prototype.hasOwnProperty.call(c, k), Object.prototype.hasOwnProperty.call(p, k)];
  try { d[k] = 3; r.push('wrote'); } catch (e) { r.push(e.message); }
  try { d[t] = 3; r.push('wrote'); } catch (e) { r.push(e.message); }
  p[t] = undefined; r.push(Object.prototype.toString.call(c), t in c);
  return r.join('|');
}

const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
const j = (v) => JSON.stringify(v);
export function probe() {
  const o = Object.create(null);
  o.a = 1;
  o.b = 'x';
  const ks = [];
  for (const k in o) ks.push(k);
  return ['toString' in o, 'a' in o, typeof o.toString, j(o), j(ks), j(Object.keys(o)), j(Object.entries(o)), Object.getPrototypeOf(o) === null].join('|');
}

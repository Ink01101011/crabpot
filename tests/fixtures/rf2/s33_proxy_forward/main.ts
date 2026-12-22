const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
const j = (v) => JSON.stringify(v);
export function probe() {
  const target = { a: 1, b: [1, 2] };
  const p = new Proxy(target, {});
  p.c = 3;
  delete p.a;
  const ks = [];
  for (const k in p) ks.push(k);
  return [j(p), j(target), 'b' in p, j(Object.keys(p)), ks.join(','), p.b.length, j({ ...p })].join('|');
}

const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
const j = (v) => JSON.stringify(v);
export function probe() {
  const o = { a: 1 }, a = [1];
  return [Object(o) === o, Object(a) === a, j(Object(null)), j(Object(undefined)), j(Object()), Object(null) === Object(null), typeof Object(null)].join('|');
}

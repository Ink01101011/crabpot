const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
const j = (v) => JSON.stringify(v);
export function probe() {
  return [typeof Object(1), Object(1) === Object(1), Object(1) == 1, typeof Object('s'), Object('ab').length, j(Object.keys(Object('ab'))), typeof Object(true)].join('|');
}

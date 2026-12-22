const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
const j = (v) => JSON.stringify(v);
export function probe() {
  const hasIn = (object, key) => object != null && key in Object(object);
  return [hasIn('abc', 'length'), hasIn('abc', '1'), hasIn('abc', '5'), hasIn({ a: 1 }, 'a'), hasIn([1], '0'), hasIn(null, 'a')].join('|');
}

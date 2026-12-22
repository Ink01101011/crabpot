const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
const j = (v) => JSON.stringify(v);
export function probe() {
  const hasOwn = Object.prototype.hasOwnProperty;
  const toStr = Object.prototype.toString;
  return [hasOwn.call({ a: 1 }, 'a'), hasOwn.call({ a: 1 }, 'b'), toStr.call([]), toStr.call(null), toStr.call(undefined), toStr.call(1), toStr.call('s'), toStr.call(new Map()), toStr.call(/x/), toStr.call(new Date(0))].join('|');
}

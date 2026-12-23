function T(f) { try { return JSON.stringify(f()); } catch (e) { return e.name + ': ' + e.message; } }
// V1 / V3: an Object / Reflect value only compared, tested or read for a reading member, next to one that writes.
const R = typeof Reflect === 'object' ? Reflect : null;
const own = R && typeof R.ownKeys === 'function' ? R.ownKeys : null;
const same = globalThis.Object === Object;
export function probe() {
  const o = { a: 1 };
  return JSON.stringify([own(o), same, R !== null, R.getPrototypeOf(o) === Object.prototype, Object.keys(o)]);
}

function T(f) { try { return JSON.stringify(f()); } catch (e) { return e.name + ': ' + e.message; } }
function getNative(o, k) { return o[k]; }
const dp = getNative(Object, 'defineProperty');
function hide(p) { dp(p, 'h', { value: 1, enumerable: false }); return p; }
function show(o) { return [Object.keys(o), o.h]; }
// D4's limit: a prototype argument read back and then written.
export function probe() {
  const proto = { hi: 1 };
  const child = Object.create(proto);
  return T(() => { hide(Object.getPrototypeOf(child)); return [show(proto), child.hi, child.h, Object.keys(child)]; });
}

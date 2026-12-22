const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
const j = (v) => JSON.stringify(v);
class P { x = 1; m() { return 2; } }
class Q { hasOwnProperty(k) { return 'mine:' + k; } }
export function probe() {
  const p = new P();
  const o = { a: 1 };
  Object.defineProperty(o, 'h', { value: 1, enumerable: false });
  return [p.hasOwnProperty('x'), p.hasOwnProperty('m'), p.propertyIsEnumerable('x'), p.propertyIsEnumerable('m'), new Q().hasOwnProperty('z'),
    o.hasOwnProperty('h'), o.propertyIsEnumerable('h'), o.propertyIsEnumerable('a'), [1].hasOwnProperty(0), 'ab'.propertyIsEnumerable(1),
    t(() => { const n = null; return n.hasOwnProperty('a'); })].join('|');
}

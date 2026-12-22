const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
const j = (v) => JSON.stringify(v);
export function probe() {
  const e = new Error('m'); Object.defineProperty(e, 'code', { value: 1, enumerable: true });
  const f = new RangeError('r'); Object.defineProperty(f, 'message', { enumerable: true });
  const g = new Error('g'); Object.defineProperty(g, 'x', { value: 1 }); Object.freeze(g);
  const h = new Error(); Object.defineProperty(h, 'y', { value: 2, enumerable: true });
  const keysIn = (o) => { const ks = []; for (const k in o) ks.push(k); return j(ks); };
  return [j(Object.getOwnPropertyNames(e)), j(Object.keys(e)), keysIn(e), j(Object.entries(e)), j(Object.keys(f)), j(f), j(Object.getOwnPropertyDescriptor(f, 'message')),
    j(Object.getOwnPropertyNames(g)), j(Object.getOwnPropertyDescriptor(g, 'message')), Object.isFrozen(g), j(Object.getOwnPropertyNames(h)), j(h), e.message, String(e),
    Object.hasOwn(e, 'stack'), 'stack' in e, Object.prototype.propertyIsEnumerable.call(e, 'message')].join('|');
}

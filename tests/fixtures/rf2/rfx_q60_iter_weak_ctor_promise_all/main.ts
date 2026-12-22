const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
const j = (v) => JSON.stringify(v);
export function probe() {
  const mk = () => ({ [Symbol.iterator]: function () { let i = 0; return { next: () => (i < 2 ? { value: ['k' + i, i++], done: false } : { value: undefined, done: true }) }; } });
  return [t(() => typeof new WeakMap(mk())), t(() => typeof new WeakSet(mk()))].join('|');
}

const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
const j = (v) => JSON.stringify(v);
export function probe() {
  const e = new Error('m');
  Object.defineProperty(e, 'code', { value: 7, enumerable: true });
  Object.defineProperty(e, 'hidden', { value: 1 });
  return [j(e), j(Object.keys(e)), e.code, j(Object.getOwnPropertyDescriptor(e, 'message')), t(() => { e.code = 9; return e.code; }), j({ ...e }), j(Object.getOwnPropertyNames(e).sort())].join('|');
}

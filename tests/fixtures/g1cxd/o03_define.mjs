const show = (...a) => a.map((v) => (v === undefined ? 'U' : typeof v === 'string' ? v : JSON.stringify(v))).join('|');
const create = Object.create;
export function probe() { const o = create(Object.prototype); Object.defineProperty(o, 'h', { value: 1 }); const p = Object.create(Object.prototype); Object.defineProperty(p, 'h', { value: 2, enumerable: true }); return show(o.h, o, p, Object.getOwnPropertyDescriptor(o, 'h')) }

function Internals(d) { this.d = d; }
const box = { inner: { constr: Internals } };
export function probe() { const x = new box.inner.constr(4); return [x.d, x instanceof Internals].join('|'); }

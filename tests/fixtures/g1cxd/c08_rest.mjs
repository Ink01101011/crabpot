const show = (...a) => a.map((v) => (v === undefined ? 'U' : typeof v === 'string' ? v : JSON.stringify(v))).join('|');
class D { constructor(a, ...r) { this.a = a; this.r = r } }
function mk(C) { return [new C(), new C(1), new C(1, 2, 3)] }
export function probe() { return show(...mk(D).flatMap((o) => [o.a, o.r])) }

const T = [];
const S = (v) => typeof v === 'string' ? v : v === undefined ? 'undefined' : JSON.stringify(v);
const t = (n, f) => { T.push([n, f]); };
function run(i) { const [n, f] = T[i]; let r; try { r = S(f()); } catch (e) { r = '!' + e.name + ': ' + e.message; } return n + '=' + r; }
export function probe() { const out = []; for (let i = 0; i < T.length; i++) { out.push(run(i)); } return out.join('\n'); }
const x = 'mod';
class A { constructor() { var x = 'in'; this.r = x; } }
class B { constructor(g = () => x) { var x = 'in'; this.r = g() + x; } }
class D { constructor(g = () => x) { let x = 'in'; this.r = g() + x; } }
class E0 extends Error { constructor() { super('m'); let x = 'in'; this.r = x; } }
class E1 extends Error { constructor() { super('m'); var x = 'in'; this.r = x; } }
class E2 extends Error { constructor(g = () => x) { super(g()); var x = 'in'; this.r = g() + x; } }
class E3 extends Error { constructor(g = () => x) { const y = g(); super(y); const x = 'in'; this.r = g() + x + y; } }
class E4 extends Error { constructor(g = () => x) { let x = 'pre'; super(x); x += 'in'; this.r = g() + x; } }
class E5 extends A { constructor(g = () => x) { super(); var x = 'in'; this.q = g() + x; } }
class E6 extends Error { constructor() { const x = 'pre'; super(x); this.r = x; } }
class E7 extends A { constructor(g = () => x) { super(); this.f = () => x; var x = 'in'; this.q = g() + this.f(); } }
t('a', () => new A().r);
t('b', () => new B().r);
t('d', () => new D().r);
t('e0', () => new E0().r);
t('e1', () => new E1().r);
t('e2', () => { const e = new E2(); return [e.message, e.r]; });
t('e3', () => { const e = new E3(); return [e.message, e.r]; });
t('e4', () => { const e = new E4(); return [e.message, e.r]; });
t('e5', () => new E5().q);
t('e6', () => { const e = new E6(); return [e.message, e.r]; });
t('e7', () => new E7().q);
t('loc', () => { const x = 'outer'; class M { constructor(g = () => x) { var x = 'inner'; this.r = g() + x; } } return new M().r + new M(() => 'g').r; });
t('locd', () => { const x = 'outer'; class M extends A { constructor(g = () => x) { super(); var x = 'inner'; this.q = g() + x; } } return new M().q + new M().r; });
t('locl', () => { const x = 'outer'; class M extends A { constructor(g = () => x) { super(); let x = 'inner'; this.q = g() + x; } } return [new M().q, new M().q]; });
t('fn', () => { const x = () => 'outer'; class M { constructor(g = () => x()) { this.q = g() + x(); function x() { return 'inner'; } } } return new M().q; });

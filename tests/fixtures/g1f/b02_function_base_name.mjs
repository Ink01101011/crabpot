const T = [];
const S = (v) => typeof v === 'string' ? v : v === undefined ? 'undefined' : JSON.stringify(v);
const t = (n, f) => { T.push([n, f]); };
function run(i) { const [n, f] = T[i]; let r; try { r = S(f()); } catch (e) { r = '!' + e.name + ': ' + e.message; } return n + '=' + r; }
export function probe() { const out = []; for (let i = 0; i < T.length; i++) { out.push(run(i)); } return out.join('\n'); }
function F(x) { this.a = x; } F.k = 5; F.arrow = () => 'ar'; F.make = (x) => new F(x); F.self = function () { return this === D ? 'D' : typeof this; }; F.many = (...xs) => xs.length;
class D extends F { static own() { return 'own' + this.arrow(); } static arrow2() { return 'a2'; } }
const early = () => D2.arrow(); function F2() {} F2.arrow = () => 'late'; class D2 extends F2 {}
t('n1', () => { function A(x) { this.g = x; } class H extends A { } return [new H(2).g, H.name, A.name]; });
t('n2', () => { function A(x, y) { this.g = x + y; } A.s = () => 'st'; class H extends A { } return [new H(2, 3).g, H.s(), A.name, A.length]; });
t('n4', () => { const r = []; for (const n of [1, 2]) { const f = () => { function A() { this.n = n; } class H extends A { } return new H().n; }; r.push(f()); } return r; });
t('n5', () => { { const f = () => { function A() { this.v = 'x'; } class H extends A { } return new H().v; }; const g = () => { function A() { this.v = 'y'; } class H extends A { } return new H().v + A.name; }; return f() + g(); } });
t('n7', () => { function A() { } class H extends A { constructor() { super(); this.z = 1; } m() { return 'm' + this.z; } } return new H().m() + (new H() instanceof A); });

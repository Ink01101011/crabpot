const T = [];
const S = (v) => typeof v === 'string' ? v : v === undefined ? 'undefined' : JSON.stringify(v);
const t = (n, f) => { T.push([n, f]); };
function run(i) { const [n, f] = T[i]; let r; try { r = S(f()); } catch (e) { r = '!' + e.name + ': ' + e.message; } return n + '=' + r; }
export function probe() { const out = []; for (let i = 0; i < T.length; i++) { out.push(run(i)); } return out.join('\n'); }
function F(x) { this.a = x; } F.k = 5; F.arrow = () => 'ar'; F.make = (x) => new F(x); F.self = function () { return this === D ? 'D' : typeof this; }; F.many = (...xs) => xs.length;
class D extends F { static own() { return 'own' + this.arrow(); } static arrow2() { return 'a2'; } }
const early = () => D2.arrow(); function F2() {} F2.arrow = () => 'late'; class D2 extends F2 {}
t('call', () => D.arrow());
t('make', () => D.make(3).a);
t('self', () => D.self());
t('own', () => D.own());
t('field', () => D.arrow2());
t('many', () => D.many(1, 2, 3) + D.many(...[1, 2]));
t('early', () => early());
t('missing', () => D.nope());
t('notfn', () => D.k());
t('override', () => { F.arrow = () => 'changed'; return D.arrow(); });
t('expando', () => { D.extra = (x) => x + 1; return D.extra(1); });
t('name', () => D.name + new D(1).constructor.name);

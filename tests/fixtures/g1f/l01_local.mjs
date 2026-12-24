const T = [];
const S = (v) => typeof v === 'string' ? v : v === undefined ? 'undefined' : JSON.stringify(v);
const t = (n, f) => { T.push([n, f]); };
function run(i) { const [n, f] = T[i]; let r; try { r = S(f()); } catch (e) { r = '!' + e.name + ': ' + e.message; } return n + '=' + r; }
export function probe() { const out = []; for (let i = 0; i < T.length; i++) { out.push(run(i)); } return out.join('\n'); }
t('decl', () => { class L { v = 1; } return L().v; });
t('ctor', () => { class L { constructor(a) { this.a = a; } } return L(1).a; });
t('self', () => { class L { mk() { return L().v; } v = 2; } return new L().mk(); });
t('selfstatic', () => { class L { static mk() { return L().v; } v = 2; } return L.mk(); });
t('args', () => { const log = []; class L { constructor() { log.push('made'); } } try { L(log.push('arg')); } catch (e) { log.push(e.name); } return log; });
t('closure', () => { class L {} const g = () => L(); return g(); });
t('before', () => { const g = () => L(); class L { v = 4; } return g(); });
t('alias', () => { class L {} const k = L; return k(); });
t('ret', () => { const mk = () => { class L { v = 1; } return L; }; const K = mk(); return K().v; });
t('expr', () => { const K = class { v = 1; }; return K().v; });
t('derived', () => { class A {} class B extends A {} return B(); });
t('err', () => { class E extends Error {} return E('m').message; });
t('newok', () => { class L { v = 3; } return new L().v; });
t('loop', () => { const r = []; for (let i = 0; i < 3; i++) { class L { v = i; } try { r.push(L().v); } catch (e) { r.push(new L().v); } } return r; });
t('blocks', () => { const r = []; { class L { v = 1; } try { L(); } catch (e) { r.push(e.message); } } { const L = (x) => x; r.push(L(2)); } return r; });
t('shadow', () => { class L {} const g = (L) => L(3); return g((x) => x + 1); });
t('rec', () => { const g = (n) => { class L { v = n; } if (n) return g(n - 1); return L().v; }; return g(2); });
t('func', () => { function mk() { class L {} return L(); } return mk(); });
t('inst', () => { class L {} let r; try { r = L(); } catch (e) { r = e; } return [r instanceof L, r instanceof TypeError]; });
t('noargs', () => { class L { constructor(a = 5) { this.a = a; } } return L().a; });
t('spread', () => { class L {} return L(...[1, 2]); });

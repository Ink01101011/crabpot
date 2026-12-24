const T = [];
const S = (v) => typeof v === 'string' ? v : v === undefined ? 'undefined' : JSON.stringify(v);
const t = (n, f) => { T.push([n, f]); };
function run(i) { const [n, f] = T[i]; let r; try { r = S(f()); } catch (e) { r = '!' + e.name + ': ' + e.message; } return n + '=' + r; }
export function probe() { const out = []; for (let i = 0; i < T.length; i++) { out.push(run(i)); } return out.join('\n'); }
function h(Reflect) { return Reflect; }
t('decl', () => { class L { v = 1; } return L().v; });
t('expr', () => { const K = class { v = 1; }; return K().v; });
t('alias', () => { class L {} const k = L; return k(); });
t('ok', () => { const g = (f) => f(2); return g((x) => x + h(1)); });

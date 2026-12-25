const T = [];
const S = (v) => typeof v === 'string' ? v : v === undefined ? 'undefined' : JSON.stringify(v);
const t = (n, f) => { T.push([n, f]); };
function run(i) { const [n, f] = T[i]; let r; try { r = S(f()); } catch (e) { r = '!' + e.name + ': ' + e.message; } return n + '=' + r; }
export function probe() { const out = []; for (let i = 0; i < T.length; i++) { out.push(run(i)); } return out.join('\n'); }
const Y = Symbol('y');
t('param', () => { const g = (o, k) => { o[k]++; return o; }; const q = { b: 1 }; g(q, Y); g(q, 'b'); return [String(q[Y]), q.b]; });

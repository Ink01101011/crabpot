const T = [];
const S = (v) => typeof v === 'string' ? v : v === undefined ? 'undefined' : JSON.stringify(v);
const t = (n, f) => { T.push([n, f]); };
function run(i) { const [n, f] = T[i]; let r; try { r = S(f()); } catch (e) { r = '!' + e.name + ': ' + e.message; } return n + '=' + r; }
export function probe() { const out = []; for (let i = 0; i < T.length; i++) { out.push(run(i)); } return out.join('\n'); }
const Y = Symbol('y');
t('loop', () => { const r = []; for (const k of ['a', Y, 'b']) { const o = { a: 1 }; o[k]++; [o[k]] = [o[k]]; r.push(String(o[k])); } return r; });

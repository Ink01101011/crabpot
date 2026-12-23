const T = [];
const S = (v) => typeof v === 'string' ? v : v === undefined ? 'undefined' : JSON.stringify(v);
const t = (n, f) => { T.push([n, f]); };
function run(i) { const [n, f] = T[i]; let r; try { r = S(f()); } catch (e) { r = '!' + e.name + ': ' + e.message; } return n + '=' + r; }
export function probe() { const out = []; for (let i = 0; i < T.length; i++) { out.push(run(i)); } return out.join('\n'); }
class C { constructor(x) { this.x = x; } }
t('argset', () => { let f = C; const g = () => f((f = (x) => 'late')); return g(); });
t('swap', () => { let f = C; const swap = () => { f = String; return 1; }; return f(swap()); });
t('two', () => { let f = C; return f(f = 1, f = null); });
t('undef', () => { let f = C; return f(f = undefined); });
t('good', () => { let f = String; const swap = () => { f = C; return 1; }; return f(swap()); });
t('param', () => { const g = (f) => f(f = Number, 3); return g(C); });
t('loop', () => { const out = []; for (const K of [C, String, C]) { let f = K; try { out.push(f((f = (x) => 'late', 7))); } catch (e) { out.push(e.message); } } return out; });
t('rec', () => { const g = (f, n) => n ? g(f, n - 1) : f(f = 5); return g(C, 3); });
t('nested', () => { let f = C; let h = C; return f(h(f = String)); });
t('argthrow', () => { let f = C; const boom = () => { throw new RangeError('arg'); }; return f(boom()); });
t('spread', () => { let f = C; const xs = [1, 2]; return f(...xs, f = String); });
t('caught', () => { let f = C; let n = 0; try { f((n++, f = null)); } catch (e) { return [n, e instanceof TypeError, f]; } });
t('alias', () => { let f = C; const k = f; try { return f(f = 1); } catch (e) { return [e.message, k === C, f]; } });

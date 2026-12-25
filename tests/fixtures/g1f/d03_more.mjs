const T = [];
const S = (v) => typeof v === 'string' ? v : v === undefined ? 'undefined' : JSON.stringify(v);
const t = (n, f) => { T.push([n, f]); };
function run(i) { const [n, f] = T[i]; let r; try { r = S(f()); } catch (e) { r = '!' + e.name + ': ' + e.message; } return n + '=' + r; }
export function probe() { const out = []; for (let i = 0; i < T.length; i++) { out.push(run(i)); } return out.join('\n'); }
const x = 'mod';
t('objm', () => { const x = 'outer'; const o = { m(g = () => x) { var x = 'inner'; return g() + x; } }; return o.m(); });
t('fexpr', () => { const x = 'outer'; const f = function (g = () => x) { var x = 'inner'; return g() + x; }; return f(); });
t('two', () => { const x = 'a', y = 'b'; const f = (g = () => x, h = () => y) => { var x = 1; let y = 2; return [g(), h(), x, y]; }; return f(); });
t('deep', () => { const x = 'outer'; const f = (g = (h = () => x) => { var x = 'mid'; return h() + x; }) => { var x = 'inner'; return g() + x; }; return f(); });
t('sib', () => { const x = 'outer'; const f = (g = () => x) => { const r = []; { let x = 1; r.push(() => x); } { let x = 2; r.push(() => x); } return [g(), ...r.map((k) => k())]; }; return f(); });
t('loopc', () => { const x = 'outer'; const f = (g = () => x) => { const r = []; for (let x = 0; x < 3; x++) { r.push(() => x); } return [g(), ...r.map((k) => k())]; }; return f(); });
t('assign', () => { const x = 'outer'; const f = (g = () => x) => { var x = 1; x++; x += 2; [x] = [x + 1]; return [g(), x]; }; return f(); });
t('modf', () => { function f(g = () => x) { var x = 1; x++; return [g(), x]; } return f(); });
t('swc', () => { const x = 'outer'; const f = (n, g = () => x) => { switch (n) { case 1: let x = 'c'; return g() + x; default: return g(); } }; return [f(1), f(2)]; });
t('tern', () => { const x = 'outer'; const f = (n, a = n ? x : 'no') => { let x = 'i'; return a + x; }; return [f(1), f(0)]; });
t('tpl', () => { const x = 'outer'; const f = (a = `<${x}>`) => { let x = 'i'; return a + x; }; return f(); });
t('obj', () => { const x = 'outer'; const f = (a = { x }) => { let x = 'i'; return a.x + x; }; return f(); });
t('call', () => { const mk = () => 'o'; const f = (a = mk()) => { const mk = 'i'; return a + mk; }; return f(); });
t('cls', () => { class K { v = 1; } const f = (a = new K()) => { class K { v = 2; } return [a.v, new K().v]; }; return f(); });
t('rest', () => { const x = 'outer'; const f = (g = () => x, ...r) => { var x = r.length; return g() + x; }; return f(undefined, 1, 2); });
t('args', () => { const x = 'outer'; function f(g = () => x) { var x = arguments.length; return g() + x; } return f(undefined, 1); });
t('thisd', () => { const x = 'outer'; class M { v = 5; m(g = () => this.v + x) { var x = 'i'; return g() + x; } } return new M().m(); });
t('recself', () => { const f = (n, g = () => f(0, () => 'z')) => { var f = 1; return n ? g() + f : 'b' + f; }; return f(1); });
t('catchp', () => { const e = 'outer'; const f = (g = () => e) => { try { throw new Error('q'); } catch (e) { return g() + e.message; } }; return f(); });
t('catchd', () => { const e = 'outer'; const f = (g = () => e) => { try { throw new Error('q'); } catch (e) { } return g(); }; return f(); });
t('tdz', () => { const x = 'outer'; const f = (g = () => x) => { const r = g(); try { x; } catch (q) { return r + q.name; } let x = 1; return x; }; return f(); });

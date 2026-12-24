function u01() { const q = { toString() { return 42; } }; return [q.toString() == '42', q.toString() == 42, 'x' + q.toString(), `<${q.toString()}>`, q.toString() + 'y', q.toString() != '']; }
function u02() { const q = { toString() { return 5; } }; let s = 'a'; s += q.toString(); const r = q; return [s, [q, r].find((x) => x.toString() == '5') === q, r.toString() == '6' ? 1 : 2]; }
function u03() { const g = (x) => x.toString() == '5'; const q = Object.freeze({ toString() { return 5; } }); return [g(q), g({ toString: () => 5 }), g(5), g('5'), g([5]), g({ toString() { return '5'; } })]; }
function u04() { const q = { toString() { return true; } }; return ['' + q.toString(), q.toString() == 'true' ? 'y' : 'n', `${q.toString()}`]; }
function u05() { const o = []; for (const n of [1, 2]) { const q = { toString() { return n; } }; o.push(q.toString() == '1', 'n' + q.toString()); } return o; }
function w01() { const x = { a: 1 }, q = { toString() { return x; } }; return [q.toString() === x, q.toString() ? 1 : 2, q.toString().a]; }
function w02() { const o = []; for (const v of [0, false, null, undefined, '', NaN, 5, 'a']) { const q = { toString() { return v; } }; o.push(q.toString() ? 1 : 2, q.toString() == v, q.toString() === v); } return o; }
function w03() { const q = { toString() { return 5; } }; return [q.toString() + 1, q.toString() * 2, `${q.toString()}`, typeof q.toString(), q.toString() ?? 'd', q.toString() || 'e', q.toString() === '5']; }
function w04() { const f = (z) => z.toString(); return [f({ toString() { return 7; } }) + 1, f(8) + 1, f('a') + 1, f([1, 2]) + 1, f({}) + 1, f(true) + 1, f(9n) + 1]; }
function w05() { const q = { toString: 5 }; try { return q.toString(); } catch (e) { return e instanceof TypeError; } }
function w06() { const q = { toString: 5, valueOf() { return 3; } }; const f = (z) => z.toString(); try { return f(q); } catch (e) { return e instanceof TypeError; } }
function w08() { const q = { toString() { return this.k + 1; }, k: 4 }; const r = q; r.k = 5; return [q.toString() == 6, r.toString() + 1]; }
function w09() { const q = { toString(a, b) { return [a, b]; } }; return [q.toString(1, 2)[1], q.toString().length, q.toString(3)[0] + 1]; }
function w10() { const q = { get toString() { return () => 2; } }; return q.toString() + 1; }
function w11() { const q = Object.create({ toString() { return 6; } }); return q.toString() + 1; }
function w13() { const q = { toString() { return 6; } }; const z = Object.create(q); return z.toString() == 6; }
function js(n, f) { try { const v = f(); return n + ' ' + (v === undefined ? 'undefined' : JSON.stringify(v)); } catch (e) { return n + ' THROW ' + e.name + ': ' + e.message; } }
export function probe() { return [js('u01', u01), js('u02', u02), js('u03', u03), js('u04', u04), js('u05', u05), js('w01', w01), js('w02', w02), js('w03', w03), js('w04', w04), js('w05', w05), js('w06', w06), js('w08', w08), js('w09', w09), js('w10', w10), js('w11', w11), js('w13', w13)].join('\n'); }

function u01() { const q = { toString() { return 42; } }; return [q.toString() == '42', q.toString() == 42, 'x' + q.toString(), `<${q.toString()}>`, q.toString() + 'y', q.toString() != '']; }
function u02() { const q = { toString() { return 5; } }; let s = 'a'; s += q.toString(); const r = q; return [s, [q, r].find((x) => x.toString() == '5') === q, r.toString() == '6' ? 1 : 2]; }
function u03() { const g = (x) => x.toString() == '5'; const q = Object.freeze({ toString() { return 5; } }); return [g(q), g({ toString: () => 5 }), g(5), g('5'), g([5]), g({ toString() { return '5'; } })]; }
function u05() { const o = []; for (const n of [1, 2]) { const q = { toString() { return n; } }; o.push(q.toString() == '1', 'n' + q.toString()); } return o; }
function js(n, f) { try { const v = f(); return n + ' ' + (v === undefined ? 'undefined' : JSON.stringify(v)); } catch (e) { return n + ' THROW ' + e.name + ': ' + e.message; } }
export function probe() { return [js('u01', u01), js('u02', u02), js('u03', u03), js('u05', u05)].join('\n'); }

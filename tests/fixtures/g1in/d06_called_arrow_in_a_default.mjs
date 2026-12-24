function f(o = { f: (() => b)() }, b = 2) { return o; }
function g(o = { f: (() => typeof b)() }, b = 2) { return o; }
function h(b = 2, o = { f: (() => b)() }) { return o; }
export function probe() { const r = []; for (const t of [() => f(), () => f(7), () => f(undefined, 3), () => g(), () => h(), () => h(5), () => h(5, 6)]) { try { r.push(t()); } catch (e) { r.push(e.name + ': ' + e.message); } } return JSON.stringify(r); }

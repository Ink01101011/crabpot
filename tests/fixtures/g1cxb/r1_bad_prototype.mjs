function P1() {} P1.prototype = 1; const arrow = () => 1; function P2() {} P2.prototype = undefined;
const id = (x) => x;
const t = (f) => { try { f(); return "ok"; } catch (e) { return e.name + ": " + e.message; } };
export function probe() { return JSON.stringify([t(() => { class C extends id(P1) {} return C; }), t(() => { class C extends id(P2) {} return C; }), t(() => { class C extends id(3) {} return C; })]); }

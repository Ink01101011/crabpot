const t = (f: any) => { try { return f(); } catch (e: any) { return e.name + ':' + e.message; } };
export function mk(): any { class L { static fn: any = function (this: any) { return this; }; static lit: any = { m() { return this; }, z: 1 }; static zz: any = function () { return (function (this: any) { return this; }).call(3); }; } return L; }
export function probe(): string { const L = mk(); const f = L.fn; return JSON.stringify([f.call(5), L.fn() === L, L.lit.m() === L.lit, L.lit.m().z, t(() => f() === undefined), L.zz(), [1].map(f, 7)]); }

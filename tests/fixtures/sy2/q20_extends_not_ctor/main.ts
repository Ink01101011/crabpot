const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
const notCtor = 5;
export function probe() { return t(() => { class X extends notCtor {} return 'no'; }); }

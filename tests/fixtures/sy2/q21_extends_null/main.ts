const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
class N extends null { }
export function probe() { return [typeof N, Object.getPrototypeOf(N.prototype) === null, t(() => new N())].join('|'); }

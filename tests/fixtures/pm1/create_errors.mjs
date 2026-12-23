const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
export function probe() { return [t(() => Object.create(1)), t(() => Object.create(undefined)), t(() => Object.create({}, null))].join('|'); }

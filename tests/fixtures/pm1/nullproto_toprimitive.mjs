const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
export function probe() { const o = Object.create(null); const l = { __proto__: null }; return [t(() => String(o)), t(() => l + ''), o.toString, l.__proto__].join('|'); }

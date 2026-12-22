export function probe() { const o = { __proto__: null, a: 1 }; return [JSON.stringify(o), JSON.stringify(Object.keys(o)), Object.getPrototypeOf(o) === null, 'toString' in o, o.a].join('|'); }

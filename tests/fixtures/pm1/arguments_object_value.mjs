function f() { return arguments; }
export function probe() { const a = f('p', 'q'); return [typeof a, Array.isArray(a), JSON.stringify(Object.keys(a)), JSON.stringify(a), a.length, Object.prototype.toString.call(a)].join('|'); }

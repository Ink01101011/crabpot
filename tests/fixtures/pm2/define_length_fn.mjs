function f(a, b) {}
Object.defineProperty(f, 'length', { value: 9 });
export function probe() { return [f.length, JSON.stringify(Object.keys(f))].join('|'); }

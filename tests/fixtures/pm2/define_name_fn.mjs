function f(a) { return a; }
Object.defineProperty(f, 'name', { value: 'Renamed' });
export function probe() { const d = Object.getOwnPropertyDescriptor(f, 'name'); return [f.name, d.writable, d.enumerable, d.configurable, JSON.stringify(Object.keys(f)), String(f).slice(0, 10)].join('|'); }

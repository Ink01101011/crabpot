function T() {}
Object.defineProperty(T, Symbol.hasInstance, { value: (x) => (x && x.kind) || 0 });
export function probe() { return [({ kind: 'yes' }) instanceof T, ({}) instanceof T, 5 instanceof T, typeof (({ kind: 1 }) instanceof T)].join('|'); }

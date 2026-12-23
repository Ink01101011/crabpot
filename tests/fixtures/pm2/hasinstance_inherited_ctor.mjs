function T() {}
Object.defineProperty(T, Symbol.hasInstance, { value: function (v) { return this === T && v === 1; } });
export function probe() { return [1 instanceof T, 2 instanceof T].join('|'); }

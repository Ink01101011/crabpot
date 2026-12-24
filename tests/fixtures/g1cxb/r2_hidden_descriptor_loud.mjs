export function probe() { const a = [1]; Object.defineProperty(a, "h", { value: 5 }); return JSON.stringify([a.h, Object.keys(a)]); }

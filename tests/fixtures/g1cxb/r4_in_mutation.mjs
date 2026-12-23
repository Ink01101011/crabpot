const has = (k, o) => k in o;
export function probe() { const r = []; const a = [1]; const b = a; for (const k of ["1", "x", "map", 0]) { r.push(has(k, a)); b.push(2); r.push(has(k, a)); } a.length = 0; r.push(has(0, b), has("length", b), Reflect.has(a, "x"), Reflect.has(a, "at")); return JSON.stringify(r); }

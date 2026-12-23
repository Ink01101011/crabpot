const t = (f) => { try { return f(); } catch (e) { return e.name + ": " + e.message; } };
export function probe() { const a = [1]; a.tag = 1; const r = [Object.getOwnPropertyDescriptor(a, "tag"), Object.getOwnPropertyDescriptor(a, "no") === undefined, a.propertyIsEnumerable("tag")];
  Object.defineProperty(a, "q", { value: 5, writable: true, enumerable: true, configurable: true }); Object.defineProperty(a, "tag", { value: 6 }); Reflect.defineProperty(a, "w", { value: 1, writable: true, enumerable: true, configurable: true }); r.push(a.q, a.tag, a.w, Object.keys(a), Reflect.set(a, "tag", 9), a.tag, Reflect.get(a, "tag"), Reflect.has(a, "tag"));
  return JSON.stringify(r); }

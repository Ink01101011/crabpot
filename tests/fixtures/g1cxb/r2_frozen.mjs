const t = (f) => { try { return f(); } catch (e) { return e.name + ": " + e.message; } };
export function probe() { const a = [1]; a.tag = 1; Object.freeze(a); const b = Object.freeze([2]);
  return JSON.stringify([t(() => { a.tag = 2; }), t(() => { a.zz = 2; }), t(() => { b.tag = 2; }), a.tag, Object.isFrozen(a), Object.getOwnPropertyDescriptor(a, "tag"), Object.keys(a), Reflect.set(a, "tag", 5), a.tag]); }

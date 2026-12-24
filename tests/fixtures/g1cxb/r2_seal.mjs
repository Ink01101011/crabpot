const t = (f) => { try { return f(); } catch (e) { return e.name + ": " + e.message; } };
export function probe() { const a = [1]; a.tag = 1; const b = [2]; return JSON.stringify([Object.isFrozen(a), Object.isExtensible(a), t(() => { Object.preventExtensions(b); b.tag = 1; return Object.keys(b); }), t(() => { Object.seal(a); a.zz = 1; return Object.keys(a); })]); }

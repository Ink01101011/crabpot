function C(def) { this.def = def; }
const members = { size() { return this.def.length; }, first() { return this.def[0]; } };
for (const k of Object.keys(members)) C.prototype[k] = members[k];
export function probe() { const c = new C([4, 5]); return [c.size(), c.first(), JSON.stringify(Object.keys(c)), 'size' in c].join('|'); }

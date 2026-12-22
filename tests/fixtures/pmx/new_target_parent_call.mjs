function Parent() { this.t = String(new.target === undefined); }
function Child() { Parent.call(this); this.c = new.target === Child; }
export function probe() { const c = new Child(); const p = new Parent(); return `${c.t}|${c.c}|${p.t}`; }

class K {}
function F() {}
export function probe() { const k = new K(); const f = new F(); return [k instanceof F, f instanceof K, k instanceof K, f instanceof F].join('|'); }

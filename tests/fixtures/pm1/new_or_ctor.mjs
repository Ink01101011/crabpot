function A() { this.k = 'A'; }
function B() { this.k = 'B'; }
const none = undefined;
export function probe() { const x = new (none || B)(); const y = new (A || B)(); const z = new (false ? A : B)(); return [x.k, y.k, z.k, x instanceof B, y instanceof A].join('|'); }

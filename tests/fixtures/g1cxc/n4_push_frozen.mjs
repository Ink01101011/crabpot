export function probe() { const o = Object.freeze({ d: [], push(v) { this.d.push(v); return this.d.length; } }); return [o.push(4), o.push(5), o.d.join()].join('|'); }

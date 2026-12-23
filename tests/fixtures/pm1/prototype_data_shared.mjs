function F() {}
F.prototype.list = [];
export function probe() { const a = new F(); const b = new F(); a.list.push(1); return [b.list.length, a.list === b.list, Object.hasOwn(a, 'list')].join('|'); }

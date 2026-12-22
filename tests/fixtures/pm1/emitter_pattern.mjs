function Emitter() { this.events = Object.create(null); this.count = 0; }
Emitter.prototype.on = function (type, fn) { const list = this.events[type] || (this.events[type] = []); list.push(fn); this.count++; return this; };
Emitter.prototype.emit = function (type, ...args) { const list = this.events[type]; if (!list) return false; for (const fn of list.slice()) fn.apply(this, args); return true; };
Emitter.prototype.off = function (type, fn) { const list = this.events[type]; if (!list) return this; const i = list.indexOf(fn); if (i >= 0) list.splice(i, 1); return this; };
const out = [];
let em = null;
function h(x) { out.push('h' + x + (this === em)); }
export function probe() { const e = new Emitter(); em = e; e.on('a', h); e.on('a', (x) => out.push('o' + x)); e.emit('a', 1); e.off('a', h); e.emit('a', 2); const r = e.emit('a', 3); return [out.join(','), r, e.emit('zz'), e.count].join('|'); }

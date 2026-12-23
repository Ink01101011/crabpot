function Small() { this.data = []; this.size = 0; }
Small.prototype.set = function (k, v) { this.data.push([k, v]); this.size = this.data.length; return this; };
Small.prototype.get = function (k) { const e = this.data.find((p) => p[0] === k); return e && e[1]; };
function Big() { this.map = new Map(); this.size = 0; }
Big.prototype.set = function (k, v) { this.map.set(k, v); this.size = this.map.size; return this; };
Big.prototype.get = function (k) { return this.map.get(k); };
function Stack() { this.inner = new Small(); this.size = 0; }
Stack.prototype.set = function (k, v) { let d = this.inner; if (d instanceof Small) { if (d.size < 200) { d.set(k, v); this.size = d.size; return this; } const b = new Big(); for (const [a, c] of d.data) b.set(a, c); this.inner = d = b; } d.set(k, v); this.size = d.size; return this; };
Stack.prototype.get = function (k) { return this.inner.get(k); };
export function probe() { const s = new Stack(); for (let i = 0; i < 250; i++) s.set('k' + i, i); return [s.size, s.get('k3'), s.get('k240'), s.inner instanceof Big, s.inner instanceof Small].join('|'); }

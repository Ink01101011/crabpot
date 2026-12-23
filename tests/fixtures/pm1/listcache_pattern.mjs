function ListCache(entries) { let i = -1; const n = entries == null ? 0 : entries.length; this.clear(); while (++i < n) { const e = entries[i]; this.set(e[0], e[1]); } }
ListCache.prototype.clear = function () { this.__data__ = []; this.size = 0; };
ListCache.prototype.set = function (k, v) { this.__data__.push([k, v]); ++this.size; return this; };
ListCache.prototype.get = function (k) { const e = this.__data__.find((p) => p[0] === k); return e && e[1]; };
ListCache.prototype.has = function (k) { return this.__data__.some((p) => p[0] === k); };
export function probe() { const c = new ListCache([['a', 1], ['b', 2]]); return [c.size, c.get('b'), JSON.stringify(Object.keys(c)), c.set('c', 3) === c, c.has('c'), c.has('z'), 'set' in c, Object.hasOwn(c, 'set')].join('|'); }

export function probe() {
  const out = [];
  const put = (f) => { try { out.push(JSON.stringify(f())); } catch (e) { out.push(`${e.name}: ${e.message}`); } };
  class Doc { version = 1; tags = ['a']; none = undefined; #secret = 2; get size() { return 1; } }
  class Late extends Doc { late = null; toJSON(k) { return { k, v: this.version }; } }
  put(() => JSON.stringify({ a: 1 }, function (k, v) { return this === undefined ? 'undef' : v; }));
  put(() => JSON.stringify({ a: 1 }, function (k, v) { return typeof this === 'object' && k ? 'obj' : v; }));
  put(() => JSON.stringify([3, 1], function (k, v) { return Array.isArray(this) ? this.length + v : v; }));
  put(() => { const seen = []; JSON.stringify({ a: { b: 1 } }, function (k, v) { seen.push(Object.keys(this)); return v; }); return seen; });
  put(() => JSON.stringify({ when: new Date(0) }, function (k, v) { return this[k] instanceof Date ? this[k].getTime() : v; }));
  put(() => JSON.stringify({ a: 1, b: 2 }, function (k, v) { if (k === 'a') this.b = 9; return v; }));
  put(() => JSON.stringify(5, function (k, v) { return `${Object.keys(this).length}|${this['']}|${v}`; }));
  put(() => JSON.stringify({ a: 1 }, function (k) { return k ? this.tag : { a: 1 }; }.bind({ tag: 'bound' })));
  put(() => JSON.stringify({ a: 1, b: 2 }, (k) => (k === 'a' ? undefined : k === '' ? { a: 1, b: 2 } : k)));
  put(() => JSON.stringify({ d: new Doc() }, null, 2));
  put(() => JSON.stringify([new Doc(), new Late()], (k, v) => (v instanceof Doc ? v : v), 1));
  put(() => JSON.stringify(new Doc(), function (k, v) { return this instanceof Doc && k === 'version' ? 'own' : v; }));
  return out.join('\n');
}

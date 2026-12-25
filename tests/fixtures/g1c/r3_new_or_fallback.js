// J105-G1C row 3: lodash `new (Map || ListCache)`: the callee is an expression whose value is a builtin
// constructor, or a function constructor when the builtin is missing.
function ListCache() { this.size = 0; }
ListCache.prototype.kind = 'list';
function pick(has) { return has ? Map : undefined; }
export function probe() {
  var a = new (pick(true) || ListCache)();
  var b = new (pick(false) || ListCache)();
  a.set('x', 1);
  return JSON.stringify([a instanceof Map, a.size, b instanceof ListCache, b.kind, b.size]);
}

function ListCache(this: any, entries?: unknown[]) { this.items = entries ? entries.slice() : []; this.size = this.items.length; }
function MapCache(this: any, pairs: unknown[]) { this.pairs = pairs; this.size = pairs.length; }
function Stack(this: any, entries?: unknown[]) {
  var data = this.__data__ = new (ListCache as any)(entries);
  this.size = data.size;
}
function stackSet(this: any, key: string, value: unknown) {
  var data = this.__data__;
  if (data instanceof (ListCache as any)) {
    var pairs = data.items;
    if (pairs.length < 2) { pairs.push([key, value]); this.size = ++data.size; return this; }
    data = this.__data__ = new (MapCache as any)(pairs);
  }
  this.size = data.size;
  return this;
}
Stack.prototype.set = stackSet;
export function probe(): string {
  const s: any = new (Stack as any)([['a', 1]]);
  s.set('b', 2).set('c', 3);
  return JSON.stringify([s.size, Object.keys(s), s.__data__ instanceof (MapCache as any), s.__data__.size]);
}

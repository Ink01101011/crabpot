// J105-EX1 row 2: `this.k = v` used as a value (the lodash `Stack` shape `var data = this._data =
// new X()`): the value assigned, one object, never a re-read.
class Box {
  _data: any = null;
  size = 0;
  constructor(entries: number[]) {
    var data = this._data = { entries, size: entries.length };
    this.size = data.size;
  }
  reset(entries: number[]) {
    const fresh = (this._data = { entries, size: entries.length });
    return fresh === this._data;
  }
}
export function probe(): string {
  const b = new Box([1, 2, 3]);
  const same = b.reset([4]);
  return [b.size, JSON.stringify(b._data), same].join(",");
}

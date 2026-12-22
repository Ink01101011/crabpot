// J105-EX1 row 2: chained member assignments as values: targets evaluated left to right, written
// right to left, a getter on the way read once per mention.
class Chain {
  a = 0;
  b = 0;
  reads = 0;
  inner: any = { x: 0, y: 0 };
  get box() {
    this.reads++;
    return this.inner;
  }
  run() {
    this.a = this.b = 5;
    const v = (this.a = this.b = 7);
    const w = (this.box.x = this.box.y = 9);
    return [this.a, this.b, v, w, this.inner.x, this.inner.y, this.reads].join(",");
  }
}
export function probe(): string {
  return new Chain().run();
}

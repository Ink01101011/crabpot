function same(a: any, b: any): boolean {
  if (a === b) return true;
  if (a && b && a.constructor === b.constructor) {
    if (Object.getPrototypeOf(a) !== Object.getPrototypeOf(b)) return false;
    const ka = Object.keys(a);
    const kb = Object.keys(b);
    if (ka.length !== kb.length) return false;
    for (const k of ka) {
      if (!Object.prototype.hasOwnProperty.call(b, k) || a[k] !== b[k]) return false;
    }
    return true;
  }
  return false;
}
export function probe(): string {
  class Point {
    x: number;
    y: number;
    constructor(x: number, y: number = 0) {
      this.x = x;
      this.y = y;
    }
  }
  class Other {
    x = 1;
    y = 0;
  }
  return [
    same(new Point(1), new Point(1, 0)),
    same(new Point(1), new Point(2)),
    same(new Point(1), new Other()),
    Object.keys(new Point(3, 4)).join(','),
  ].join(' ');
}

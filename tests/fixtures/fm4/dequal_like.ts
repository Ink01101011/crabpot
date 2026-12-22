function same(a: any, b: any): boolean {
  if (a === b) return true;
  let ctor;
  if (a && b && (ctor = a.constructor) === b.constructor) {
    if (ctor === Date) return a.getTime() === b.getTime();
    if (ctor === RegExp) return a.toString() === b.toString();
    if (ctor === Array) return a.length === b.length && a.every((x: any, i: number) => same(x, b[i]));
    if (ctor === Map) return a.size === b.size;
    if (ctor === Object) return Object.keys(a).length === Object.keys(b).length && Object.keys(a).every((k) => same(a[k], b[k]));
  }
  return false;
}
export function probe(): string {
  return [same(new Date(1), new Date(1)), same(new Date(1), 1), same(/a/g, /a/g), same(/a/, 'a'), same(new Map(), {}),
    same([1, [2]], [1, [2]]), same({ a: [1] }, { a: [1] }), same({ a: 1 }, { a: 2 })].join(',');
}

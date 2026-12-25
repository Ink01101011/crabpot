export function probe(): string {
  const p: any = Object.getPrototypeOf([1]);
  const arr = [1, 2, 3, 4];
  const removed = p.splice.call(arr, 1, 2);
  return [p.slice === Array.prototype.slice, removed.join(), arr.join(), typeof p.map, String(p.foo), p.push === [].push].join(" ");
}

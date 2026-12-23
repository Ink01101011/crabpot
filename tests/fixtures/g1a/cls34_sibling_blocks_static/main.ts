export function probe(): string {
  const fs: Array<() => number> = [];
  { class A { static s() { return 1; } } fs.push(() => A.s()); }
  { class A { static s() { return 2; } } fs.push(() => A.s()); }
  return fs.map((f) => f()).join(",");
}

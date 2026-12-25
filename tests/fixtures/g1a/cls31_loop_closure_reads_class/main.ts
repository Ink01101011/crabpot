export function probe(): string {
  const fs: Array<() => any> = [];
  for (const t of ["a", "b", "c"]) {
    class K { v() { return t; } }
    fs.push(() => K);
  }
  return fs.map((f) => new (f())().v()).join(",");
}

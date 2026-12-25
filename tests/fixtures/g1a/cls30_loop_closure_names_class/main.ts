export function probe(): string {
  const fs: Array<() => string> = [];
  for (const t of ["a", "b", "c"]) {
    class K { v() { return t; } }
    fs.push(() => new K().v());
  }
  return fs.map((f) => f()).join(",");
}

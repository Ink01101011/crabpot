export function probe(): string {
  const fs: Array<() => string> = [];
  for (const t of ["a", "b", "c"]) {
    class K { static s() { return "k" + t; } }
    fs.push(() => K.s());
  }
  return fs.map((f) => f()).join(",");
}

export function probe(): string {
  const fs: Array<() => string> = [];
  for (const a of ["x", "y"]) {
    for (const b of [1, 2]) {
      class K { v() { return a + b; } }
      fs.push(() => new K().v());
    }
  }
  return fs.map((f) => f()).join(",");
}

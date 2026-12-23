export function probe(): string {
  const fs: Array<() => string> = [];
  for (const t of ["a", "b"]) {
    const f = () => new K().v();
    class K { v() { return t; } }
    fs.push(f);
  }
  return fs.map((f) => f()).join(",");
}

export function probe(): string {
  const fs: Array<() => number> = [];
  {
    class A { v() { return 1; } }
    fs.push(() => new A().v());
  }
  {
    class A { v() { return 2; } }
    fs.push(() => new A().v());
  }
  return fs.map((f) => f()).join(",");
}

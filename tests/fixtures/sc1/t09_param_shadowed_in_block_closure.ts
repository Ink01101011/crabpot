function f(x: number): Array<() => number> {
  const fs: Array<() => number> = [() => x]
  {
    const x = 50
    fs.push(() => x)
  }
  x = 7
  return fs
}
export function probe(): string { return JSON.stringify(f(1).map((g) => g())) }

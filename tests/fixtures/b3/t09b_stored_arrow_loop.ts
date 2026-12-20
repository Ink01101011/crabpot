export function probe(): string {
  const fs: Array<() => number> = [];
  for (const x of [1, 2, 3]) {
    fs.push(() => x);
  }
  return JSON.stringify(fs.map((f) => f()));
}

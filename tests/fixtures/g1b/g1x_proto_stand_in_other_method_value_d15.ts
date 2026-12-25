export function probe(): string {
  const p: any = Object.getPrototypeOf([]);
  const m = p.map;
  return m.call([1, 2], (x: number) => x + 1).join();
}

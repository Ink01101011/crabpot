export function probe(): string {
  const a = [1, , 3];
  return String(a.some((x) => x === undefined));
}

export function probe(): string {
  const a: (number | undefined)[] = [1, , 3];
  return JSON.stringify(a.filter((x) => x !== 2));
}

export function probe(): string {
  return JSON.stringify([1, , 3].map((x) => x));
}

function hexLen(xs: number[], format: string): string {
  return format + xs.length.toString(16);
}
export function probe(): string {
  return JSON.stringify([hexLen([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11], 'n=')]);
}

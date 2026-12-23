export function probe(): string {
  const xs = [1];
  const a = [...xs, , 2];
  return String(a.length);
}

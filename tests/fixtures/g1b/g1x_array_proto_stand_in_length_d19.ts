export function probe(): string {
  const p: any = Object.getPrototypeOf([]);
  return String(p.length);
}

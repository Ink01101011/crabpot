export function probe(): string {
  const p: any = Object.getPrototypeOf([]);
  return String(p.hasOwnProperty === Object.prototype.hasOwnProperty);
}

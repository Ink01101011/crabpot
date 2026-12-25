export function probe(): string {
  const p: any = Object.getPrototypeOf([]);
  return [p === Array.prototype, typeof p.splice, typeof p.slice].join(" ");
}

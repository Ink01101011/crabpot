export function probe(): string {
  const p: any = Object.getPrototypeOf(new Map());
  return [typeof p.get, String(p.nope)].join(" ");
}

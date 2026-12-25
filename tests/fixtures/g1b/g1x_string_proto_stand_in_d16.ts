export function probe(): string {
  const p: any = Object.getPrototypeOf("abc");
  return [typeof p.slice, typeof p.toUpperCase, String(p.nope)].join(" ");
}

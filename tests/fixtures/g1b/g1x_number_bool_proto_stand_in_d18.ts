export function probe(): string {
  const n: any = Object.getPrototypeOf(5);
  const b: any = Object.getPrototypeOf(true);
  return [typeof n.toFixed, String(n.nope), typeof b.valueOf, String(b.nope)].join(" ");
}

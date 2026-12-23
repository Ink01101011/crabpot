export function probe(): string {
  const o: any = { get x() { return super.toString; } };
  return typeof o.x;
}

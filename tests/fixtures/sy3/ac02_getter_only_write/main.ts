export function probe(): string {
  const o: any = { get x() { return 1; } };
  try { o.x = 2; return 'no throw ' + o.x; } catch (e: any) { return e.name + ': ' + e.message; }
}

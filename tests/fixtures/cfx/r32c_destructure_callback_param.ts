// J105-CFX: an array-pattern parameter of an inline callback given a value that does not iterate.
function m(f: () => string): string {
  try { return f(); } catch (e) { return (e as Error).name + ":" + (e as Error).message; }
}
export function probe(): string {
  const rows: any[] = [["a", 1], null];
  const nums: any[] = [7];
  return [
    m(() => rows.map(([k, v]) => String(k) + String(v)).join(";")),
    m(() => nums.map(([k]) => String(k)).join(";")),
    m(() => [undefined as any].map(([k]) => String(k)).join(";")),
  ].join(" | ");
}

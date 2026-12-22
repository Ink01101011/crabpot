function mk(): unknown { return 5; }
const obj = { items: { a: 1 } as unknown };
export function probe(): string {
  let x: unknown;
  const r: string[] = [];
  try { for (x of mk() as any) {} } catch (e) { r.push((e as Error).message); }
  try { for (x of (obj as any)["items"]) {} } catch (e) { r.push((e as Error).message); }
  try { for (x of 5 as any) {} } catch (e) { r.push((e as Error).message); }
  return r.join(" | ");
}

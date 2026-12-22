// J105-CFX (found while probing m2): a const-head for-of over a plain object typed any.
export function probe(): string {
  const r: string[] = [];
  const o: any = { a: 1 };
  try { for (const y of o) { r.push(String(y)); } } catch (e) { r.push((e as Error).message); }
  return r.join("|");
}

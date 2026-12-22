function m(f: () => void): string {
  try { f(); return "ok"; } catch (e) { return (e as Error).name + ":" + (e as Error).message; }
}
const obj = { items: { a: 1 } as unknown };
function mk(): unknown { return 5; }
export function probe(): string {
  let x: unknown;
  const n: unknown = null;
  const u: unknown = undefined;
  return [
    m(() => { for (x of (true as any)) {} }),
  ].join(" | ");
}

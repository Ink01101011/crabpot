// J105-CFX: V8's text when a for-of operand that is a literal does not iterate (V8 prints the literal's value).
function m(f: () => void): string {
  try { f(); return "ok"; } catch (e) { return (e as Error).name + ":" + (e as Error).message; }
}
export function probe(): string {
  let x: unknown;
  return [
    m(() => { for (x of (true as any)) {} }),
    m(() => { for (x of (false as any)) {} }),
    m(() => { for (x of (5 as any)) {} }),
    m(() => { for (x of (1.5 as any)) {} }),
    m(() => { for (x of (1e3 as any)) {} }),
    m(() => { for (x of (0x10 as any)) {} }),
    m(() => { for (x of (1_000 as any)) {} }),
    m(() => { for (x of (-1 as any)) {} }),
    m(() => { for (x of (-(1) as any)) {} }),
    m(() => { for (x of (+2 as any)) {} }),
    m(() => { for (x of (-0 as any)) {} }),
    m(() => { for (x of (-1.5 as any)) {} }),
    m(() => { for (x of (0.1 as any)) {} }),
    m(() => { for (x of (0.000001 as any)) {} }),
    m(() => { for (x of (123456789012345680000 as any)) {} }),
    m(() => { for (x of (null as any)) {} }),
  ].join(" | ");
}

// J105-FM2b row 5: `Boolean` as a callback and called, and a member's value as a callback
// (`keys.sort(options.sort)`, `.sort(ctx.sortMapEntries)`), against Node.
interface Options { sort?: (a: string, b: string) => number; skip?: unknown }
interface Ctx { sortMapEntries?: ((a: number, b: number) => number) | boolean }
function keys(obj: Record<string, number>, options: Options): string {
  const out = Object.keys(obj);
  if (options.sort) out.sort(options.sort);
  return out.join(',');
}
function plain(obj: Record<string, number>, options: Options): string {
  return Object.keys(obj).sort(options.sort as any).join(',');
}
function entries(xs: number[], ctx: Ctx): string {
  let pairs = xs.slice();
  if (ctx.sortMapEntries) pairs = Array.from(pairs).sort(ctx.sortMapEntries as (a: number, b: number) => number);
  return pairs.join(',');
}
function attempt(f: () => unknown): string {
  try { return String(f()); } catch (e) { return 'threw'; }
}
export function probe(): string {
  const mixed: unknown[] = ['a', '', 0, 1, null, undefined, NaN, [], {}, false, -0, 'b'];
  const desc = { sort: (a: string, b: string) => (a < b ? 1 : a > b ? -1 : 0) };
  const tools = { pick: (x: number) => x * 2, ok: (x: number) => x > 1 };
  return [
    mixed.filter(Boolean).length, [1, 'x', []].every(Boolean), [0, ''].some(Boolean),
    ['', 'k'].find(Boolean), mixed.map(Boolean).join(''), Boolean(), Boolean('0'), Boolean(0),
    keys({ b: 1, a: 2, c: 3 }, desc), keys({ b: 1, a: 2 }, {}), plain({ b: 1, a: 2, c: 3 }, {}),
    plain({ b: 1, a: 2, c: 3 }, desc), entries([3, 1, 2], { sortMapEntries: (a, b) => a - b }),
    entries([3, 1, 2], { sortMapEntries: false }), [1, 2, 3].map(tools.pick).join('+'),
    [1, 2, 3].filter(tools.ok).join('+'),
  ].map(String).join(' ');
}

// J105-FM2b row 4: a call through a string-literal key, `o['delete'](k)`, is `o.delete(k)`, and
// V8's `is not a function` text for a callee in an optional chain or under a member key.
class Cache {
  data: Map<string, number> = new Map();
  delete(key: string): boolean { return this.data.delete(key); }
  set(key: string, value: number): void { this.data.set(key, value); }
}
function channel(): { get: (k: string) => number | undefined; delete: (k: string) => boolean } {
  const store = new Map<string, number>([['a', 1]]);
  return { get: (k: string) => store.get(k), delete: (k: string) => store.delete(k) };
}
function attempt(f: () => unknown): string {
  try { return String(f()); } catch (e) { return (e as Error).constructor.name + ': ' + (e as Error).message; }
}
function drop(stack: any, key: string): unknown { return stack['delete'](key); }

export function probe(): string {
  const m = new Map<string, number>([['x', 1], ['y', 2]]);
  const s = new Set<number>([1, 2]);
  const c = new Cache();
  c['set']('k', 5);
  const ch = channel();
  const memo: any = {};
  const core: any = { globalConfig: { memoizer: { guard: 3 } } };
  const contributors: any = { k: 1 };
  const def = { check: 'k' };
  const none: any = undefined;
  return [
    m['delete']('x'), m['delete']('x'), m.size, s['delete'](2), s['has'](1), c['delete']('k'), c['delete']('k'),
    ch['delete']('a'), String(ch['get']('a')), drop(m, 'y'), drop(c, 'z'),
    attempt(() => drop({}, 'q')), attempt(() => memo?.attach(1)), attempt(() => none?.attach(1)),
    attempt(() => core.globalConfig.memoizer?.guard(1)), attempt(() => contributors[def.check]?.(1)),
    attempt(() => drop(null, 'q')),
  ].join(' ');
}

import { Cache, Level, CacheError, generation, bump } from './core/index.ts';
import fmt, { keyOf as k, separator } from './util/key.ts';
export function probe() {
  const a = new Cache(), b = new Cache();
  const value = [1];
  const out: unknown[] = [generation, a.put([1, 'x'], value), generation, b.put([{ q: 1 }], Level.High), generation];
  value.push(2);
  out.push(a.get(1, 'x'), b.get({ q: 1 }), a.get('1', 'x') ?? 'miss', bump(), generation, Cache.instances.length, Cache.instances[1] === b);
  try { a.put([1, 'x'], 0); } catch (e) { out.push(e instanceof CacheError, e instanceof Error, String(e)); }
  out.push(fmt(null), k(), k(1n, undefined), separator, generation);
  for (let i = 0; i < 3; i++) { const Cache = [i]; const bump = (x: number) => x + i; out.push(Cache.length + bump(1)); }
  return JSON.stringify(out);
}

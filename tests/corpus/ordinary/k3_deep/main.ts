import { registry } from './a/registry.ts';
import { make } from './a/b/mid.ts';
import { recurse as again } from './a/b/c/deep.ts';
export async function probe() {
  const before = registry.length;
  const n = make(['x', 'y']);
  const mod = await import('./a/b/mid.ts');
  return JSON.stringify([before, n, mod.make([]), again(1), registry, mod.make === make]);
}

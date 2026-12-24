import { Map as UserMap, Error } from './Map.ts';
import * as Math from './math-utils.ts';
import { parseInt, max as String } from './math-utils.ts';
export function probe() {
  const e = new Error('boom');
  const out: unknown[] = [new UserMap().kind, new UserMap().set(1), new Map([[1, 2]]).get(1), e.message, Math.max(1, 2), parseInt('08'), String(3, 4)];
  try { (null as any).x; } catch (x) { out.push(x instanceof TypeError, x instanceof Error, (x as any).name); }
  try { throw new Error('mine'); } catch (x: any) { out.push(x instanceof Error, x.message, x.name ?? 'noname'); }
  return JSON.stringify(out);
}

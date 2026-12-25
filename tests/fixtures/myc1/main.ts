import { probe as a } from './more';
import { later, nothing } from './lib';
import { Job } from './shape';
export function probe(): string[] { return a(); }
export async function late(log: (s: string) => void): Promise<void> {
  const l: any = later, n: any = nothing, j: any = new Job(), w: any = j.wait;
  const r1 = await l(1); log(r1);
  const r2 = await l(1, 2, 3); log(r2);
  const r3 = await n(); log(r3);
  const r4 = await j.wait(1); log(r4);
  const r5 = await w.call(j, 1, 2, 3); log(r5);
  const r6 = await Promise.all([1, 2].map(l)); log(r6.join());
  const r7 = await Promise.resolve(5).then(n); log(r7);
  log(l.name + l.length);
}

import { Bus, global_bus, seen } from './lib/index.ts';
import { global_bus as same } from './lib/events.ts';
export async function probe() {
  const off = same.on((s) => { seen.push('main:' + s); });
  const n = [global_bus.emit('a')];
  off();
  n.push(same.emit('b'));
  const mine = new Bus<number>();
  let total = 0;
  for (const k of [1, 2, 3]) mine.on((v) => { total += v * k; });
  await new Promise<void>((done) => setTimeout(() => { n.push(mine.emit(10)); done(); }, 1));
  return JSON.stringify([n, seen, total, global_bus === same]);
}

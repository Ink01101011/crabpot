import { Bag } from './lib.ts';
class Sub extends Bag { in(x: string): boolean { return !super.in(x); } }
export function probe(): string {
  const b = Bag.of('a', 'b');
  const s = new Sub();
  s.items.push('a');
  return JSON.stringify([b.in('a'), b.is, s.in('a'), s.in('z'), Object.getOwnPropertyNames(Bag.prototype), Object.keys(b)]);
}

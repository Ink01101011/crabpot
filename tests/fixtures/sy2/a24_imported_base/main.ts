import { Base } from './base.ts';
class Sub extends Base { constructor(n: number) { super(n); } twice() { return this.get() * 2; } get() { return super.get() + 100; } }
export function probe() { const s = new Sub(3); return [s.get(), s.twice(), s instanceof Base, Base.make(4).get()].join('|'); }

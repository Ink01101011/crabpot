import { mk, mk2 } from './local_handed_out_lib.ts';
const go = (o: any, v: any) => [o.find(v), o.join('-')]; const rd = (o: any, v: any) => o.reduce(v);
export function probe(): string { const A = mk(1), B = mk(2); return JSON.stringify([go(new A(), 3), go(new B(), null), go([4, 5], (x: any) => x > 4), rd(mk2(3), 4), rd([1, 2], (a: any, b: any) => a + b)]); }

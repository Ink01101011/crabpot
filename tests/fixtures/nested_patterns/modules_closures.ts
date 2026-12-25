const fs: any[] = []; let { cnt = 0, inc = () => ++cnt, get = () => cnt } = {} as any; inc(); inc();
const { mk2 = [[1], [2]].map(([q]: any = [5]) => q) } = {} as any;
const [cb = ([x, { y }]: any) => x + y, cb2 = function ({ s }: any) { return s; }] = [] as any[];
for (const { i } of [{ i: 1 }, { i: 2 }]) fs.push(() => i);
class C { static make({ v } = { v: cnt }) { return v; } } const { make } = C;
export function probe() { return JSON.stringify([cnt, get(), mk2, cb([1, { y: 2 }]), cb2({ s: 4 }), fs.map((f) => f()), make()]); }

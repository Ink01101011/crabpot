const src: any = { a: 1, n: { x: [1, { y: 2 }], z: undefined }, r1: 5, r2: 6, 0: 'zero' };
export const { a, n: { x: [p, { y }], z = 'dz' }, ...rest } = src;
export let [l1, , l2 = l1 + 1, ...lr] = [1, 2, undefined, 4, 5] as any[];
let { [`a`]: comp, 0: zero, q: { w = 3 } = {} as any } = src, tail = comp + 1;
const [k, v] = [10, 20], { length } = 'abc'; const [c1, c2] = 'hé'; const [] = []; const {} = src; const [m1] = new Map([['mk', 1]]);
const f = () => { l1 = 100; comp++; return [l1, comp]; };
export function probe() { const before = [l1, comp]; f(); [l1, w] = [7, 8]; return JSON.stringify([a, p, y, z, rest, before, l1, l2, lr, zero, w, tail, k, v, length, c1, c2, m1, comp]); }

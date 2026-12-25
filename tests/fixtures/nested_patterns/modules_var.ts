var { a, b = a + 1, c: { d } = { d: 'dd' } } = { a: 1 } as any; var [a = 5, e] = [undefined, 2] as any[]; const early = typeof zz; var { zz } = { zz: 3 };
if (a) { var { blk, ...br } = { blk: 1, o: 2 } as any; } for (var [i, { j }] of [[1, { j: 2 }], [3, { j: 4 }]] as any[]) { } for (var { m } of [{ m: 5 }]) { }
export function probe() { a += 1; return JSON.stringify([a, b, d, e, early, zz, blk, br, i, j, m]); }

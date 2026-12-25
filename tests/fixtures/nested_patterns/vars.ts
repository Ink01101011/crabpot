export function probe() {
  const out: any[] = [typeof a, typeof z1]; var { a, b = a + 1, ...r } = { a: 1, q: 2 } as any; var [a = a + 10, z1] = [undefined, 3] as any[]; out.push(a, b, r, z1);
  if (a) { var { blk, n: [n1] } = { blk: 1, n: [4] } as any; } const g = () => { var [a, h] = [8, 9]; return a + h; };
  for (var [i, { j } = { j: 'dj' }] of [[1, { j: 2 }], [3]] as any[]) { if (i === 9) continue; out.push(i, j); } for (var { m = 6, ...mr } of [{ x: 1 }] as any[]) { }
  for (var { c } = { c: 0 }; c < 2; c++) out.push(c); const fs: any[] = []; for (var [w] of [[1], [2]]) fs.push(() => w);
  const { s = (() => s2)(), } = {} as any; var s2: any = 1; var x = 1, y = 2; var [x, y] = [y, x]; var {} = { a: 1 }; var [] = [];
  return JSON.stringify([out, blk, n1, g(), a, i, j, m, mr, c, fs.map((f) => f()), s === undefined, x, y]);
}

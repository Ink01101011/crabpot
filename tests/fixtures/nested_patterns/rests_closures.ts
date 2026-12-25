export function probe() {
  const x = 'o'; const fs: any[] = []; const acc: any[] = [];
  for (const i of [1, 2]) fs.push((...[a, x]: any[]) => () => [a, x, i]);
  const rec = (...[n, ...r]: any[]): any => (n === 0 ? r : rec(n - 1, n, ...r));
  const src = [1, 2]; const cp = (...[...r]: any[]) => { r.push(9); return r; };
  return JSON.stringify([fs.map((f, i) => f(i, 'p' + i)()), x, rec(3), cp(...src), src]);
}

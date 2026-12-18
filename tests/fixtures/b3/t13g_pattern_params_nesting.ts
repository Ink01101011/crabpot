function msg(f: () => unknown): string {
  try {
    f();
    return "no error";
  } catch (e) {
    return (e as Error).message;
  }
}
function id(x: number): number {
  return x;
}
export function probe(): string {
  const out: unknown[] = [];
  const xs = [{ x: 1 }, { x: 2 }];
  const v = 100;
  const b = (v: number) => xs.map(({ x }) => x + v);
  out.push(b(5), v);
  const bad = (v: number) => () => id(v);
  const g1 = bad(1);
  const g2 = bad(2);
  out.push(g1(), g2());
  const c2 = (a: number) => (b: number) => () => a * 10 + b;
  const h0 = c2(1);
  const h1 = h0(2);
  const h2 = c2(3);
  const h3 = h2(4);
  out.push(h1(), h3());
  const c3 = (a: number) => (b: number) => (c: number) => () => [a, b, c];
  const t1 = c3(1);
  const t2 = t1(2);
  const t3 = t2(3);
  out.push(t3());
  const objs = (a: number) => (b: number) => xs.map(({ x }) => x + a + b);
  const o1 = objs(1);
  out.push(o1(10));
  const arrs = (a: number) => [[1, 2], [3, 4]].map(([p, q]) => p + q + a);
  out.push(arrs(5));
  const fns: Array<() => unknown> = [];
  for (const k of [1, 2, 3]) {
    const mk = (m: number) => () => k * m;
    fns.push(mk(10));
    const mo = (m: number) => xs.map(({ x }) => x + k + m);
    fns.push(() => mo(100));
  }
  out.push(fns.map((f) => f()));
  const curried: Array<(n: number) => () => number> = [];
  for (const k of [7, 8]) {
    curried.push((n: number) => () => n + k);
  }
  out.push(curried.map((f) => { const inner = f(1); return inner(); }));
  return JSON.stringify(out);
}

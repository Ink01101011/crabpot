export function probe(): string {
  const a: any = { _: [1], f(this: any, x: number): number { return (this.n as number) + x; }, n: 10 };
  const n1 = a._.push.apply(a._, [2, 3]);
  const n2 = a._.push.call(a._, 4, 5);
  const b: any = { n: 1 };
  return JSON.stringify([n1, n2, a._, a.f.call(b, 2), a.f.apply(b, [3]), a.f.call(a, 1)]);
}

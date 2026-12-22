const o = {
  v: 2,
  arrows() { return [1, 2].map((x) => x * this.v); },
  inner() { return [1].map(function () { return this === undefined; }); },
  deeper() { const f = () => () => this.v; return f()(); },
};
export function probe() { return JSON.stringify([o.arrows(), o.inner(), o.deeper()]); }

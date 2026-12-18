const mod = 10;

class K {
  x = 5;
  f = (n: number) => n * 2;
  g = () => this.x;
  m = (n: number) => n + mod;
  c = (n: number) => n + this.x;
  h: (n: number) => number;
  constructor(p: number) {
    this.h = (n) => n + p;
  }
}

class P {
  q: number;
  k = () => this.q;
  constructor(q: number) {
    this.q = q;
  }
}

export function probe(): string {
  const a = new K(1);
  const b = new K(2);
  a.x = 7;
  const p1 = new P(1);
  const p2 = new P(2);
  return JSON.stringify([
    a.f(3), a.g(), b.g(), a.m(1), a.c(1), b.c(1), a.h(1), b.h(1),
    a.f === b.f, p1.k(), p2.k(),
  ]);
}

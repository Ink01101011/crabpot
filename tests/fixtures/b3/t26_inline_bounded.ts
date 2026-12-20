class Box {
  xs: number[];
  constructor(xs: number[]) {
    this.xs = xs;
  }
  slice(x: number): number {
    this.xs.push(x);
    return x;
  }
  indexOf(x: number): number {
    this.xs.push(x * 10);
    return x;
  }
  at(x: number): number {
    this.xs.pop();
    return x;
  }
  get grow(): number {
    this.xs.push(7);
    return 1;
  }
  get shrink(): number {
    this.xs.pop();
    return 1;
  }
}

export function probe(): string {
  const out: unknown[] = [];
  const a = [1, 2, 3];
  const ba = new Box(a);
  out.push([a.map((x) => ba.slice(x) + 1), a]);
  const b = [1, 2, 3];
  const bb = new Box(b);
  out.push([b.filter((x) => bb.indexOf(x) > 1), b]);
  const c = [1, 2, 3];
  const bc = new Box(c);
  out.push([c.some((x) => bc.slice(x) < 0), c]);
  const d = [1, 2, 3];
  const bd = new Box(d);
  out.push([d.every((x) => bd.slice(x) > 0), d]);
  const e = [1, 2, 3];
  const be = new Box(e);
  out.push([e.map((x) => be.grow + x), e]);
  const f = [1, 2, 3];
  const bf = new Box(f);
  out.push([f.filter((x) => bf.at(x) > 0), f]);
  const g = [1, 2, 3];
  const bg = new Box(g);
  out.push([g.filter((x) => bg.shrink + x > 0), g]);
  const h = [1, 2, 3];
  const bh = new Box(h);
  out.push([h.some((x) => bh.at(x) > 5), h]);
  const k = [1, 2, 3];
  const bk = new Box(k);
  out.push([k.every((x) => bk.shrink > 0 && x > 0), k]);
  return JSON.stringify(out);
}

export function mapShrinks(): string {
  const z = [1, 2, 3];
  const bz = new Box(z);
  return JSON.stringify(z.map((x) => bz.at(x) + x));
}

export function mapShrinksGetter(): string {
  const z = [1, 2, 3];
  const bz = new Box(z);
  return JSON.stringify(z.map((x) => bz.shrink + x));
}

export function mapShrinksBlock(): string {
  const z = [1, 2, 3];
  return JSON.stringify(z.map((x, i) => { if (i === 0) { z.pop(); } return x; }));
}

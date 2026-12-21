// J105-OP2: every compound assignment operator on locals, members and elements, with JS's number
// semantics (sign of %, division by zero, int32/uint32 wrapping, -0, NaN, BigInt), and the target's
// receiver and key evaluated once, before the right side.
const log: string[] = [];

function show(v: unknown): string {
  if (typeof v === "number" && v === 0 && 1 / v < 0) {
    return "-0";
  }
  return typeof v + ":" + String(v);
}

function key(k: string): string {
  log.push("key " + k);
  return k;
}

function obj<T>(o: T): T {
  log.push("obj");
  return o;
}

function val(n: number): number {
  log.push("val " + n);
  return n;
}

function locals(): string[] {
  const out: string[] = [];
  let a: number = -7;
  a %= 3;
  out.push(show(a));
  let b: number = 7;
  b %= -3;
  out.push(show(b));
  let c: number = -0;
  c %= 1;
  out.push(show(c));
  let d: number = 5;
  d /= 0;
  out.push(show(d));
  let e: number = -5;
  e /= 0;
  out.push(show(e));
  let f: number = 0;
  f /= 0;
  out.push(show(f));
  let g: number = 2;
  g **= -1;
  out.push(show(g));
  let h: number = -8;
  h **= 1 / 3;
  out.push(show(h));
  let i: number = 2 ** 31;
  i |= 0;
  out.push(show(i));
  let j: number = -0;
  j |= 0;
  out.push(show(j));
  let k: number = -1;
  k >>>= 0;
  out.push(show(k));
  let l: number = 1;
  l <<= 32;
  out.push(show(l));
  let m: number = -16;
  m >>= 2;
  out.push(show(m));
  let n: number = 0xff;
  n &= 0x0f;
  out.push(show(n));
  let o: number = 0xf0;
  o ^= 0xff;
  out.push(show(o));
  let p: number = 3;
  p -= 5;
  p *= -0.5;
  out.push(show(p));
  let q: number = 0;
  q *= -1;
  out.push(show(q));
  let r: number = 10;
  r **= 2;
  r -= 0.5;
  out.push(show(r));
  let s: number = 1.5;
  s %= 0;
  out.push(show(s));
  let t: number = 2 ** 32 + 5;
  t |= 0;
  out.push(show(t));
  let u: number = 3.7;
  u >>= 0;
  out.push(show(u));
  let v: number = -3.7;
  v >>>= 0;
  out.push(show(v));
  let w: number = 2;
  w **= 0.5;
  out.push(show(w));
  let x: number = 0;
  x **= -1;
  out.push(show(x));
  let y: number = -0;
  y **= -3;
  out.push(show(y));
  let z: number = 10;
  z **= 400;
  out.push(show(z));
  return out;
}

function unproven(xs: unknown[]): string[] {
  const out: string[] = [];
  for (const start of xs) {
    let v: unknown = start;
    v *= -1;
    out.push(show(v));
    let q: unknown = start;
    q /= 2;
    out.push(show(q));
    let w: unknown = start;
    w %= 4;
    out.push(show(w));
    let s: unknown = start;
    s |= 0;
    out.push(show(s));
    let t: unknown = start;
    t >>>= 1;
    out.push(show(t));
    let p: unknown = start;
    p **= 2;
    out.push(show(p));
  }
  return out;
}

function bigints(): string[] {
  let a: bigint = 7n;
  a %= -3n;
  let b: bigint = -7n;
  b /= 2n;
  let c: bigint = 3n;
  c **= 4n;
  let d: bigint = 5n;
  d <<= 3n;
  let e: bigint = -9n;
  e >>= 1n;
  let f: bigint = 6n;
  f &= 3n;
  f |= 8n;
  f ^= 1n;
  const out = [a, b, c, d, e, f].map((x) => String(x));
  const errs: string[] = [];
  try {
    let z: bigint = 2n;
    z **= -1n;
  } catch (err) {
    errs.push(String(err));
  }
  try {
    let z: bigint = 1n;
    z /= 0n;
  } catch (err) {
    errs.push(String(err));
  }
  try {
    let z: bigint = 1n;
    z %= 0n;
  } catch (err) {
    errs.push(String(err));
  }
  return [...out, ...errs];
}

function members(): string[] {
  const o: Record<string, number> = { a: 10, b: 3, c: -7 };
  const holder = { inner: o };
  obj(holder).inner.a -= val(4);
  obj(o)[key("b")] **= val(2);
  obj(o)[key("c")] %= val(4);
  holder.inner.c >>>= 28;
  const xs: number[] = [1, 2, 3];
  let i = 0;
  xs[i] |= 8;
  xs[i + 1] <<= 2;
  xs[xs.length - 1] /= 2;
  const grid: number[][] = [[1, 2], [3, 4]];
  grid[1][0] ^= 7;
  obj(grid)[val(0)][val(1)] *= val(5);
  return [JSON.stringify(o), JSON.stringify(xs), JSON.stringify(grid), log.join(",")];
}

function order(): string[] {
  log.length = 0;
  const o: Record<string, number> = { a: 1 };
  const f = (): number => {
    log.push("f sees " + o.a);
    o.a = 100;
    return 2;
  };
  obj(o)[key("a")] += f();
  const first = String(o.a);
  const s: Record<string, string> = { t: "x" };
  obj(s)[key("t")] += "y";
  obj(s).t += 1;
  return [first, JSON.stringify(s), log.join(",")];
}

export function probe(): string {
  return JSON.stringify({
    locals: locals(),
    unproven: unproven([7, -7, "12", "x", null, true, -0, 2 ** 32 + 1, [5]]),
    bigints: bigints(),
    members: members(),
    order: order(),
  });
}

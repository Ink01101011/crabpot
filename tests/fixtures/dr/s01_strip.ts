// DR-T20 (E20.1): the forms the sidecar's strip is pinned against. `probe()` answers
// `String(f)` for each, from Node's own type stripping.
interface I29 {
  a?: number;
}
interface I30 {
  b?: number;
}

function f01(a: number, b: string): void {}

function f02<T>(a: T): T {
  return a;
}

function f03(a?: number, b: number = 2): number {
  return a === undefined ? b : a;
}

function f04(a: number): number {
  return (a as number)!;
}

function f05(a: number) {
  return a satisfies number;
}

function f06<T, U extends object = {}>(a: T, b: U): [T, U] {
  return [a, b];
}

function f07(
  a: {
    x: number;
    y: string;
  },
  b: Array<number>
): void {}

function f08(a: number /* keep */, b: /* in */ string): void {}

function f09(a: "é"): void {}

function f10(a: "€"): void {}

function f11(a: "😀"): void {}

function f12(a: "é😀€a", b: "😀😀"): void {}

function* f14(a: number): Generator<number> {
  yield a;
}

export function f15(a: number): number {
  return a;
}

export const f17 = (a: number): number => a;

const f18 = (a) => a;

const f18b = a => a;

const f21 = <T,>(a: T): T => a;

const f22 = (a: number) => a as number;

const f23 = (a: number | undefined) => a!;

const f24 = (a: { x: number }): number => a.x;

const f42 = (a: number = 1, ...rest: number[]): number => a;

function f43({ a, b }: { a: number; b: string }): number {
  return a;
}

function f44(a: number): number {
  const x = a as unknown as number;
  return x;
}

function f45(): void {
  const m = new Map<string, number>();
  m.set("a", 1);
}

function f46(xs: number[]): number {
  let t: number = 0;
  for (const x of xs) t += x;
  return t;
}

function f48(): void {
  try {
    f01(1, "a");
  } catch (err: unknown) {}
}

function f49(a: number): string {
  return "é😀€" + a;
}

function f50(/* c */ a: number /* d */): number {
  // trailing
  return a;
}

function  f51 (a : number ) : number {
	return a  as   number;
}

function f52(a: number | undefined): number {
  return a! + 1;
}

class C27 {
  x: number = 1;
}

class C28<T> {
  v: T;
  constructor(v: T) {
    this.v = v;
  }
}

class C29 implements I29 {
  a: number = 1;
}

class C30 implements I29, I30 {
  a: number = 1;
}

class C31 {
  private a: number = 1;
  public b: number = 2;
  protected c: number = 3;
}

class C32 {
  readonly a: number = 1;
  private readonly b: number = 2;
}

class C34 {
  a!: number;
}

class C35 {
  a?: number;
}

class C36 {
  m<T>(a: T): T {
    return a;
  }
  static s(a: number): number {
    return a;
  }
  get g(): number {
    return 1;
  }
}

class C37 extends Error {
  constructor(m: string) {
    super(m);
  }
}

class C38 {
  f = (a: number): number => a;
}

export class C57 {
  n: number = 1;
}

function f56(): C28<number> {
  return new C28<number>(1);
}

function f59() {
  return { a: 1 } satisfies { a: number };
}

class C39 extends Error {
  override message: string = "m";
}

function f60(
  a: {
    x: number;
  },
  b: string
): void {
  return;
}

function f61(a: "x y", b: number): number {
  return b;
}

function f62(a: number): number {
  const s = `${a as number}`;
  return s.length as number;
}

export function probe(): string {
  const n01 = (a: number): number => a;
  const n02 = <T,>(a: T): T => a;
  const o = { h: (a: number): number => a, i: (a: number) => a as number };
  const out: Record<string, string> = {};
  out.f01 = String(f01);
  out.f02 = String(f02);
  out.f03 = String(f03);
  out.f04 = String(f04);
  out.f05 = String(f05);
  out.f06 = String(f06);
  out.f07 = String(f07);
  out.f08 = String(f08);
  out.f09 = String(f09);
  out.f10 = String(f10);
  out.f11 = String(f11);
  out.f12 = String(f12);
  out.f14 = String(f14);
  out.f15 = String(f15);
  out.f17 = String(f17);
  out.f18 = String(f18);
  out.f18b = String(f18b);
  out.f21 = String(f21);
  out.f22 = String(f22);
  out.f23 = String(f23);
  out.f24 = String(f24);
  out.f42 = String(f42);
  out.f43 = String(f43);
  out.f44 = String(f44);
  out.f45 = String(f45);
  out.f46 = String(f46);
  out.f48 = String(f48);
  out.f49 = String(f49);
  out.f50 = String(f50);
  out.f51 = String(f51);
  out.f52 = String(f52);
  out.f56 = String(f56);
  out.f59 = String(f59);
  out.C27 = String(C27);
  out.C28 = String(C28);
  out.C29 = String(C29);
  out.C30 = String(C30);
  out.C31 = String(C31);
  out.C32 = String(C32);
  out.C34 = String(C34);
  out.C35 = String(C35);
  out.C36 = String(C36);
  out.C37 = String(C37);
  out.C38 = String(C38);
  out.C57 = String(C57);
  out.C39 = String(C39);
  out.f60 = String(f60);
  out.f61 = String(f61);
  out.f62 = String(f62);
  out.n01 = String(n01);
  out.n02 = String(n02);
  out.h = String(o.h);
  out.i = String(o.i);
  return JSON.stringify(out);
}

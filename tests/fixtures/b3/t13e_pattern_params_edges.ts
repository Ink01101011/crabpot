class Point {
  x: number;
  y: number;
  constructor(x: number, y: number) {
    this.x = x;
    this.y = y;
  }
}
function msg(f: () => unknown): string {
  try {
    f();
    return "no error";
  } catch (e) {
    return (e as Error).message;
  }
}
type Opt = { a?: number; b?: number };
function f1({ a }: Opt): number | undefined {
  return a;
}
function f2({ a, ...r }: Record<string, number>): unknown {
  return [a, r];
}
function f3({ a = 5 }: Opt = {}): number {
  return a;
}
const f4 = ({ a }: Opt): number | undefined => a;
function f5([a, b]: unknown[]): unknown {
  return [a, b];
}
function f6({ a = 1 }: Opt): number {
  return a;
}
function f7({ a }: Opt, [b]: number[]): unknown {
  return [a, b];
}
function f8({ a }: Opt, b: number = a as number): number {
  return b;
}
function f9({ a, b = a }: Opt): unknown {
  return [a, b];
}
function f10([a, , c]: number[], d: number): unknown {
  return [a, c, d];
}
const f11 = ([a]: unknown[]): unknown => a;
function f12({ x: px, y: py }: Point): number {
  return px + py;
}
function tryArray(v: unknown): string {
  return msg(() => f5(v as unknown[]));
}
export function probe(): string {
  const out: unknown[] = [];
  const u = undefined as unknown as Opt;
  const n = null as unknown as Opt;
  out.push(msg(() => f1(u)), msg(() => f1(n)), msg(() => f2(u)), msg(() => f2(n)));
  out.push(f3(), f3(undefined), msg(() => f3(n)), f3({ a: 0 }), f3({ a: null as unknown as number }));
  out.push(msg(() => f4(u)), msg(() => f4(n)), f4({ a: 7 }));
  out.push(tryArray(undefined), tryArray(null), tryArray(5), tryArray({}), tryArray(true), tryArray(1.5), tryArray(NaN));
  out.push(f5("ab"), f5(new Set([1, 2]) as unknown as unknown[]), f5([1]), f5([]), f5([1, 2, 3]));
  out.push(f5(new Map([[1, 2]]) as unknown as unknown[]));
  out.push(msg(() => f6(u)), msg(() => f6(n)), f6({}), f6({ a: 3 }));
  out.push(f7({ a: 1 }, [2]), msg(() => f7({ a: 1 }, 5 as unknown as number[])));
  out.push(f8({ a: 4 }), f8({ a: 4 }, 9), f9({ a: 2 }), f9({ a: 2, b: 3 }), f9({ a: 2, b: undefined }));
  out.push(f10([1, 2, 3], 4), f10([1], 4), f10("xyz" as unknown as number[], 0));
  out.push(f11("héy"), msg(() => f11(undefined as unknown as unknown[])));
  out.push(f12(new Point(1, 2)));
  const rows = [{ id: 1, tag: "a" }, { id: 2, tag: "b" }];
  out.push(rows.map(({ id, tag }) => `${tag}${id}`), rows.filter(({ id }) => id > 1), rows.map(({ id, ...rest }) => [id, rest]));
  const mk = (): Array<() => unknown> => {
    const fns: Array<() => unknown> = [];
    for (const k of [1, 2, 3]) {
      const g = ({ a }: Opt): unknown => [a, k];
      fns.push(() => g({ a: k * 10 }));
    }
    return fns;
  };
  out.push(mk().map((f) => f()));
  return JSON.stringify(out);
}

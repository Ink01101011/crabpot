function msg(f: () => unknown): string {
  try {
    f();
    return "no error";
  } catch (e) {
    return (e as Error).message;
  }
}

function collect(...xs: unknown[]): unknown[] {
  return xs;
}

function grow(...xs: number[]): number[] {
  xs.push(99);
  return xs;
}

function head({ a }: { a: number }, [b]: number[], ...rest: number[]): unknown {
  return [a, b, rest];
}

function plain(a: number, b: number): number {
  return a * 10 + b;
}

class Box {
  items: unknown[];
  constructor(first: unknown, ...more: unknown[]) {
    this.items = [first, more.length];
  }
  tag(prefix: string, ...xs: unknown[]): unknown {
    return [prefix, xs, this.items.length];
  }
  static of(...xs: number[]): number {
    return xs.length;
  }
}

class Plain {
  total: number;
  constructor(a: number, b: number) {
    this.total = a + b;
  }
  plus(a: number, b: number): number {
    return this.total + a + b;
  }
}

function* gen(): Generator<number> {
  yield 1;
  yield 2;
}

export function probe(): string {
  const out: unknown[] = [];
  // a rest array is fresh, mutable, and not the caller's spread source
  const src = [1, 2];
  out.push(grow(...src), src, grow(), collect());
  const same = collect(...src);
  same.push(5);
  out.push(src.length, same.length);
  // spread sources
  out.push(collect(..."a😀b"));
  out.push(collect(...new Map([[1, "x"], [2, "y"]])));
  out.push(collect(...new Set([3, 3, 4])));
  out.push(collect(...gen()));
  out.push(collect(...new Array(2)));
  out.push(collect(0, ...[1, 2], 3, ...[], 4));
  // evaluation order
  const log: string[] = [];
  const a = (): number => { log.push("a"); return 1; };
  const b = (): number[] => { log.push("b"); return [2, 3]; };
  const c = (): number => { log.push("c"); return 4; };
  out.push(collect(a(), ...b(), c()), log);
  // rest after destructured parameters
  out.push(head({ a: 1 }, [2], 3, 4), head({ a: 1 }, [2]));
  // spread into calls, `new`, methods
  const pair = [3, 4];
  out.push(plain(...pair));
  const box = new Box(...pair, 5);
  out.push(box.items, box.tag("p", ...pair), Box.of(...pair, 1));
  const p = new Plain(...pair);
  out.push(p.total, p.plus(...pair));
  let reads = 0;
  const holder = (): Box => { reads += 1; return box; };
  out.push(holder().tag("q", ...pair), reads);
  // optional calls: a nullish receiver skips the spread
  const maybe: Box | undefined = pair.length > 5 ? box : undefined;
  let spreads = 0;
  const xs = (): number[] => { spreads += 1; return [1]; };
  out.push(maybe?.tag("r", ...xs()), spreads);
  const some: Box | undefined = pair.length < 5 ? box : undefined;
  out.push(some?.tag("r", ...xs()), spreads);
  // builtins
  out.push(Math.max(...[]), Math.min(...[]), Math.max(...pair, 9), Math.max(1, ...pair));
  // type errors
  const nothing = undefined as unknown as number[];
  const nul = null as unknown as number[];
  const obj = { w: null as unknown as number[], x: undefined as unknown as number[] };
  const num = 5 as unknown as number[];
  out.push(msg(() => collect(...nothing)), msg(() => collect(1, ...nul)));
  out.push(msg(() => collect(...obj.w)), msg(() => collect(...obj.x, 1)), msg(() => collect(...nul, 1)));
  out.push(msg(() => collect(...num)), msg(() => collect(...num, 1)));
  out.push(msg(() => collect(...({} as unknown as number[]))), msg(() => collect(...({} as unknown as number[]), 1)));
  out.push(msg(() => new Box(...nothing)), msg(() => box.tag("x", ...nul)), msg(() => Math.max(...nul)));
  out.push(msg(() => collect(...(true as unknown as number[]), 1)));
  return JSON.stringify(out);
}

function typed(n: number, ...names: string[]): string {
  return `${n}:${names.join("/")}`;
}

function swallow(a: number, ..._: number[]): number {
  return a + _.length;
}

class K {
  seen: number[] = [];
  note(...xs: number[]): number {
    this.seen.push(...xs);
    return this.seen.length;
  }
  twice(...xs: number[]): number {
    this.note(...xs);
    return this.note(...xs, 0);
  }
}

function* count(): Generator<number> {
  yield 7;
  yield 8;
}

export function probe(): string {
  const out: unknown[] = [];
  out.push(typed(1), typed(2, "a"), typed(3, "a", "b"), swallow(1, 2, 3));
  // closures in a loop capture the loop binding and still take a rest parameter
  const fns: Array<(...r: number[]) => unknown> = [];
  for (const i of [1, 2, 3]) {
    fns.push((...r: number[]) => [i, r]);
    const named = (...r: number[]): unknown => {
      return [i, r.length];
    };
    fns.push(named);
  }
  out.push(fns.map((f) => f(10, 20)));
  out.push(fns.map((f) => f()));
  // callbacks with a rest parameter
  out.push([5, 6].map((...a) => a.length));
  out.push([5, 6].map((x, ...a) => [x, a[0]]));
  const sum = (...xs: number[]): number => xs.reduce((acc, x) => acc + x, 0);
  out.push(sum(), sum(1, 2, 3), sum(...[4, 5], ...[6]));
  const compose = (first: (...a: number[]) => number, ...rest: Array<(n: number) => number>) =>
    (...args: number[]): number => rest.reduce((v, g) => g(v), first(...args));
  const composed = compose(sum, (n) => n * 2, (n) => n + 1);
  out.push(composed(1, 2, 3));
  // mutating a rest array does not leak between calls
  const keep = (...xs: number[]): number[] => {
    xs.push(xs.length);
    return xs;
  };
  out.push(keep(1), keep(1), keep());
  // spread into locals, methods of this, builtins
  const k = new K();
  out.push(k.twice(1, 2), k.seen);
  out.push(sum(...count()), Math.max(...count()), Math.min(...count(), 1));
  const tail = [3, 4];
  out.push(sum(1, ...tail), sum(...tail, 1));
  return JSON.stringify(out);
}

// J105-MA2 (#51): an arrow as a parameter default is made when the argument is missing (or
// `undefined`) and closes over the parameters before it.

export function d(cb: (s: string) => string = (s) => s + "?"): string {
  return cb("x");
}

const reads = (a: number, f = (): number => a * 10): number => f();

function twoDefaults(a: number, f = (k: number): number => a + k, g = (): number => f(100)): number {
  return f(1) + g();
}

function picked({ fmt = (x: number): string => "<" + x + ">" }: { fmt?: (v: number) => string }, v: number): string {
  return fmt(v);
}

class Box {
  n: number;
  constructor(n: number) {
    this.n = n;
  }
  show(f = (k: number): string => "box" + k): string {
    return f(this.n);
  }
}

function fresh(f = (): number[] => []): number[] {
  const xs = f();
  xs.push(xs.length);
  return xs;
}

export function probe(): string {
  return JSON.stringify([
    d(),
    d(undefined),
    d((s) => s + "!"),
    reads(3),
    reads(3, () => -1),
    twoDefaults(5),
    twoDefaults(5, (k) => k * 2),
    picked({}, 7),
    picked({ fmt: (v) => "[" + v + "]" }, 7),
    new Box(4).show(),
    new Box(4).show((k) => "k" + k),
    fresh(),
    fresh(),
  ]);
}

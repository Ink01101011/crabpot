// J105-OP1: loose equality (IsLooselyEqual) against Node. Every operand is read through a value
// the compiler cannot type, so the general row answers, and through proven ones (the binop rows).
function eq(a: unknown, b: unknown): boolean {
  return a == b;
}

function ne(a: unknown, b: unknown): boolean {
  return a != b;
}

class Box {
  n: number;
  constructor(n: number) {
    this.n = n;
  }
  valueOf(): number {
    return this.n;
  }
}

function pick(v: string | null): string | null {
  return v;
}

export function probe(): string {
  const o = {};
  const arr: unknown = [1, 2];
  const pairs: unknown[][] = [
    [null, 0],
    [null, undefined],
    [undefined, null],
    ["", 0],
    ["0", false],
    [" \t\n", 0],
    [NaN, NaN],
    [[], ""],
    [[0], false],
    [arr, "1,2"],
    [{}, "[object Object]"],
    [1n, 1],
    [1n, "1"],
    [1n, "1.5"],
    [16n, "0x10"],
    [2n, 2.5],
    ["1e3", 1000],
    ["0x10", 16],
    [null, false],
    [undefined, 0],
    [o, o],
    [o, {}],
    [new Box(3), 3],
    [new Box(3), "3"],
    [true, "1"],
    [false, ""],
    [-0, 0],
    ["abc", "abc"],
    [Infinity, "Infinity"],
    [1n, true],
  ];
  const general = pairs.map((p) => [eq(p[0], p[1]), ne(p[0], p[1])]);
  const s1 = "ab";
  const s2 = "a" + "b";
  const n1 = 0.5 * NaN;
  const n2 = 3;
  const b1 = 1 < 2;
  const proven = [s1 == s2, s1 != s2, n1 == n1, n1 != n1, n2 == 3.0, b1 == true, b1 != false];
  const x = pick(null);
  const nullish = [x == null, x != null, x == undefined, undefined == x];
  return JSON.stringify([general, proven, nullish]);
}

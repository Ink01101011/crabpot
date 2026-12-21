// J105-OP2: forms earlier units pinned as refusals that this unit lifts, each run against Node:
// an update in a comma operand read again in its statement, `f().n++` and `f().n += 1` (a call
// receiver, evaluated once), `a[i].n++` (a computed receiver), `a.n ??= 1`, `c[0]++ + c[1]`,
// `b >>>= 1`, a walrus to a module-level `let` and a member target as values, `o.a[0]++`,
// `xs[i] = ys[i++]` and `while (xs[i++] > 0)`, and updates read again in a loop body's statements.
let calls = 0;
let mod = 0;
const box = { n: 1 };

function f(): { n: number } {
  calls++;
  return box;
}

export function probe(): string {
  let a = 1;
  const r = a + (a++, 1);
  const first = f().n++;
  f().n += 1;
  const rows: { n: number }[] = [{ n: 5 }, { n: 7 }];
  const i = 1;
  const old = rows[i].n++;
  rows[0].n--;
  const opt: { n?: number } = {};
  opt.n ??= 1;
  opt.n ??= 2;
  const c: number[] = [10, 20];
  const x = c[0]++ + c[1];
  let b = -9;
  b >>>= 1;
  const m = (mod = 4);
  const o = { n: 0 };
  const v = (o.n = 5);
  const nested = { a: [3] };
  nested.a[0]++;
  const xs: number[] = [0, 0, 0];
  const ys = [7, 8, 9];
  let k = 0;
  xs[k] = ys[k++];
  let w = 0;
  const pos = [4, 2, 0, 5];
  while (pos[w++] > 0) {}
  const loops: string[] = [];
  for (let round = 0; round < 2; round++) {
    const arr: number[] = [0, 0, 0];
    let j = 0;
    arr[j++] = j;
    arr[j++] = j * 10;
    const mm = new Map<number, number>();
    let q = 1;
    mm.set(q++, q);
    const pushed: number[] = [];
    let z = 5;
    pushed.push(z++, z);
    loops.push(JSON.stringify([arr, j, [...mm], pushed]));
  }
  return JSON.stringify([r, a, first, box.n, calls, old, rows, opt, x, c, b, m, mod, v, o, nested, xs, k, w, loops]);
}

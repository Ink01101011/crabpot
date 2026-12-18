let modLet = 0;
export function probe(): string {
  const out: unknown[] = [];
  let total = 0;
  const bump = (n: number) => (total = total + n);
  out.push(bump(2), bump(3), total);
  const fns: Array<() => number> = [];
  for (const i of [0, 1, 2]) {
    let last = 0;
    out.push((last = i * 2) + 1);
    fns.push(() => i);
  }
  out.push(fns.map((f) => f()));
  let cnt = 0;
  const arr = [1, 2, 3];
  const m = arr.map((v) => v + 1).filter((v) => v > 2);
  const seen: number[] = [];
  for (const v of arr) {
    if ((cnt = cnt + v) > 2) seen.push(cnt);
  }
  out.push(m, seen, cnt);
  let w = 0;
  const r = (w = 3) > 2 ? "big" : "small";
  out.push(r, w);
  let s: string | undefined;
  const lens = [(s ??= "abc").length, (s ??= "zz").length];
  out.push(lens);
  let y = 0;
  const z = [y = 1, y = 2, y];
  out.push(z);
  return JSON.stringify(out);
}

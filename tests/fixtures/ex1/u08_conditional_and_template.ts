// J105-EX1 row 1: updates as values in a conditional, a template, an argument list and a
// comparison, each evaluated where JS evaluates it.
export function probe(): string {
  let i = 0;
  let j = 10;
  const pick = (c: boolean) => (c ? i++ : --j);
  const a = pick(true);
  const b = pick(false);
  const t = `${i++}-${++i}-${j--}`;
  const join = (x: number, y: number, z: number) => [x, y, z].join("|");
  const c = join(i++, i, ++i);
  const ok: any = "yes";
  const d = ok && i++ < 100 && j-- > 0;
  return [a, b, t, c, d, i, j].join(",");
}

// J105-EX1 row 1: a BigInt updated as a value on the right of `&&` stays a BigInt.
export function probe(): string {
  const ok: any = 1;
  let b: any = 10n;
  const r1 = ok && b++;
  const r2 = ok && --b;
  return [typeof r1, String(r1), String(r2), String(b)].join(",");
}

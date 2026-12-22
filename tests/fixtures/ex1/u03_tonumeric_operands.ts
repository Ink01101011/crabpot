// J105-EX1 row 1: ToNumeric of a string, `undefined`, `null`, a boolean and `-0` when the update is
// a value on the right of `&&`: the old value (postfix) is the converted number.
export function probe(): string {
  const ok: any = true;
  let s: any = "5";
  let u: any = undefined;
  let nl: any = null;
  let b: any = true;
  let z: any = -0;
  let p: any = "7";
  const r1 = ok && s++;
  const r2 = ok && u++;
  const r3 = ok && nl--;
  const r4 = ok && b++;
  const r5 = ok && z++;
  const r6 = ok && ++p;
  return [
    typeof r1, r1, s, r2, u, r3, nl, r4, b, Object.is(r5, -0), z, typeof r6, r6, p,
  ].join(",");
}

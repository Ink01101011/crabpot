// J105-EX1 row 1: an update on the right of `&&`, `||` or `??` runs only where JS runs it.
export function probe(): string {
  let n = 0;
  const t: any = 1;
  const f: any = 0;
  const z: any = null;
  const d: any = "d";
  const r = [t && n++, f && n++, t || ++n, f || ++n, z ?? n--, d ?? n--];
  return r.join(",") + " n=" + n;
}

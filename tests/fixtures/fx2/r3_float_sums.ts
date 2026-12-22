export function sums(): number[] {
  const z = parseFloat("0.5");
  const y = z;
  return [0.25 + 0.75, z + z, y + y, parseFloat("0.5") + parseFloat("0.5"), z + 0.5];
}
export function products(): number[] {
  const t = parseFloat("2");
  return [t * 1.5, parseFloat("2") * 1.5, t / 0.5, 0.5 * 4];
}
export function pieces(): { a: number; b: number } {
  const z = parseFloat("0.25");
  return { a: z + 0.75, b: z * 4 };
}
export function negativeZero(): number[] {
  const z = parseFloat("-0.5");
  return [z + 0.5, -0.5 + 0.5, z * 0];
}
export function accumulate(): number {
  let s = 0;
  for (const t of ["0.25", "0.75", "1"]) s += parseFloat(t);
  return s;
}

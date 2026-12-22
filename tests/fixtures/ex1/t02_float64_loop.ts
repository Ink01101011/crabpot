// J105-EX1: Float64Array updates in a counted loop (the J89-3 shape) and on the edges: -0, NaN, a
// key that is a string, a fraction.
export function probe(): string {
  const n = 4;
  const acc = new Float64Array(n);
  const xs = [0.5, -0, 2, 3];
  for (let i = 0; i < n; i++) {
    acc[i] += xs[i];
    acc[i]++;
    acc[i] *= -1;
  }
  const z = new Float64Array(2);
  z[0] = -0;
  const r = z[0]++;
  z["1" as any]--;
  const q = z[1.5 as any]++;
  return [acc[0], acc[1], acc[2], acc[3], Object.is(r, -0), z[0], z[1], q].join(",");
}

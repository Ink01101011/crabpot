export function scale(n: number): number {
  return n * -0.5;
}
export function shift(n: number): number {
  return n - -0.25;
}
export function halve(n: number): number {
  return n / -0.5;
}
export function probe(): string {
  const xs = [0, -0, 1, 3, -4, 0.1, 1e300, 2 ** 53, -(2 ** 53) - 2];
  const out: string[] = [];
  for (const x of xs) {
    const a = scale(x);
    const b = shift(x);
    const c = halve(x);
    out.push([String(a), String(1 / a), String(b), String(c), String(1 / c), JSON.stringify([a, b, c])].join(" "));
  }
  return out.join("|");
}

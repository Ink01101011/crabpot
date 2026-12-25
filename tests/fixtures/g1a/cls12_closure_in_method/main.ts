export function probe(): string {
  const factor = 3;
  class Scaler {
    scale(xs: number[]): number[] {
      return xs.map((x) => x * factor);
    }
  }
  return new Scaler().scale([1, 2]).join(',');
}

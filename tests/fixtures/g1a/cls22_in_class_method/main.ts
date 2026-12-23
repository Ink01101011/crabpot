class Outer {
  base = 7;
  make(extra: number): number {
    const start = this.base;
    class Inner {
      sum(): number {
        return start + extra;
      }
    }
    return new Inner().sum();
  }
}
export function probe(): string {
  return String(new Outer().make(3));
}

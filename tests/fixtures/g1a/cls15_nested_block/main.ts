export function probe(flag: boolean = true): string {
  let out = 'none';
  if (flag) {
    class Inner {
      say(): string {
        return 'inner';
      }
    }
    out = new Inner().say();
  }
  return out;
}

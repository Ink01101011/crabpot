function* gen(): Generator<number> {
  class Step {
    size(): number {
      return 2;
    }
  }
  const s = new Step();
  yield s.size();
  yield s.size() * 2;
}
export function probe(): string {
  return [...gen()].join(',');
}

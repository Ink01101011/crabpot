export function probe(): string {
  let total = 0;
  class Adder {
    add(n: number): void {
      total = total + n;
    }
  }
  new Adder().add(2);
  return String(total);
}

export function probe(): string {
  class Box {
    value: number;
    label = 'box';
    constructor(num: number = 123) {
      this.value = num;
    }
    twice(): number {
      return this.value * 2;
    }
  }
  const a = new Box(4);
  const b = new Box();
  return `${a.value} ${b.value} ${a.twice()} ${b.label}`;
}

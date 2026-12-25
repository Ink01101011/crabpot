export function probe(): string {
  const base = 10;
  class Counter {
    static made = 0;
    private count = base;
    constructor() {
      Counter.made++;
    }
    get value(): number {
      return this.count;
    }
    set value(v: number) {
      this.count = v * 2;
    }
  }
  const c = new Counter();
  new Counter();
  c.value = 4;
  return `${c.value} ${Counter.made}`;
}

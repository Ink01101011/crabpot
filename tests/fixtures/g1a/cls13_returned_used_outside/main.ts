function factory() {
  class Made {
    id: number;
    constructor(id: number) {
      this.id = id;
    }
  }
  return { Made, one: new Made(1) };
}
export function probe(): string {
  const { Made, one } = factory();
  const two = new Made(2);
  return `${one.id + two.id} ${two instanceof Made} ${one.constructor === two.constructor}`;
}

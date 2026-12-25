const build = (n: number) => {
  class Holder {
    get(): number {
      return n + 1;
    }
  }
  return new Holder();
};
export function probe(): string {
  return `${build(1).get()} ${build(41).get()}`;
}

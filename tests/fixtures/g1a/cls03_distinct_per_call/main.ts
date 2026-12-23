function make(tag: string) {
  class K {
    tag(): string {
      return tag;
    }
  }
  return K;
}
export function probe(): string {
  const A = make('a');
  const B = make('b');
  const a = new A();
  const b = new B();
  return [
    A === B,
    a.constructor === b.constructor,
    a instanceof A,
    a instanceof B,
    Object.getPrototypeOf(a) === Object.getPrototypeOf(b),
    a.tag() + b.tag(),
  ].join(' ');
}

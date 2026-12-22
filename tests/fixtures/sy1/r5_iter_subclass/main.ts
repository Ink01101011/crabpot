// A subclass inherits [Symbol.iterator]; its own fields are visible in the walk.
class Base extends Error {
  xs: number[] = [1, 2];
  *[Symbol.iterator](): Generator<number> { for (const x of this.xs) yield x }
}
class Sub extends Base {
  constructor() { super("m"); this.xs.push(3) }
}
export function probe(): string {
  return JSON.stringify([...new Sub(), Object.keys(new Sub())])
}

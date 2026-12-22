// Row A: Object.keys of a class with a static getter is [] in JS; refused at run time.
class Cmp {
  static get ANY() { return 1 }
}
export function probe(): string {
  return JSON.stringify(Object.keys(Cmp))
}

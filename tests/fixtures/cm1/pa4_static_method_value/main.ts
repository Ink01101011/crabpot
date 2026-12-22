// A static method read as a value: JS answers the function; refused at run time (it was a
// silent undefined).
class Cmp {
  static make() { return 1 }
}
export function probe(): string {
  const f = Cmp.make
  return typeof f
}

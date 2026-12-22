// JSON.stringify of an instance stays refused at run time (as without private fields).
class J {
  a = 1
  #b = 2
}
export function probe(): string {
  return JSON.stringify(new J())
}

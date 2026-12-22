// Object.keys of a class with static fields (JS lists them): refused at run time.
class S {
  static a = 1
}
export function probe(): string {
  return JSON.stringify(Object.keys(S))
}

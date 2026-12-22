class C {
  static x = 'static'
  x = 'instance'
}
export function probe(): string {
  return JSON.stringify([new C().x, C.x])
}

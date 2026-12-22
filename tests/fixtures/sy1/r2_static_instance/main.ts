// An instance does not see the class's static fields.
class K {
  static shared = 's'
  own = 'o'
}
export function probe(): string {
  const k = new K()
  const o: any = k
  return JSON.stringify(['shared' in k, Object.keys(k), String(o.shared), String(o['shared']), { ...k }])
}

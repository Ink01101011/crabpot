// An expando on a class (JS allows it on a constructor), read back through the class and a
// subclass; instances do not see it.
class B extends Error { static n = 0 }
class S extends B {}
export function probe(): string {
  ;(S as any).k = 'w'
  ;(B as any).j = 1
  const s: any = new S('m')
  return JSON.stringify([(S as any).k, (B as any).k, (S as any).j, s.k, Object.keys(S), Object.keys(B)])
}

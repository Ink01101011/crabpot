// Statics of an imported class: a field, a method call, a getter, an instance-only name; and a
// same-module class with no static field.
import { K, L } from './a.ts'
class M extends Error { static make(): number { return 8 } }
export function probe(): string {
  return JSON.stringify([K.tag, K.make().message, K.g, (K as any).v, L.make(), M.make(), 'tag' in K, Object.keys(K)])
}

// Row A: a static getter of a class imported from another module, compared by identity.
import { Cmp } from './cmp.ts'
export function probe(): string {
  return JSON.stringify([new Cmp(true).isAny(), new Cmp(false).isAny(), new Cmp(true).target === Cmp.ANY])
}

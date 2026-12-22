// A field over an accessor of a base imported from another module (and an accessor over an
// imported base's field); unrelated classes sharing the names are left plain.
import { Base, log } from './a.ts'
class Sub extends Base { v = 5; get n(): number { return 99 } }
class Other extends Error { get n(): number { return 7 } }
class Plain extends Error { v = 3 }
export function probe(): string {
  const s = new Sub()
  return JSON.stringify([s.v, s.n, Object.keys(s), new Other().n, new Plain().v, log])
}

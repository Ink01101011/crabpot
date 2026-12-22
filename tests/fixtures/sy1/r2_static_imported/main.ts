// Static fields read from another module, through a subclass, and from a function declared
// before the class in its own module.
import { Scalar, Fail, SubFail } from './lib.ts'
function early(): string {
  return Local.tag
}
class Local {
  static tag = 'local'
}
export function probe(): string {
  return JSON.stringify([Scalar.PLAIN, Scalar.QUOTE, Scalar.defaults.version, Fail.code, SubFail.code, early()])
}

// A subclass of an Error class imported from another module reads and reassigns the member its
// base assigns, and adds its own.
import { CodedError } from './base.ts'
class HttpError extends CodedError {
  constructor(m: string) { super(m, 500); this.status = 'bad'; this.code += 1 }
  text() { return this.status + ':' + this.code }
}
export function probe(): string {
  const e = new HttpError('m')
  return JSON.stringify([e.text(), Object.keys(e), e instanceof CodedError, e.message])
}

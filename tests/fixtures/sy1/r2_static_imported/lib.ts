export class Scalar {
  static readonly PLAIN = 'PLAIN'
  static readonly QUOTE = 'QUOTE'
  static readonly defaults = { explicit: false, version: '1.2' }
}
export class Fail extends Error {
  static code = 'E_FAIL'
}
export class SubFail extends Fail {}

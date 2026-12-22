// The base Error class, in its own module, assigns `code` in its constructor.
export class CodedError extends Error {
  constructor(m: string, code: number) { super(m); this.code = code }
}

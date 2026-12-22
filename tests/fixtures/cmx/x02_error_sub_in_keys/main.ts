class AppError extends Error {
  code: number
  constructor(m?: string) { super(m); this.code = 1 }
}
export function probe(): string {
  const e: any = new AppError('x'), f: any = new AppError()
  return JSON.stringify(['message' in e, 'name' in e, 'stack' in e, 'toString' in e, 'message' in f, 'code' in e, 'name' in f, Object.keys(e)])
}

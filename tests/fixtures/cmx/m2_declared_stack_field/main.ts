class AppError extends Error {
  stack: string
  code: number
  constructor(m: string) { super(m); this.code = 1 }
  set2(): void { this.stack = 'custom' }
}
export function probe(): string {
  const e: any = new AppError('m')
  const before = [typeof e.stack, 'stack' in e, Object.keys(e)]
  e.set2()
  return JSON.stringify([before, e.stack, Object.keys(e), { ...e }])
}

class AppError extends Error {
  constructor(msg: string) {
    super(msg)
    this.code = 1
  }
  kind(): string { return typeof this.stack }
  later(): void { this.stack = 's' }
}
export function probe(): string {
  const e = new AppError('m')
  return e.kind()
}

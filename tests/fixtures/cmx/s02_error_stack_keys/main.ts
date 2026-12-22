class AppError extends Error {
  constructor(msg: string) {
    super(msg)
    this.code = 7
  }
  restack(): void { this.stack = 'custom' }
}
export function probe(): string {
  const e: any = new AppError('m')
  e.restack()
  return JSON.stringify([Object.keys(e), e.stack, { ...e }, 'stack' in e])
}

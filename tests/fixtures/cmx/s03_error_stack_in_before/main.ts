class AppError extends Error {
  constructor(msg: string) {
    super(msg)
    this.seen = 'stack' in this
  }
  restack(): void { this.stack = 'custom' }
}
export function probe(): string {
  const e: any = new AppError('m')
  return JSON.stringify([e.seen, 'stack' in e])
}

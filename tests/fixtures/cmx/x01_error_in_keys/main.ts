export function probe(): string {
  const e: any = new Error('x'), f: any = new Error()
  return JSON.stringify(['message' in e, 'name' in e, 'stack' in e, 'toString' in e, 'message' in f, 'cause' in e, 'code' in e])
}

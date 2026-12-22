let e: any = 'm'
export function probe(): string {
  let r = ''
  try { throw new Error('x') } catch (e) { e = 'in'; r = String(e) }
  return r + '|' + e
}

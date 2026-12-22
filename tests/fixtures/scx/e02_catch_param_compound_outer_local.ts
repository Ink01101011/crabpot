export function probe(): string {
  let e: any = 'o'
  let r = ''
  try { throw new Error('x') } catch (e) { e += '!'; r = String(e) }
  return r + '|' + e
}

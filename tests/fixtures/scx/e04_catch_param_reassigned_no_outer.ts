export function probe(): string {
  let r = ''
  try { throw new Error('x') } catch (err) { err = 'in'; r = String(err) }
  return r
}

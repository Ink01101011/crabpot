const name = 'mod'
export function probe(): string {
  const g = (): string => { let r = ''; { const name = 'blk'; r += name } return r + name }
  return g()
}

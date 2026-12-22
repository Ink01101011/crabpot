export function probe(): string {
  let x = 'o'
  const inner = (): string => { let r = ''; { const x = 'b'; r += x } return r + x }
  return inner() + x
}

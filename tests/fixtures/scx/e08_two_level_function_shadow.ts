export function probe(): string {
  let x = 'o'
  const inner = (): string => { let r = x; { const x = 'b'; r += x } return r + x }
  x = 'O'
  return inner() + x
}

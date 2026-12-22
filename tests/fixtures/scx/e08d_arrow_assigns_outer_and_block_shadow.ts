export function probe(): string {
  let x = 'o'
  let r = ''
  const inner = (): string => { x = 'z'; { const x = 'b'; r += x } return x }
  const got = inner()
  return got + r + x
}

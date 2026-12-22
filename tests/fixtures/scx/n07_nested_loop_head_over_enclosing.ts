export function probe(): string {
  let i = 100
  const g = (): string => { let r = ''; for (let i = 0; i < 2; i++) { r += i } return r + i }
  return g() + i
}

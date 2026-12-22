export function probe(): string {
  let x = 1
  const g = (): number => { x += 10; { let x = 5; x++; } return x }
  const got = g()
  return got + ':' + x
}

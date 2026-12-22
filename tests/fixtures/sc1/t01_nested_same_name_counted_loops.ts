export function probe(): string {
  const xs = [1, 2, 3]
  let total = 0
  for (let i = 0; i < xs.length; i++) {
    for (let i = 0; i < 2; i++) { total += xs[i]! * 10 }
    total += xs[i]!
  }
  return String(total)
}

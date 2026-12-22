export function probe(): string {
  const xs = [1, 2, 3, 4]
  const [first, ...rest] = xs
  rest.push(9)
  return JSON.stringify([first, rest, xs, rest.length])
}

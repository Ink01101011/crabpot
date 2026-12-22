function f(...args: any[]): string {
  const [head, ...tail] = args
  return JSON.stringify([head, tail])
}
export function probe(): string { return f(1, 2, 3) + f() }

export function node(x: number): number { return x * 2 }
function walk(xs: number[]): string {
  const out: number[] = []
  for (const el of xs) {
    if (el > 1) {
      const node = el + 100
      out.push(node)
    } else {
      out.push(node(el))
    }
  }
  return JSON.stringify(out) + node(3)
}
export function probe(): string { return walk([1, 2]) }

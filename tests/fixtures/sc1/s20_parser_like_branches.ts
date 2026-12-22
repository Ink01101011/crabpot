function g(kind: number, start: string): string {
  if (kind === 0) {
    const start = "a"
    return start
  } else if (kind === 1) {
    return start
  } else {
    const start = "c"
    return start + "!"
  }
}
export function probe(): string { return [g(0, "x"), g(1, "y"), g(2, "z")].join(",") }

export function probe(): string {
  let y = 1
  switch (y) {
    case 1: { let y = 5; return String(y) }
    default: return "d"
  }
}

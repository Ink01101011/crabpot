class Box { v = 1 }
function f(): string {
  const Box = { v: 2 }
  return String(Box.v)
}
export function probe(): string { return f() + String(new Box().v) }

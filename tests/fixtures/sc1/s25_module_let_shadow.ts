let counter = 0
function bump(): number { counter += 1; return counter }
function f(): string {
  let counter = 100
  counter += 1
  return String(counter) + "/" + String(bump())
}
export function probe(): string { return f() + "/" + String(counter) }

// for-in over an instance with members assigned in order.
class Row {
  constructor() { this.b = 1; this.a = 2 }
}
export function probe(): string {
  const keys: string[] = []
  for (const k in new Row()) { keys.push(k) }
  return JSON.stringify(keys)
}

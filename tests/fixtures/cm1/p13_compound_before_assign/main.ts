// Compound assignment to a member not assigned yet: undefined + 1 is NaN, undefined + 'a'.
class Acc {
  num() { this.n += 1; return this.n }
  str() { this.s += 'a'; return this.s }
  inc() { this.k++; return this.k }
}
export function probe(): string {
  const o = new Acc()
  return JSON.stringify([String(o.num()), o.str(), String(o.inc()), Object.keys(o)])
}

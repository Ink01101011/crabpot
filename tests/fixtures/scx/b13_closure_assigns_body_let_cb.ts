function run(cb: () => void): void { cb() }
export function probe(): string {
  const out: string[] = []
  for (const p of ['a', 'b']) {
    let comment: string | null = 'c' + p
    run(() => (comment = null))
    out.push(String(comment))
  }
  return out.join(',')
}

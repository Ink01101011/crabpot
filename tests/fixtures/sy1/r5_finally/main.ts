// A yield inside try/finally: JS runs the finally when a for-of break closes the
// generator (GY1: so does the loop here).
class G {
  log: string[] = [];
  *steps(): Generator<number> {
    try { yield 1; yield 2 } finally { this.log.push('finally') }
  }
}
export function probe(): string {
  const g = new G()
  for (const v of g.steps()) { if (v === 1) break }
  return JSON.stringify(g.log)
}

// A yield inside try/finally stays refused: JS runs the finally when a for-of break closes the
// generator, Python only at collection (GeneratorExit).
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

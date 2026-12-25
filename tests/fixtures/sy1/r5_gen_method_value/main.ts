// A generator method's object held in a variable (GY1: a loop left early closes
// it).
class G {
  *items(): Generator<number> { yield 1; yield 2 }
}
export function probe(): string {
  const it = new G().items()
  return JSON.stringify([...it])
}

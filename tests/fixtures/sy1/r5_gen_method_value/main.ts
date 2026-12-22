// A generator method's object held in a variable stays refused (a Python generator is not
// closed by a JS break).
class G {
  *items(): Generator<number> { yield 1; yield 2 }
}
export function probe(): string {
  const it = new G().items()
  return JSON.stringify([...it])
}

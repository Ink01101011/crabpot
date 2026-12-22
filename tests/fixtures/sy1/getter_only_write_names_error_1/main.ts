class B extends Error { set x(v: number) { } }
class S extends B { get x(): number { return 2 } }
export function probe(): string {
  const s = new S()
  try { s.x = 5; return 'no throw ' + s.x } catch (e) { return (e as Error).constructor.name + ': ' + (e as Error).message }
}

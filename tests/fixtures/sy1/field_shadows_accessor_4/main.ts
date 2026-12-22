class B extends Error { x = 1 }
class S extends B { get x(): number { return 99 } }
export function probe(): string {
  try { const s = new S(); return JSON.stringify([s.x, Object.keys(s)]) } catch (e) { return (e as Error).constructor.name + ': ' + (e as Error).message }
}

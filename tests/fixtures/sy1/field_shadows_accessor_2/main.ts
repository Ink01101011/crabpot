class B extends Error { get x(): number { return -1 } }
class S extends B { x = 1 }
export function probe(): string {
  try { const s = new S(); return JSON.stringify([s.x, Object.keys(s)]) } catch (e) { return (e as Error).constructor.name + ': ' + (e as Error).message }
}

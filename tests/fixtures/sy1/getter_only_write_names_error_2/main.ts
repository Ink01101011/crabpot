class S extends Error { get x(): number { return 2 } }
class P { get x(): number { return 2 } }
export function probe(): string {
  const r: string[] = []
  for (const o of [new S('m'), new S(), new P()] as any[]) {
    try { o.x = 5; r.push('no throw') } catch (e) { r.push((e as Error).constructor.name + ': ' + (e as Error).message) }
  }
  return JSON.stringify(r)
}

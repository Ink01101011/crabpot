// V8 names an Error receiver of a getter-only write by its builtin constructor, whatever its name or message.
class E extends Error { get x(): number { return 1 } }
class N extends Error { name = 'Custom'; get x(): number { return 1 } }
class Sub extends E {}
export function probe(): string {
  const r: string[] = []
  for (const o of [new E(), new E('msg'), new N('m'), new Sub('m')] as any[]) {
    try { o.x = 2; r.push('no throw') } catch (e) { r.push((e as Error).message) }
  }
  return JSON.stringify(r)
}

// Row B: `in` with a symbol key on a primitive is Node's TypeError.
export function probe(): string {
  const s = Symbol('k')
  try { return String(s in ('abc' as any)) } catch (e) { return (e as Error).name + ': ' + (e as Error).message }
}

// Row B: `sym + ''` throws in JS; refused at run time.
export function probe(): string {
  const s = Symbol('a')
  try { return (s as any) + '' } catch (e) { return (e as Error).name + ': ' + (e as Error).message }
}

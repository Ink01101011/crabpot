// Row B: a template literal of a symbol throws in JS; refused at run time.
export function probe(): string {
  const s = Symbol('a')
  try { return `${s}` } catch (e) { return (e as Error).name + ': ' + (e as Error).message }
}

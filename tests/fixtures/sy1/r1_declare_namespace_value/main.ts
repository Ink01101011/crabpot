// A `declare namespace` holding a value is ambient: nothing exists at run time.
declare namespace Ambient {
  const limit: number
}
export function probe(): string {
  try {
    return String(Ambient.limit)
  } catch (e) {
    return (e as Error).name + ': ' + (e as Error).message
  }
}

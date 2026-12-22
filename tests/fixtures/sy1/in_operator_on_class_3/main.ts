class C { static get t(): number { return 1 } }
export function probe(): string {
  try { return JSON.stringify(['s' in C, 't' in C]) } catch (e) { return (e as Error).constructor.name + ': ' + (e as Error).message }
}

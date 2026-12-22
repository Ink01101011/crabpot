export function probe(): string {
  let e: any = 'o'; let x: any = 'ox'; let r = ''
  for (let e: any = 'A', k = 0; k < 1; k++) {
    for (let x: any = 'C', j = 0; j < 1; j++) {
      try { throw new Error('t') } catch (e) { r += (e as Error).message }
      r += x
    }
    r += e + x
  }
  return r + e + x
}

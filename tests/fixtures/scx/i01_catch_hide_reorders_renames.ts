export function probe(): string {
  let e: any = 'o'
  let x: any = 'ox'
  let r = ''
  {
    let e: any = 'A'
    {
      let x: any = 'C'
      try { throw new Error('t') } catch (e) { r += (e as Error).message }
      r += x
    }
    r += e + x
  }
  return r + e + x
}

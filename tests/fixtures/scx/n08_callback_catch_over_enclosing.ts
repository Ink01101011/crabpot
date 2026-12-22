export function probe(): string {
  const e = 'E'
  const ys = [1, 2].map((n) => { let r = ''; try { if (n > 1) throw new Error('t' + n) } catch (e) { r += (e as Error).message } return r + e })
  return ys.join(',') + e
}

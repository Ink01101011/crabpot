export function probe(): string {
  const v = 'outer'
  const ys = ['a', 'b'].map((s) => { const v = s + '!'; return v })
  return ys.join(',') + v
}

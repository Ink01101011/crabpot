export function probe(): string {
  const x = 'o'
  const ys = ['a', 'b'].map((s) => { let r = ''; { const x = s; r += x } return r + x })
  return ys.join(',') + x
}

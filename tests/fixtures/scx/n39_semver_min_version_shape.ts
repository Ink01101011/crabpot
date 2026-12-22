export function probe(): string {
  const sets: number[][] = [[3, 1, 2], [], [5, 9]]
  let minver: number | null = null
  const seen: string[] = []
  for (let i = 0; i < sets.length; ++i) {
    const comparators = sets[i]
    let setMin: number | null = null
    let low: number | null = null
    comparators.forEach((c) => {
      if (setMin === null || c < setMin) setMin = c
      low = low === null ? c : Math.max(low, c)
    })
    seen.push(String(setMin) + '/' + String(low))
    if (setMin !== null && (minver === null || setMin < minver)) minver = setMin
  }
  return seen.join(',') + ':' + String(minver)
}

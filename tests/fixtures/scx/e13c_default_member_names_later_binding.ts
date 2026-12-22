const cfg = { size: 3 }
export function probe(): string {
  const { width = cfg.size, size = 1 } = {} as any
  return JSON.stringify([width, size])
}

const cfg = Object.freeze({ a: 1, b: 2 })
function f(): string {
  const cfg = { a: 5 } as any
  cfg.a = 6
  return JSON.stringify(cfg)
}
export function probe(): string { return f() + JSON.stringify(cfg) }

export function probe(): string {
  const x = 1
  try { { const r = [1].map(() => x); const x = 2; return String(r) + x } } catch (e) { return String(e) }
}

export function probe(): string {
  let x = 'o'
  const inner = (): string => { try { const r = x; const x = 'b'; return r + x } catch (e) { return String(e) } }
  x = 'O'
  return inner() + x
}

export function probe(): string {
  let x = 1
  try { { x++; let x = 2; return 'no' + x } } catch (e) { return String(e) + x }
}

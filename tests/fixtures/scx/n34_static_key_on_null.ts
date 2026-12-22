export function probe(): string {
  const nn: any = null
  try { const { b } = nn; return 'no' + b } catch (e) { return String(e) }
}

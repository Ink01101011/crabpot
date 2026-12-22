export function probe(): string {
  const [a, b, ...r] = [1]
  let msg = ""
  try { const o: any = null; const [p, ...q] = o; msg = String(p) + String(q) } catch (e: any) { msg = e.name + ": " + e.message }
  return JSON.stringify([a, b === undefined, r]) + msg
}

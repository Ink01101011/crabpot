function f({ a: { b } = {} }: any): string { return String(b) }
function g([{ c } = {}]: any): string { return String(c) }
export function probe(): string {
  const r: string[] = []
  try { r.push(f({ a: null })) } catch (e) { r.push(String(e)) }
  try { r.push(g([null])) } catch (e) { r.push(String(e)) }
  try { r.push(f({})) } catch (e) { r.push(String(e)) }
  return r.join(' / ')
}

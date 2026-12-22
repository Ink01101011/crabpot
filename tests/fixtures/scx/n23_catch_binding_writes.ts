export function probe(): string {
  const r: string[] = []
  try { throw new Error('a') } catch (e) { e = 1; e++; r.push(String(e)) }
  try { throw new Error('n') } catch (e) { let k = 0; [e, k] = [k, 9]; r.push(String(e) + k) }
  for (const x of ['p', 'q']) {
    try { throw new Error(x) } catch (e) { for (e of [x + '1']) {} r.push(String(e)) }
  }
  try { throw new Error('b') } catch (e) { const f = (): string => String(e); r.push(f()); e = 'c'; r.push(f()) }
  return r.join(',')
}

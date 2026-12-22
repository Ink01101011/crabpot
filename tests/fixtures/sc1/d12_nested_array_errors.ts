export function probe(): string {
  const out: string[] = []
  const vals: any[] = [[5], [null], [{}], [undefined], [[7, 8]]]
  for (const v of vals) {
    try { const [[x]] = v; out.push("ok " + x) } catch (e: any) { out.push(e.name + ": " + e.message) }
  }
  try { const [{ b }] = [undefined] as any[]; out.push(String(b)) } catch (e: any) { out.push(e.name + ": " + e.message) }
  return out.join(" / ")
}

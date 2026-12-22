export function probe(): string {
  const out: string[] = []
  let x = 5
  for (let k = 0; k < 2; k++) {
    try { out.push(String(x)); } catch (e: any) { out.push(e.name) }
    {
      try { out.push(String(x)); let x = k; out.push("in" + x) } catch (e: any) { out.push(e.name + ": " + e.message) }
    }
  }
  return out.join(",") + "|" + x
}

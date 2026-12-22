function before({ indent, options: { commentString } }: any, lines: string[]): string {
  return indent + commentString + lines.length
}
export function probe(): string {
  const out = [before({ indent: "i", options: { commentString: "c" } }, [])]
  try { before({ indent: "i" }, []) } catch (e: any) { out.push(e.name + ": " + e.message) }
  try { before(undefined, []) } catch (e: any) { out.push(e.name + ": " + e.message) }
  return out.join(" / ")
}

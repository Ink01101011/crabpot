function show(ctx: any): string {
  const { indent, options: { commentString, simpleKeys } } = ctx
  return [indent, commentString, simpleKeys].join("|")
}
export function probe(): string {
  const out = [show({ indent: ">", options: { commentString: "#", simpleKeys: false } })]
  try { show({ indent: ">" }) } catch (e: any) { out.push(e.name + ": " + e.message) }
  try { show({ indent: ">", options: null }) } catch (e: any) { out.push(e.name + ": " + e.message) }
  return out.join(" / ")
}

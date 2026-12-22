// A member write to a getter-only accessor (strict TypeError in JS).
class G {
  get size() { return 1 }
  grow() { this.size = 2 }
}
export function probe(): string {
  const o = new G(), out = []
  try { o.grow() } catch (e) { out.push(e instanceof TypeError, e.message) }
  out.push(o.size)
  return JSON.stringify(out)
}

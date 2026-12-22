// `this.f()` for a member assigned later: Node's "this.f is not a function" before.
class Hook {
  run() { return this.f() }
  set() { this.f = () => 'ok' }
}
export function probe(): string {
  const o = new Hook(), out = []
  try { out.push(o.run()) } catch (e) { out.push(e instanceof TypeError, e.message) }
  o.set()
  out.push(o.run())
  return JSON.stringify(out)
}

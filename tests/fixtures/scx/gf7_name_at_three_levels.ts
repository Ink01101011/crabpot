let r: any = 'outer'

// A parameter (plain, default, rest, destructured, written, of a nested function).
function plain(): any { const h = (o: any, r: any) => o + r; const r = h(1, 2); return r + h(r, r) }
function callback(): any { const r = [1, 2].map((r) => r + 1); return r.join('-') }
function reduced(): any { const r = [1, 2].reduce((a, r) => { const z = a + r; return z }, 5); return r }
function method(): any { const h = { get(o: any, r: any) { return o + r } }; const r = h.get(1, 2); return r }
function classMethod(): any { class K { m(r: any) { return r + 1 } } const r = new K().m(1); return r }
function trap(): any {
  const p: any = new Proxy({ a: 3 }, { get(o: any, k: any, r: any) { return Reflect.get(o, k, r) } })
  const r = p.a
  return r
}
function written(): any { const h = (r: any) => { r += 1; r++; return r }; const r = h(1); return r }
function defaults(): any { const h = (r = 4, s = r + 1) => r * s; const r = h(); return r + h(1) }
function rest(): any { const h = (...r: any[]) => r.length; const r = h(1, 2, 3); return r }
function pattern(): any { const h = ({ q: r = 7 }: any) => r + 1; const r = h({}); return r }
function nested(): any { const h = (r: any) => ((r: any) => r + 1)(r * 2) + r; const r = h(10); return r }
function recursive(): any { const h = (r: any): any => { if (r > 3) return r; return h(r + 1) }; const r = h(1); return r }

// A local of the nested function: a block `const`, a function, a class.
function block(): any { const h = () => { { const r = 5; return r } }; const r = h(); return r }
function inner(): any { const h = () => { function r(x: any) { return x + 1 } return r(1) }; const r = h(); return r }
function klass(): any { const h = () => { class r { static v() { return 5 } } return r.v() }; const r = h(); return r }

// The enclosing declaration has a per-iteration cell: the parameter is not the cell.
function cell(): any {
  const out: any[] = []
  for (let i = 0; i < 2; i++) {
    let r: any = i
    out.push(() => r)
    const h = (r: any) => { r += 1; return r }
    r = h(r) + 5
  }
  return out.map((f) => f()).join('-')
}

// The dead zone itself stays Node's ReferenceError.
function dead(): any {
  try { const h = (r: any) => r; const r: any = h(1) + r; return r } catch (e) { return (e as Error).message }
}
function deadWrite(): any {
  let m: any = ''
  try { const h = (r: any) => { r = 5; return r }; m += h(1); r = 2; let r: any } catch (e) { m += (e as Error).name }
  return m
}

export function probe(): string {
  const out: any[] = [r]
  for (const f of [plain, callback, reduced, method, classMethod, trap, written, defaults, rest, pattern, nested, recursive,
    block, inner, klass, cell, dead, deadWrite]) out.push(f())
  out.push(r)
  r = 'changed'
  out.push(r)
  return out.join('\n')
}

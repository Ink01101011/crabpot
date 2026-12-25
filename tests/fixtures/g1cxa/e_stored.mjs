function T(f) { try { return JSON.stringify(f()); } catch (e) { return e.name + ': ' + e.message; } }
function getNative(o, k) { return o[k]; }
const dp = getNative(Object, 'defineProperty');
function hide(p) { dp(p, 'h', { value: 1, enumerable: false }); return p; }
function show(o) { return [Object.keys(o), o.h]; }
// E3: stored in an array, a property, a Map, a class field, a default, a conditional, an assignment chain.
class Box { v = { f: 1 }; constructor() { this.w = { g: 1 }; } }
function opt(o = { dflt: 1 }) { return hide(o); }
export function probe() {
  const r = [];
  const a = { x: 1 }; const list = [a]; hide(list[0]); r.push(show(a));
  const b = { x: 1 }; const outer = { b }; hide(outer.b); r.push(show(b));
  const c = { x: 1 }; const m = new Map(); m.set('c', c); hide(m.get('c')); r.push(show(c));
  const box = new Box(); hide(box.v); hide(box.w); r.push(show(box.v), show(box.w));
  r.push(show(opt()));
  const d = { x: 1 }, e = { y: 1 }; hide(r.length > 2 ? d : e); r.push(show(d), show(e));
  let f, g; f = g = { x: 1 }; hide(g); r.push(show(f));
  let n = null; const s = n || { s: 1 }; hide(s); r.push(show(s));
  let t; (t ??= { t: 1 }); hide(t); r.push(show(t));
  const [u] = [{ u: 1 }]; hide(u); r.push(show(u));
  const { v } = { v: { vv: 1 } }; hide(v); r.push(show(v));
  return JSON.stringify(r);
}

function T(f) { try { return JSON.stringify(f()); } catch (e) { return e.name + ': ' + e.message; } }
function getNative(o, k) { return o[k]; }
const dp = getNative(Object, 'defineProperty');
function hide(p) { dp(p, 'h', { value: 1, enumerable: false }); return p; }
function show(o) { return [Object.keys(o), o.h]; }
// D1-D4: no use of these literals can write a descriptor; each stays a dict.
function read(p) { return p.a + (p.b || 0); }
function twice(p) { return read(p) * 2; }
export function probe() {
  hide({});
  const r = [];
  const o = { a: 1, b: 2 }; o.c = 3; o['d'] = 4; delete o.b; r.push(o.a + o.c, 'b' in o, 'c' in o, typeof o, o === o);
  for (const k in o) r.push(k);
  r.push(Object.keys(o), Object.values(o), Object.entries(o), Object.hasOwn(o, 'a'), JSON.stringify(o), String(o), `${o}`);
  const s = { ...o, z: 1 }; r.push(s.z, Object.assign({}, o).c);
  const g = Object.freeze({ a: 1 }); r.push(Object.isFrozen(g), Object.getOwnPropertyDescriptor(g, 'a').writable);
  const p = { a: 5 }; r.push(read(p), twice(p), twice({ a: 1, b: 1 }));
  const desc = { value: 7, enumerable: true }; const t = Object.defineProperty({}, 'v', desc); r.push(Object.keys(t), t.v);
  const proto = { hi: 'hi' }; const child = Object.create(proto); child.x = 1; r.push(child.hi, Object.keys(child));
  const { a, ...rest } = { a: 1, b: 2 }; r.push(a, rest);
  const n = new Object(); n.x = 1; r.push(n.x); const q = Object.fromEntries([['x', 1]]); r.push(q.x);
  return JSON.stringify(r);
}

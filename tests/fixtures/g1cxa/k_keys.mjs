function T(f) { try { return JSON.stringify(f()); } catch (e) { return e.name + ': ' + e.message; } }
// K1-K4 in a unit that makes symbols: string, numeric and array writes, and the ones that are symbols.
const tag = Symbol('t');
const nameA = 'a', nameB = 'b';
const table = {}; table[nameA] = table[nameB] = true;
const shared = {}; const chained = shared.t = {};
function put(o, k, v) { o[k] = v; return o; }
export function probe() {
  const r = [];
  const out = []; let i = 0; out[i++] = 'x'; out[i++] = 'y'; r.push(out.join());
  const bytes = new Uint8Array(4); bytes['b'.charCodeAt(0) - 96] = 9; r.push(Array.from(bytes));
  let mixed = 'm'; const o = { x: 1 }; o[mixed] = 1; mixed = tag; o[mixed] = 2; r.push(Object.keys(o), o[tag]);
  let late; const p = {}; late = 'l'; const setLate = () => { late = tag; }; setLate(); p[late] = 3; r.push(Object.keys(p), p[tag]);
  chained[r.length > 0 ? tag : 'n'] = 4; r.push(shared.t[tag], Object.keys(shared.t));
  const q = put({ y: 1 }, tag, 5); r.push(q[tag], Object.keys(q));
  const lit = { [r.length > 0 ? tag : 'n']: 6, z: 1 }; r.push(lit[tag], Object.keys(lit));
  const copy = { ...lit }; r.push(copy[tag]); r.push(Object.assign({}, lit)[tag]);
  let u = 0; const c = {}; c[tag] = 1; c[tag]++; c[tag] += 2; r.push(c[tag], u);
  r.push(Object.keys(table));
  return JSON.stringify(r);
}

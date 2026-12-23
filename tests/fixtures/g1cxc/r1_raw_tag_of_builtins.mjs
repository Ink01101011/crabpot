// lodash's getRawTag, in strict code, on many instances of each builtin.
const tagSym = Symbol.toStringTag, own = Object.prototype.hasOwnProperty, str = Object.prototype.toString;
function raw(value) {
  let isOwn = own.call(value, tagSym), tag = value[tagSym], unmasked = false, msg = '';
  try { value[tagSym] = undefined; unmasked = true; } catch (e) { msg = e.name + ': ' + e.message; }
  return [isOwn, tag, unmasked, msg, str.call(value)].join('|');
}
export function probe() {
  const out = [];
  for (let i = 1; i < 3; i++) {
    const b = new ArrayBuffer(i * 8);
    const vs = [b, new DataView(b), new Uint8Array(b), new Uint32Array(b), Promise.resolve(i), new Map([[i, i]]), new Set([i]), new WeakMap(), new WeakSet()];
    for (const v of vs) { out.push(tagSym in Object(v), raw(v), raw(v)); const again = v; out.push(tagSym in again); }
  }
  return out.join('\n').replace(/\n/g, ' ; ');
}

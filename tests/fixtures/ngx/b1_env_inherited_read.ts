// J105-NGX (B1): reading an Object.prototype name the environment does not hold is Node's inherited function,
// which the subset does not model: refused at run time (as for a plain object), never `undefined`.
export function probe(): void {
  // J105-NGX (merge of FM #91): `typeof x.constructor` is FM's `_js_typeof_get` (Node's 'function', no read); the
  // value itself is the inherited read.
  const read = process.env.constructor;
  console.log(typeof read);
}

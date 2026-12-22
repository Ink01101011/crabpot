// J105-NGR rule: reading an Object.prototype name off a host object is an inherited read: refused loudly.
export function probe(): void {
  // J105-NGX (merge of FM #91): `typeof x.toString` is FM's `_js_typeof_get`; the value itself is the inherited read.
  const read = (navigator as any).toString;
  console.log(typeof read);
}

// An object's own property under a builtin's name that holds no function: the call is Node's TypeError, and its
// arguments ran.
function answer(f: () => any): any {
  try {
    const r = f();
    return [typeof r, r == true, r ? 1 : 0, r + '!'];
  } catch (e: any) {
    return [e.name, e.message];
  }
}
export function probe(): string {
  const out: any[] = [];
  let n = 0;
  const nil: any = { hasOwnProperty: null, propertyIsEnumerable: null, toString: null, a: 1 };
  const gone: any = { hasOwnProperty: undefined, toString: undefined, a: 1 };
  const plain: any = { hasOwnProperty: 1, toString: 's', set: true, has: [1], delete: {}, a: 1 };
  const made: any = { hasOwnProperty: new Set([1]), toString: /x/, has: -1, call: `t`, bind: 1 + 2, a: 1 };
  for (const o of [nil, gone, plain, made, { a: 1 } as any]) {
    out.push(answer(() => o.hasOwnProperty((n++, 'a'))));
    out.push(answer(() => o.toString((n++, 16))));
  }
  out.push(answer(() => nil.propertyIsEnumerable('a')));
  out.push(answer(() => plain.set('k')), answer(() => plain.has('k', 'l')), answer(() => plain.delete('k', 'l')));
  out.push(answer(() => made.has('k', 'l')), answer(() => made.call(null, 1)), answer(() => made.bind(null, 1)));
  out.push(n);
  return JSON.stringify(out);
}

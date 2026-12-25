// The name is written through a key only the run knows: it may be any method's.
const own: any = (...a: any[]) => a.join('|') + 'own';
function build(k: any): any {
  const o: any = { a: 1 };
  o[k] = own;
  return o;
}
function sum(xs: any, by: any): any {
  let out = '';
  for (const x of xs) out = out + x.toString(by) + ';';
  return out;
}
function nest(n: any, o: any): any {
  const c: any = { ...o, ['to' + 'String']: (r: any) => n + ':' + r };
  return n ? c.toString(8) + nest(n - 1, c) : c.toString(2);
}
export function probe(): string {
  const names = ['toString', 'hasOwnProperty', 'set', 'has', 'delete', 'call', 'apply', 'bind'];
  const [ts, hop, set, has, del, call, apply, bind] = names.map(build);
  const lit: any = { [names[1]]: null, a: 1 };
  const made: any = Object.fromEntries(names.map((n) => [n, own]));
  let bad = '';
  try {
    lit.hasOwnProperty('a');
  } catch (e: any) {
    bad = e.name + e.message;
  }
  const f = function (this: any, x: any) { return x * 2; };
  const again = ts;
  let i = 0;
  const r = again.toString((i++, i));
  return JSON.stringify([
    ts.toString(16) == '16own', hop.hasOwnProperty('a') + 1, set.set('k'), has.has('k', 'l'),
    del.delete('k', 'l'), call.call(null, 1), apply.apply(null, [1]), bind.bind(null, 1),
    made.toString(2), made.hasOwnProperty('zz') ? 1 : 0, bad, r, i,
    sum([255, ts, 'x', [1, 2], true, { a: 1 }], 16), nest(2, {}),
    ts.hasOwnProperty('a'), new Set([1]).has(1), f.call(null, 4), f.apply(null, [5]),
  ]);
}

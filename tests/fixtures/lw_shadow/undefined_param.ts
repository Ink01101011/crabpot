// A parameter, a local or an import named `undefined` is that binding, not the global: `== undefined`,
// `!= undefined`, what they narrow, and the forms that read an `undefined` literal.
function loop(xs: any[]): string {
  let out = '';
  const eq = (undefined: any, x: any) => (x == undefined ? 'e' : 'n') + (x != undefined ? 'n' : 'e');
  for (const x of xs) out += eq(1, x) + (x == undefined ? 'U' : 'D') + eq(null, x) + ';';
  return out;
}
function narrow(undefined: any, x: any): any {
  if (x != undefined) return x === null ? 'null' : x.length;
  return x === null || x === void 0 ? 'nullish' : typeof x;
}
function chain(undefined: any, o: any): string {
  return [o?.x == undefined, o?.x?.y != undefined, undefined == o?.x].join();
}
function filter(undefined: any, xs: any[]): string {
  return xs.filter((x) => x != undefined).length + ',' + xs.findIndex((x) => x == undefined);
}
function second(undefined: any): string {
  const o: any = undefined;
  o.a = 2;
  undefined.b = 3;
  return [o == undefined, o != undefined, undefined.a, o.b].join();
}
function depth(undefined: any, n: any): string {
  return n == undefined ? 'end' + n : depth(undefined, n - 1) + (n != undefined);
}
function local(x: any): boolean {
  const undefined: any = 7;
  return x == undefined;
}
function lastIndex(undefined: any): any {
  const r = /a/g;
  r.lastIndex = undefined;
  return r.exec('aba')?.index;
}
function siblings(): string {
  let out = '';
  const f = (undefined: any) => { out += 7 == undefined; };
  { f(7); }
  { f(8); }
  return out + (null == undefined);
}
export function probe(): string {
  return JSON.stringify([
    loop([1, null, undefined, 0]), narrow('q', null), narrow('q', 'abc'), narrow(null, null), narrow(5, 5),
    chain(1, { x: 1 }), chain(1, null), filter(1, [1, null, 2, void 0, 1]), second({}), depth(1, 3),
    local(7), local(null), lastIndex(1), siblings(),
  ]);
}

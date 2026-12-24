// A property of a Map's or Set's method name given later to a function: the call runs it with its own arguments.
function own(...a: any[]): any { return a.length + ':' + a.join('|'); }
function two(a: any, b: any): any { return String(a) + String(b); }
function t(f: () => any): any {
  try {
    const r = f();
    return [typeof r, r + '!'];
  } catch (e: any) {
    return e.name;
  }
}
const calls = (o: any): any => [
  t(() => o.has()), t(() => o.has(1)), t(() => o.has(1, 2)), t(() => o.has(1, 2, 3)),
  t(() => o.set()), t(() => o.set('k')), t(() => o.set('k', 2)), t(() => o.set('k', 2, 3)),
  t(() => o.delete()), t(() => o.delete(1)), t(() => o.delete(1, 2)), t(() => o.delete(1, 2, 3)),
];
export function probe(): string {
  const out: any[] = [];
  for (const make of [() => function g() {}, () => () => 1]) {
    const o: any = make();
    o.has = own; o.set = own; o.delete = own;
    out.push(calls(o));
    o.has = two; o.set = two; o.delete = two;
    out.push(calls(o));
  }
  return JSON.stringify(out);
}

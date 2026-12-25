// `x instanceof M` with `const M = Map` (or `Date`) is `x instanceof Map`: through a module alias, a local
// one, one made in a loop, and one whose builtin a parameter shadows.
const M = Map;
const D = Date;
const values: any[] = [new Map(), new M([[1, 2]]), new Set(), new Date(0), new D(NaN), {}, [], null, undefined, 5, 'Map', new WeakMap(), M, D];
const bits = (test: (v: any) => boolean) => values.map((v) => (test(v) ? 1 : 0)).join('');
function local(v: any): boolean {
  const L = Map;
  return v instanceof L;
}
function looped(vs: any[]): string {
  let out = '';
  for (const v of vs) {
    const A = Map;
    const B = Date;
    out += v instanceof A ? 'm' : v instanceof B ? 'd' : '-';
  }
  return out;
}
class K {}
const shadowed = (Map: any, v: any) => v instanceof M && !(v instanceof Map);
export function probe(): string {
  return JSON.stringify([
    bits((v) => v instanceof M), bits((v) => v instanceof Map), bits((v) => v instanceof D),
    bits((v) => v instanceof Date), bits(local), looped(values), shadowed(K, new M()), !(values[0] instanceof M),
  ]);
}

function go(Object: any, Array: any, Float64Array: any): any { const O = Object; const A = Array; const out: any[] = [O.keys({ a: 1 }), A.isArray([])]; { const t = new Float64Array(2); out.push(t.w); } for (const O of [{ keys: () => 'lp' }]) out.push(O.keys()); return out; }
class W { w = 'w'; }
function run(): any { return go({ keys: () => 'pk' }, { isArray: () => 'pa' }, W); }
export function probe(): string {
  return JSON.stringify(run());
}

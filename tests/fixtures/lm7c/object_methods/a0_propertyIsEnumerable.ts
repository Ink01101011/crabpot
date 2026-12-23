const cb = (x: any): any => x;
function go(r: any): any { return r.propertyIsEnumerable(); }
function run(): any { const q: any = { propertyIsEnumerable(...x: any[]) { return 'Q' + x.length + typeof x[0] + typeof x[1]; } }; const s = go(q); return [s, typeof cb]; }
export function probe(): string {
  return JSON.stringify(run());
}

function h(...x: any[]): any { return x; }
function w(this: any, a: any, b: any): any { return h.apply(null, arguments as any); }
function run(): any { const o = { apply: (...x: any[]) => 'o' + x.length }; return [w(1, 2), o.apply(1)]; }
export function probe(): string {
  return JSON.stringify(run());
}

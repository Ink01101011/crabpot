function go(r: any): any { return r.hit(1); }
function run(): any { const K = class { hit(x: any) { return 'e' + x; } }; return go(new K()); }
export function probe(): string {
  return JSON.stringify(run());
}

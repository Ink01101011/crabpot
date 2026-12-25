function go(r: any): any { return r.hit(1); }
function run(): any { class E extends Error { hit(x: any) { return this.message + x; } } return go(new E('m')); }
export function probe(): string {
  return JSON.stringify(run());
}

function go(r: any): any { return r.hit(1); }
class B { base() { return 'b'; } }
function run(): any { class K extends B { hit(x: any) { return this.base() + x; } } return go(new K()); }
export function probe(): string {
  return JSON.stringify(run());
}

class M { hit(x: any) { return 'm' + x; } }
function go(r: any): any { return r.hit(1); }
function run(): any { class K { hit(x: any) { return 'k' + x; } } return [go(new K()), go(new M())]; }
export function probe(): string {
  return JSON.stringify(run());
}

function go(r: any): any { return r.hit(1); }
function run(): any { class K { hit(x: any) { return 'k' + x; } } class F { hit = (x: any) => 'f' + x; } return [go(new K()), go(new F())]; }
export function probe(): string {
  return JSON.stringify(run());
}

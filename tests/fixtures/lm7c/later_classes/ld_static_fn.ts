function go(r: any): any { return r.hit(1); }
function f(): any { return 1; }
f.hit = (x: any) => 'fn' + x;
function run(): any { class K { hit(x: any) { return 'k' + x; } } return [go(new K()), go(f)]; }
export function probe(): string {
  return JSON.stringify(run());
}

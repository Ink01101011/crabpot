function go(r: any): any { return r.hit(1); }
function a(): any { class K { hit(x: any) { return 'a' + x; } } return go(new K()); }
function b(): any { class K { hit(x: any) { return 'b' + x; } } return go(new K()); }
function run(): any { return [a(), b(), go({ hit: (x: any) => 'o' + x })]; }
export function probe(): string {
  return JSON.stringify(run());
}

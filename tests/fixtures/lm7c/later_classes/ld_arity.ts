function go(r: any): any { return [r.hit(), r.hit(1), r.hit(1, 2, 3)]; }
function run(): any { class K { hit(a: any, b: any) { return [a === undefined, b === undefined]; } } return go(new K()); }
export function probe(): string {
  return JSON.stringify(run());
}

function go(r: any): any { return r.name; }
function run(): any { class K { name(...x: any[]) { return 'K' + x.length; } } return [go({ name: 5 }), new K().name(1)]; }
export function probe(): string {
  return JSON.stringify(run());
}

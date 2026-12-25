function go(r: any): any { return r.value; }
function run(): any { class K { value(...x: any[]) { return 'K' + x.length; } } return [go({ value: 5 }), new K().value(1)]; }
export function probe(): string {
  return JSON.stringify(run());
}

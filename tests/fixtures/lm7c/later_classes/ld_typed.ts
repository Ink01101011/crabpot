type P = { value: number; hit: (x: number) => number };
function go(p: P): any { return [p.value, p.hit(2)]; }
function run(): any { class K { value() { return 1; } hit(x: any) { return x; } } return [go({ value: 3, hit: (x) => x * 2 }), new K().value()]; }
export function probe(): string {
  return JSON.stringify(run());
}

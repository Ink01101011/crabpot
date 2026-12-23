function go(p: RegExp, x: any): any { const out: any[] = [p.test('b')]; for (const p of [x]) { out.push(p.test('a', 'b', 'c')); } return out; }
function run(): any { return go(/b/, { test: (...a: any[]) => a.length }); }
export function probe(): string {
  return JSON.stringify(run());
}

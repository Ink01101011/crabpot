function go(x: any): any { const out: any[] = []; { const p: { a: number } = { a: 1 }; out.push(p.a); } { const p = x; out.push(p.test('a', 'b', 'c')); } return out; }
function run(): any { return go({ test: (...a: any[]) => a.length }); }
export function probe(): string {
  return JSON.stringify(run());
}

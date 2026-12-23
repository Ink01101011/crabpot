function go(x: any): any { const out: any[] = []; { const p: string = 'abc'; out.push(p.includes('b')); } { const p: any = x; out.push(p.test('a', 'b', 'c')); } return out; }
function run(): any { return go({ test: (...a: any[]) => a.length }); }
export function probe(): string {
  return JSON.stringify(run());
}

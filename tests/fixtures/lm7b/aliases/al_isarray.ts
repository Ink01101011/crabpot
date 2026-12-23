function go(x: any): any { const out: any[] = []; { const A = Array; out.push(A.isArray(x)); } for (const A of [{ isArray: (y: any) => 'mine' }] as any[]) { out.push(A.isArray(x)); } return out; }
function run(): any { return go([]); }
export function probe(): string {
  return JSON.stringify(run());
}

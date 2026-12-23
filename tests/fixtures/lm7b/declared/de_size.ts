type P = { size: number };
function go(x: any): any { const out: any[] = []; { const p: P = x; out.push(p.size); } { const p: any = new Map([[1, 2]]); out.push(p.size); } { const p: any = new Set([1]); out.push(p.size); } return out; }
function run(): any { return go({ size: 9 }); }
export function probe(): string {
  return JSON.stringify(run());
}

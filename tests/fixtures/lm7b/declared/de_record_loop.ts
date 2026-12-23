function go(y: any): any { const out: any[] = []; for (const x of [y] as Record<string, number>[]) { out.push(x['length']); } { const x: Record<string, number> = y; out.push(x['length']); } { const x: any = 'abc'; out.push(x['length']); } return out; }
function run(): any { return go({ map: 9 }); }
export function probe(): string {
  return JSON.stringify(run());
}

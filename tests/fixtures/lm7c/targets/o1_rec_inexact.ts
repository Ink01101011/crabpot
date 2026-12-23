function run(): any { const rows: any[] = [[1]]; rows.push([2, 3]); const out: any[] = []; for (const [w] of rows) { out.push(w); } return out; }
export function probe(): string {
  return JSON.stringify(run());
}

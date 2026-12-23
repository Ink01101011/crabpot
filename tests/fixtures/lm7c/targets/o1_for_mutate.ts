function run(): any { const rows = [[1], [2]]; const out: any[] = []; for (const [w] of rows) { out.push(w); rows[1].push(7); } out.push(rows); return out; }
export function probe(): string {
  return JSON.stringify(run());
}

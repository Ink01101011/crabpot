function go(xs: number[][]): any { const out: any[] = []; for (const [w] of xs) { out.push(w); } return out; }
function run(): any { return [go([[1], [2]]), go([[], [3, 4]])]; }
export function probe(): string {
  return JSON.stringify(run());
}

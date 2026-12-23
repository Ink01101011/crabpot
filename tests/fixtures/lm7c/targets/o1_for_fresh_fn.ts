function mk(i: number): any { return [[i], [i + 1]]; }
function run(): any { const out: any[] = []; for (const [w] of mk(3)) { out.push(w); } return out; }
export function probe(): string {
  return JSON.stringify(run());
}

function run(): any { const xs = [[1], [2]]; const out: any[] = []; for (const [w] of xs) { out.push(w); } return out; }
export function probe(): string {
  return JSON.stringify(run());
}

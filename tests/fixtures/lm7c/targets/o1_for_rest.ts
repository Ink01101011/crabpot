function run(): any { const out: any[] = []; for (const [...w] of [[1], [2]]) { out.push(w); } return out; }
export function probe(): string {
  return JSON.stringify(run());
}

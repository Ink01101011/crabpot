function run(): any { const out: any[] = []; for (const [, w] of [[1, 5], [2, 6]]) { out.push(w); } return out; }
export function probe(): string {
  return JSON.stringify(run());
}

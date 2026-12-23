function run(): any { const out: any[] = []; for (const [w = 9] of [[undefined], [2]]) { out.push(w); } return out; }
export function probe(): string {
  return JSON.stringify(run());
}

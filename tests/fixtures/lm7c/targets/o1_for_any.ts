function run(): any { const out: any[] = []; for (const [w] of [['kk'], ['lll']] as any[]) { out.push(w); } return out; }
export function probe(): string {
  return JSON.stringify(run());
}

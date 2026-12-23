function run(): any { const out: any[] = []; for (const [w] of [['kk'], ['lll']]) { out.push(w.length, w[1], w); } return out; }
export function probe(): string {
  return JSON.stringify(run());
}

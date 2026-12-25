function go(n: number): any { const out: any[] = []; for (const [w] of [[n], [n + 1]]) { if (n > 0) out.push(go(n - 1)); out.push(w); } return out; }
function run(): any { return go(2); }
export function probe(): string {
  return JSON.stringify(run());
}

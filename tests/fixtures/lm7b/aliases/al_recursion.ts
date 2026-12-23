function go(x: any, n: number): any { const out: any[] = []; { const O = Object; out.push(O.keys(x)); if (n > 0) out.push(go(x, n - 1)); } for (const O of [{ keys: (y: any) => 'mine' + n }]) { out.push(O.keys(x)); } return out; }
function run(): any { return go({ a: 1 }, 1); }
export function probe(): string {
  return JSON.stringify(run());
}

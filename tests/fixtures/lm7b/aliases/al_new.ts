function go(x: any): any { const out: any[] = []; { const M = Map; const m = new M(); out.push(m instanceof M); } { class Q { v = 5; } const M: any = Q; const m = new M(); out.push(m.v, m instanceof M); } return out; }
function run(): any { return go(1.5); }
export function probe(): string {
  return JSON.stringify(run());
}

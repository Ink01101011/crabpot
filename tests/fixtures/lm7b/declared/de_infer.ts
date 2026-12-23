function mk(): { map: string } { return { map: 'm' }; }
function go(y: any): any { const out: any[] = []; { const p = mk(); out.push(p.map); } { const p = y; out.push(typeof p.map); } return out; }
function run(): any { return go({ map: 1 }); }
export function probe(): string {
  return JSON.stringify(run());
}

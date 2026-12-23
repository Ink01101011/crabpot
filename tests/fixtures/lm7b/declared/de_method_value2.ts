type P = { map: number };
function go(x: P): any { const out: any[] = []; out.push(x.map); { const x: any = [1, 2]; out.push(typeof x.map); } return out; }
function run(): any { return go({ map: 9 }); }
export function probe(): string {
  return JSON.stringify(run());
}

function go(x: any): any { const out: any[] = []; { const E = Error; out.push(new E('a').message); } { const E: any = class { message = 'mine'; constructor(m: any) {} }; out.push(new E('a').message); } return out; }
function run(): any { return go(1.5); }
export function probe(): string {
  return JSON.stringify(run());
}

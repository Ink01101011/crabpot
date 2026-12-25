function go(r: any, log: any[]): any { return r.hit(log.push('x')); }
function run(): any { const log: any[] = []; class K { hit(x: any) { return x; } } return [go(new K(), log), log]; }
export function probe(): string {
  return JSON.stringify(run());
}

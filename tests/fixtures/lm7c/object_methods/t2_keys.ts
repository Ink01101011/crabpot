function go(r: any): any { try { return r.keys(16); } catch (e: any) { return 'E' + e.constructor.name; } }
class K { keys(...x: any[]) { return 'K' + x.length; } }
function run(): any { const o: any = { keys: (...x: any[]) => 'O' + x.length + x[0] }; const p: any = {}; p.keys = (...x: any[]) => 'P' + x.length + x[0]; const q: any = { keys(...x: any[]) { return 'Q' + x.length + x[0]; } }; return [go(o), go(p), go(q), go(new K())]; }
export function probe(): string {
  return JSON.stringify(run());
}

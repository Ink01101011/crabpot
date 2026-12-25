function go(r: any): any { try { return r.toString(16); } catch (e: any) { return 'E' + e.constructor.name; } }
class K { toString(...x: any[]) { return 'K' + x.length; } }
function run(): any { const o: any = { toString: (...x: any[]) => 'O' + x.length + x[0] }; const p: any = {}; p.toString = (...x: any[]) => 'P' + x.length + x[0]; const q: any = { toString(...x: any[]) { return 'Q' + x.length + x[0]; } }; return [go(o), go(p), go(q), go(new K())]; }
export function probe(): string {
  return JSON.stringify(run());
}

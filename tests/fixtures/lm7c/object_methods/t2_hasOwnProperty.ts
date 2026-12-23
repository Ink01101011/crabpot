function go(r: any): any { try { return r.hasOwnProperty(16); } catch (e: any) { return 'E' + e.constructor.name; } }
class K { hasOwnProperty(...x: any[]) { return 'K' + x.length; } }
function run(): any { const o: any = { hasOwnProperty: (...x: any[]) => 'O' + x.length + x[0] }; const p: any = {}; p.hasOwnProperty = (...x: any[]) => 'P' + x.length + x[0]; const q: any = { hasOwnProperty(...x: any[]) { return 'Q' + x.length + x[0]; } }; return [go(o), go(p), go(q), go(new K())]; }
export function probe(): string {
  return JSON.stringify(run());
}

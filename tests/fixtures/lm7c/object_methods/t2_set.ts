function go(r: any): any { try { return r.set(16); } catch (e: any) { return 'E' + e.constructor.name; } }
class K { set(...x: any[]) { return 'K' + x.length; } }
function run(): any { const o: any = { set: (...x: any[]) => 'O' + x.length + x[0] }; const p: any = {}; p.set = (...x: any[]) => 'P' + x.length + x[0]; const q: any = { set(...x: any[]) { return 'Q' + x.length + x[0]; } }; return [go(o), go(p), go(q), go(new K())]; }
export function probe(): string {
  return JSON.stringify(run());
}

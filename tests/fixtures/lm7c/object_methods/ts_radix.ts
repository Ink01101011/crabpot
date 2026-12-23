function go(r: any, k: any): any { try { return r.toString(k); } catch (e: any) { return e.constructor.name + e.message; } }
function run(): any { return [go(5, 1), go(5, 37), go(5, undefined), go({ toString: (...a: any[]) => a.length }, undefined)]; }
export function probe(): string {
  return JSON.stringify(run());
}

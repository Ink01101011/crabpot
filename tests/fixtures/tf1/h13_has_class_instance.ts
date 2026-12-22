function show(v: any): string {
  if (v === undefined) return "undefined";
  if (typeof v === "number" && Object.is(v, -0)) return "-0";
  if (typeof v === "number" && v !== v) return "NaN";
  if (Array.isArray(v)) return "[" + v.map((x: any) => show(x)).join(",") + "](" + v.length + ")";
  return typeof v + ":" + JSON.stringify(v);
}
function u(text: string): any { return JSON.parse(text); }
class P { a = 1; m() { return 1; } }
export function probe(): string {
  const p: any = new P(); const k: any = u('"a"'); return String(Object.prototype.hasOwnProperty.call(p, k)) + String(Object.prototype.hasOwnProperty.call(p, u('"m"')));
}

function show(v: any): string {
  if (v === undefined) return "undefined";
  if (typeof v === "number" && Object.is(v, -0)) return "-0";
  if (typeof v === "number" && v !== v) return "NaN";
  if (Array.isArray(v)) return "[" + v.map((x: any) => show(x)).join(",") + "](" + v.length + ")";
  return typeof v + ":" + JSON.stringify(v);
}
function u(text: string): any { return JSON.parse(text); }
class Q { a?: number; b = 2; }
export function probe(): string {
  const p: any = new Q(); return String(Object.prototype.hasOwnProperty.call(p, u('"a"'))) + String(Object.prototype.hasOwnProperty.call(p, u('"b"'))) + Object.keys(p).join(',');
}

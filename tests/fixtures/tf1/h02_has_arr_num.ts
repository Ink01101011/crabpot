function show(v: any): string {
  if (v === undefined) return "undefined";
  if (typeof v === "number" && Object.is(v, -0)) return "-0";
  if (typeof v === "number" && v !== v) return "NaN";
  if (Array.isArray(v)) return "[" + v.map((x: any) => show(x)).join(",") + "](" + v.length + ")";
  return typeof v + ":" + JSON.stringify(v);
}
function u(text: string): any { return JSON.parse(text); }
export function probe(): string {
  const a: any = u('[1,2]'); const k: any = u('1'); return String(Object.prototype.hasOwnProperty.call(a, k)) + String(Object.prototype.hasOwnProperty.call(a, u('2')));
}

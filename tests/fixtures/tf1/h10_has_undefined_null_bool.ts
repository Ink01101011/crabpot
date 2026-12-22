function show(v: any): string {
  if (v === undefined) return "undefined";
  if (typeof v === "number" && Object.is(v, -0)) return "-0";
  if (typeof v === "number" && v !== v) return "NaN";
  if (Array.isArray(v)) return "[" + v.map((x: any) => show(x)).join(",") + "](" + v.length + ")";
  return typeof v + ":" + JSON.stringify(v);
}
function u(text: string): any { return JSON.parse(text); }
export function probe(): string {
  const o: any = u('{"undefined":1,"null":2,"true":3}'); let x: any; return String(Object.prototype.hasOwnProperty.call(o, x)) + String(Object.prototype.hasOwnProperty.call(o, u('null'))) + String(Object.prototype.hasOwnProperty.call(o, u('true')));
}

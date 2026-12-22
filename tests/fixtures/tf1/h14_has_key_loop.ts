function show(v: any): string {
  if (v === undefined) return "undefined";
  if (typeof v === "number" && Object.is(v, -0)) return "-0";
  if (typeof v === "number" && v !== v) return "NaN";
  if (Array.isArray(v)) return "[" + v.map((x: any) => show(x)).join(",") + "](" + v.length + ")";
  return typeof v + ":" + JSON.stringify(v);
}
function u(text: string): any { return JSON.parse(text); }
export function probe(): string {
  const obj: any = u('{"x":1,"y":2}'); const r: string[] = []; for (const key of ['x', 'z', 'y']) { const k: any = key; if (Object.prototype.hasOwnProperty.call(obj, k)) r.push(k); } return r.join(',');
}

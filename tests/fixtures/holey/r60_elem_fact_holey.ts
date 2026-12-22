function show(v: any): string {
  if (v === undefined) return "undefined";
  if (typeof v === "number" && Object.is(v, -0)) return "-0";
  if (typeof v === "number" && v !== v) return "NaN";
  if (typeof v === "symbol") return "symbol";
  if (Array.isArray(v)) { let s = "["; for (let i = 0; i < v.length; i++) { if (i > 0) s += ","; s += (i in v) ? show(v[i]) : "<hole>"; } return s + "](" + v.length + ")"; }
  return typeof v + ":" + JSON.stringify(v);
}
function err(e: any): string { return "ERR " + e.name + ": " + e.message; }
function u(text: string): any { return JSON.parse(text); }

export function probe(): string {
  const h: any = new Array(2); h[1] = 9; if (Array.isArray(h)) { const rows = [h, [1]]; let s = ""; for (const r of rows) { s += r.filter((x: any) => x === undefined).length; } return s; } return "no";
}

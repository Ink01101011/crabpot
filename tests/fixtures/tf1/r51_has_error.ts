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
  const ks: any[] = ["message", "stack", "name", "cause"]; try { return ks.map((k) => [Object.prototype.hasOwnProperty.call(new Error("m"), k), Object.prototype.hasOwnProperty.call(new Error(), k), Object.prototype.hasOwnProperty.call(new TypeError("t"), k)].join("/")).join(","); } catch (e) { return err(e); }
}

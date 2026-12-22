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
  const o: any = { a: 1 }; const k: any = { toString() { return Symbol.for("a"); } }; try { return String(Object.prototype.hasOwnProperty.call(o, k)); } catch (e) { return err(e); }
}

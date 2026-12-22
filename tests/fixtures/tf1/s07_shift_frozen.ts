function show(v: any): string {
  if (v === undefined) return "undefined";
  if (typeof v === "number" && Object.is(v, -0)) return "-0";
  if (typeof v === "number" && v !== v) return "NaN";
  if (Array.isArray(v)) return "[" + v.map((x: any) => show(x)).join(",") + "](" + v.length + ")";
  return typeof v + ":" + JSON.stringify(v);
}
function u(text: string): any { return JSON.parse(text); }
export function probe(): string {
  const r: string[] = []; for (const a of [Object.freeze([1, 2]), Object.freeze([1]), Object.freeze([])] as any[]) { try { r.push(show(a.shift())); } catch (e) { r.push((e as Error).name + ': ' + (e as Error).message); } } return r.join('|');
}

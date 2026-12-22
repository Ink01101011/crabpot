function show(v: any): string {
  if (v === undefined) return "undefined";
  if (typeof v === "number" && Object.is(v, -0)) return "-0";
  if (typeof v === "number" && v !== v) return "NaN";
  if (Array.isArray(v)) return "[" + v.map((x: any) => show(x)).join(",") + "](" + v.length + ")";
  return typeof v + ":" + JSON.stringify(v);
}
function u(text: string): any { return JSON.parse(text); }
export function probe(): string {
  const r: string[] = []; try { r.push(String('/a/x'.startsWith(/a/ as any))); } catch (e) { r.push((e as Error).name + ': ' + (e as Error).message); } try { r.push(String('x/a/'.endsWith(/a/ as any))); } catch (e) { r.push((e as Error).name + ': ' + (e as Error).message); } return r.join('|');
}

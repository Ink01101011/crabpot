// J105-OPR: binary - and -= where Python's own - could answer (bool, Set) instead of raising.
function sub(a: any, b: any): any { return a - b; }
function dec(c: any, d: any): any { c -= d; return c; }
export function probe(): string {
  const out: string[] = [];
  out.push(String(sub(true, 1)) + " " + String(dec(true, true)) + " " + String(sub(1, false)) + " " + String(dec(-0, 0)));
  const s1: any = new Set([1, 2]);
  const s2: any = new Set([1]);
  let r: any;
  try { r = sub(s1, s2); } catch (e) { r = "throws " + (e as Error).name; }
  out.push(typeof r + " " + String(r));
  try { r = dec(s1, s2); } catch (e) { r = "throws " + (e as Error).name; }
  out.push(typeof r + " " + String(r));
  return out.join("\n");
}

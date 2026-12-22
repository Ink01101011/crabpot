function err(e: any): string { return "ERR " + e.name + ": " + e.message; }
export function probe(): string {
  const o: any = { split: (a: any, b: any) => "S" + a + b, includes: (a: any, b: any) => "I" + a + b };
  let r = "";
  try { r += o.split(",", 2); } catch (e) { r += err(e); }
  r += "|";
  try { r += o.includes("x", 1); } catch (e) { r += err(e); }
  return r;
}

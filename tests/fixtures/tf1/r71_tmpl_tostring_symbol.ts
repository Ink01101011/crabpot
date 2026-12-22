function err(e: any): string { return "ERR " + e.name + ": " + e.message; }
export function probe(): string {
  const o: any = { toString() { return Symbol("q"); } };
  let r = "";
  try { r += `${o}`; } catch (e) { r += err(e); }
  r += "|";
  try { r += "a" + o; } catch (e) { r += err(e); }
  return r;
}

// J105-OP2: a write through a compound, logical, update or plain assignment to a class property
// that has only a getter throws TypeError, as in Node; a logical assignment that keeps the value
// does not write. (A class or object setter is refused where it is defined.)
class Box {
  v = 1;
  get k(): number { return this.v; }
}
export function probe(): string {
  const b = new Box();
  const out: string[] = [];
  try { (b as any).k += 2; out.push("wrote"); } catch (e) { out.push(String(e instanceof TypeError)); }
  try { (b as any).k ??= 2; out.push("kept"); } catch (e) { out.push(String(e instanceof TypeError)); }
  try { (b as any).k++; out.push("wrote"); } catch (e) { out.push(String(e instanceof TypeError)); }
  try { const r = ((b as any).k = 4); out.push("wrote " + r); } catch (e) { out.push(String(e instanceof TypeError)); }
  out.push(String(b.k));
  return JSON.stringify(out);
}

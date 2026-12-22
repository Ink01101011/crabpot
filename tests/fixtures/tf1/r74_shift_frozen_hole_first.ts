function err(e: any): string { return "ERR " + e.name + ": " + e.message; }
function one(a: any): string { Object.freeze(a); try { a.shift(); return "ok"; } catch (e) { return err(e); } }
export function probe(): string {
  const a: any = new Array(2); a[1] = "x";
  const b: any = new Array(3); b[2] = "c";
  const c: any = new Array(3); c[0] = "a";
  return one(a) + "|" + one(b) + "|" + one(c);
}

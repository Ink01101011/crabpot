class E2 extends Error { constructor(m: string) { super(m, { cause: 5 }); } }
export function probe(): string {
  const e: any = new Error("m");
  const k: any = "cause";
  let r = "";
  try { r += String(Object.prototype.hasOwnProperty.call(e, k)); } catch (x) { r += "ERR"; }
  try { r += "," + String(Object.prototype.hasOwnProperty.call(new E2("q"), k)); } catch (x) { r += "ERR"; }
  try { r += "," + String(Object.hasOwn(e, "cause")); } catch (x) { r += "ERR"; }
  return r;
}

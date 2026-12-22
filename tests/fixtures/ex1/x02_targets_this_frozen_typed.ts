// J105-EX1 neighbours: a `this` member target, a frozen object's member (Node's TypeError) and a
// Float64Array element (converted to a double).
class P {
  x: any = 0;
  y: any = 0;
  set(o: any) {
    ({ x: this.x, y: this.y = "Y" } = o);
    return this.x + ":" + this.y;
  }
}
export function probe(): string {
  const p = new P();
  const out = [p.set({ x: 1 }), p.set({ x: 2, y: 3 })];
  const fz: any = Object.freeze({ k: 1 });
  try {
    ({ k: fz.k } = { k: 2 });
    out.push("no");
  } catch (e: any) {
    out.push(e.constructor.name + ": " + e.message);
  }
  const ta = new Float64Array(2);
  [ta[0], ta[1]] = ["1.5", true] as any;
  out.push(String(ta[0]) + "/" + String(ta[1]));
  return out.join(" | ");
}

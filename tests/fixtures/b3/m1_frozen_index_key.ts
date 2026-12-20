// A write of a non-ASCII digit key on a frozen array: JS raises a catchable TypeError (module code is strict).
// J105-PY2X m1: the runtime's frozen-write check took "²" for an array index and died with an uncatchable ValueError.
export function probe(): string {
  const a: number[] = Object.freeze([1, 2]) as number[];
  const keys: string[] = ["²", "١", "5", "x", "0"];
  const out: string[] = [];
  for (const k of keys) {
    try {
      (a as any)[k] = 9;
      out.push("wrote");
    } catch (e) {
      out.push(e instanceof TypeError ? "TypeError: " + e.message : "other");
    }
  }
  return JSON.stringify(out);
}

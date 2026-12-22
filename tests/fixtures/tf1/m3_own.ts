// J105-TF1X (M3): own properties of an Error (stack, message, cause, name, fields), a RegExp, a
// Map, a Set and a Date, through hasOwnProperty.call with a computed key, Object.hasOwn and `in`.
class Coded extends Error {
  code: number;
  constructor(m: string, c: number) { super(m, { cause: c }); this.code = c; this.name = "Coded"; }
}
class Plain extends Error {}
class Opt extends Error { constructor() { super("o", { other: 1 } as any); } }
function has(o: any, k: any): string { return Object.prototype.hasOwnProperty.call(o, k) ? "1" : "0"; }
export function probe(): string {
  const keys: any[] = ["stack", "message", "cause", "name", "code", "toString", "constructor", "lastIndex", "source", "flags", "size", "getTime", "0"];
  const values: any[] = [new Error("m"), new Error(), new TypeError("t"), new Coded("c", 7), new Plain(), new Plain("p"), new Opt(), /a/g, new Map([[1, 2]]), new Set([1]), new Date(0)];
  const out: string[] = [];
  for (const v of values) {
    out.push(keys.map((k) => has(v, k)).join(""));
  }
  const c = new Coded("c", 7);
  out.push(String(Object.hasOwn(c, "cause")) + String(Object.hasOwn(new Error("x"), "cause")) + String("cause" in c) + String("cause" in new Error("x")));
  return out.join(" ");
}

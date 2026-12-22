// J105-TF1X (m1): split / includes on a receiver that is not a string or an array: its own method,
// Node's TypeError for null / undefined, and "is not a function" kept loud.
function err(e: any): string { return "ERR " + e.name + ": " + e.message; }
function tryit(f: () => any): string { try { return String(f()); } catch (e) { return err(e); } }
class Splitter { split(a: any, b?: any): string { return "C" + a + (b === undefined ? "" : b); } includes(x: any): string { return "J" + x; } }
export function probe(): string {
  const o: any = { split: (a: any, b: any) => "S" + a + b, includes: (a: any, b: any) => "I" + a + b };
  const o1: any = { split: (a: any) => "s" + a, includes: (a: any) => "i" + a };
  const c: any = new Splitter();
  const n: any = null;
  const u: any = undefined;
  return [
    tryit(() => o.split(",", 2)), tryit(() => o.includes("x", 1)), tryit(() => o1.split(",")), tryit(() => o1.includes("x")),
    tryit(() => c.split(",", 2)), tryit(() => c.includes("x")), tryit(() => c.split(",")),
    tryit(() => n.split(",")), tryit(() => u.includes("x", 1)), tryit(() => n.split(",", 1)), tryit(() => u.includes("x")),
  ].join(" | ");
}

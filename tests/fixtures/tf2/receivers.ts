// J105-TF2X row 5: a receiver proven a string, a number, a boolean or a Map is never a class instance, so a method name a
// class of the unit also declares takes the builtin directly; a receiver that may be an instance keeps the dispatch.
class Box {
  v: number;
  constructor(v: number) { this.v = v; }
  get(k: string): string { return "box-get:" + k; }
  has(k: string): string { return "box-has:" + k; }
  trim(): string { return "box-trim"; }
  toString(): string { return "box"; }
  replace(a: string, b: string): string { return "box-replace"; }
  toFixed(d: number): string { return "box-fixed"; }
}
function strTrim(s: string): string { return s.trim(); }
function strReplace(s: string): string { return s.replace("a", "b"); }
function numText(n: number): string { return n.toString() + "|" + n.toFixed(1); }
function boolText(b: boolean): string { return b.toString(); }
function mapGet(m: Map<string, number>, k: string): number | undefined { return m.get(k); }
function anyGet(x: any, k: string): any { return x.get(k); }
function unionTrim(x: string | Box): string { return x.trim(); }
function maybeMap(x: Map<string, number> | Box, k: string): any { return x.get(k); }
export function proven(): any[] {
  const m = new Map<string, number>([["a", 1]]);
  return [strTrim("  x  "), strReplace("aa"), numText(2.5), numText(3), boolText(true), mapGet(m, "a"), mapGet(m, "z"),
    m.has("a"), "  y ".trim(), (12).toString()];
}
export function nearMisses(): any[] {
  const b = new Box(1);
  const m = new Map<string, number>([["a", 1]]);
  return [anyGet(b, "k"), anyGet(m, "a"), unionTrim(b), unionTrim(" s "), maybeMap(b, "k"), maybeMap(m, "a"),
    b.toString(), String(b), b.toFixed(2), b.replace("a", "b")];
}

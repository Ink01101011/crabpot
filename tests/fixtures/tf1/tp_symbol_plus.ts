function err(e: any): string { return "ERR " + e.name + ": " + e.message; }
function tryit(f: () => any): string { try { return String(f()); } catch (e) { return err(e); } }
export function probe(): string {
  const s: any = Symbol("a");
  const t = Symbol("b");
  return [tryit(() => s + ""), tryit(() => "" + s), tryit(() => "x" + s + "y"), tryit(() => s + 1), tryit(() => (t as any) + "z")].join(" | ");
}

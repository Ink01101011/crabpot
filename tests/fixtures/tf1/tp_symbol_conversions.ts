function err(e: any): string { return "ERR " + e.name + ": " + e.message; }
function tryit(f: () => any): string { try { return String(f()); } catch (e) { return err(e); } }
export function probe(): string {
  const o: any = { toString() { return Symbol("q"); } };
  const v: any = { valueOf() { return Symbol("v"); } };
  const s: any = Symbol("d");
  const out: string[] = [];
  out.push(tryit(() => `${o}`));
  out.push(tryit(() => "a" + o));
  out.push(tryit(() => o + "a"));
  out.push(tryit(() => String(o)));
  out.push(tryit(() => v + 1));
  out.push(tryit(() => +v));
  out.push(tryit(() => v * 2));
  out.push(tryit(() => v < 1));
  out.push(tryit(() => v == 1));
  out.push(tryit(() => o == "x"));
  out.push(tryit(() => s == "x"));
  out.push(tryit(() => s == s));
  out.push(tryit(() => Math.abs(v)));
  out.push(tryit(() => Number(v)));
  out.push(tryit(() => BigInt(v)));
  out.push(tryit(() => "abc".slice(v)));
  out.push(tryit(() => "abc".padStart(v)));
  out.push(tryit(() => [1, 2].join(o)));
  out.push(tryit(() => "abc".indexOf(o)));
  out.push(tryit(() => new Date(v)));
  out.push(tryit(() => "a,b".split(o)));
  out.push(tryit(() => "a,b".split(s)));
  out.push(tryit(() => "a,b".split(",", v)));
  out.push(tryit(() => "x".concat(s)));
  return out.join(" | ");
}

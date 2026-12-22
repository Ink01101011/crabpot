// J105-TF1X (B3): each conversion-taking TF row against the ToPrimitive kinds: a toString that
// answers a Symbol, one that throws, both methods answering objects, `toString: undefined` with a
// valueOf, and a valueOf only.
function err(e: any): string { return "ERR " + e.name + ": " + e.message; }
function tryit(f: () => any): string { try { return String(f()); } catch (e) { return err(e); } }
class Boom extends Error {}
function kinds(): any[] {
  return [
    { toString() { return Symbol("s"); } },
    { toString() { throw new Boom("t"); } },
    { toString() { return {}; }, valueOf() { return {}; } },
    { toString: undefined, valueOf() { return 1; } },
    { valueOf() { return ","; } },
  ];
}
export function probe(): string {
  const out: string[] = [];
  for (const k of kinds()) {
    const row: string[] = [];
    row.push(tryit(() => "x".concat(k)));
    row.push(tryit(() => "a,b".split(k)));
    row.push(tryit(() => "a,b".split(k, 1)));
    row.push(tryit(() => "a,b".split(",", k)));
    row.push(tryit(() => "a,b".includes(k)));
    row.push(tryit(() => "a,b".includes("b", k)));
    row.push(tryit(() => [1, 2].includes(2, k)));
    row.push(tryit(() => Object.prototype.hasOwnProperty.call({ s: 1, "1": 2 }, k)));
    out.push(row.join(" ; "));
  }
  return out.join(" | ");
}

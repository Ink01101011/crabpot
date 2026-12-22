// Neighbours of _js_row: array destructuring outside for-of, in parameters, in .map callbacks.
function m(f: () => string): string {
  try { return f(); } catch (e) { return (e as Error).name + ":" + (e as Error).message; }
}
export function probe(): string {
  return [
    m(() => { const [a, b] = "\u{1F600}x"; return a + "/" + b; }),
    m(() => { const [a, b] = new Set([1, 2]); return a + "/" + b; }),
    m(() => [["a", 1], ["b"]].map(([k, v]) => k + v).join(";")),
    m(() => { const [a] = (null as any); return String(a); }),
    m(() => { const pairs = Object.entries({ q: 1, r: 2 }); const r: string[] = []; for (const [k, v] of pairs) r.push(k + v); return r.join(";"); }),
    m(() => { const r: string[] = []; for (const [k, v] of new Map([["m", 1]])) r.push(k + v); return r.join(";"); }),
  ].join(" | ");
}

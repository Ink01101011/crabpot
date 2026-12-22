// J105-EX1 neighbours: an array pattern with a default over a Map's entries and a Set, stepping
// the iterator only as far as the pattern reads.
export function probe(): string {
  const m = new Map<string, number>([["a", 1], ["b", 2], ["c", 3]]);
  const it = m.keys();
  let x: any;
  let y: any;
  [x, y = "dy"] = it as any;
  const rest = [...it];
  const s = new Set([7]);
  let p: any;
  let q: any;
  [p, q = "dq"] = s as any;
  return [x, y, rest.join(""), p, q].join(",");
}

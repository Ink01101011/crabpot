// J105-EX1 row 1: an update of a member on the right of `&&` inside a callback (a lambda): no
// walrus is needed, the call `_js_prop_update` stands in the thunk.
export function probe(): string {
  const o = { c: 0 };
  const xs = [3, -1, 4, 0, 5];
  const kept = xs.filter((x) => x > 0 && o.c++ >= 0);
  const counts: any = {};
  xs.forEach((x) => x !== 0 && counts[x > 0 ? "pos" : "neg"]++ === undefined);
  return kept.join(",") + " c=" + o.c + " " + JSON.stringify(counts);
}

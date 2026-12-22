// J105-CF1: for-of into a binding declared outside the loop (a `let`, a `var`, a parameter): after
// the loop it holds the last item, the item of a `break`, or its old value after no turn; closures
// made in the loop share it.
function lastOf(xs: number[], x: number): number {
  for (x of xs) {
    if (x > 10) break;
  }
  return x;
}

function find(iter: Map<string, number>, tar: string, key?: string): string | undefined {
  for (key of iter.keys()) {
    if (key === tar) return key;
  }
  return key;
}

function viaVar(items: Set<string>): string {
  const seen: string[] = [];
  for (var v of items) {
    seen.push(v);
  }
  return seen.join("") + ":" + v;
}

export function probe(): string {
  let y = -1;
  const fs: Array<() => number> = [];
  for (y of [1, 2, 3]) {
    fs.push(() => y);
  }
  let z = "keep";
  for (z of []) {
    z = "never";
  }
  let len: unknown = 0;
  const m = new Map([["a", 1], ["b", 2]]);
  const pairs: string[] = [];
  for (len of m) {
    pairs.push(JSON.stringify(len));
  }
  return JSON.stringify([
    lastOf([1, 2, 3], 0),
    lastOf([], 7),
    lastOf([5, 20, 30], 0),
    find(new Map([["p", 1], ["q", 2]]), "p"),
    find(new Map([["p", 1], ["q", 2]]), "none"),
    find(new Map(), "none"),
    viaVar(new Set(["s", "t"])),
    viaVar(new Set()),
    fs.map((f) => f()),
    y,
    z,
    pairs,
    len,
  ]);
}

// J105-CF1: for-in into an existing binding (a parameter, a `let`): after the loop it holds the
// last key, or keeps its value when the loop ran no time; `break` leaves it at that key.
function lastKey(o: object, k: string): string {
  for (k in o) {
    if (k === "stop") break;
  }
  return k;
}

export function probe(): string {
  let x = "init";
  for (x in {}) {
    x = "never";
  }
  let y = "init";
  for (y in { p: 1, q: 2 }) {
  }
  return JSON.stringify([
    lastKey({ a: 1, b: 2 }, "start"),
    lastKey({}, "start"),
    lastKey({ a: 1, stop: 2, c: 3 }, "start"),
    x,
    y,
  ]);
}

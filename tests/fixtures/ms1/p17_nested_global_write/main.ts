// A closure inside a module function writes a module `let`.
let hits = 0;
let last: string | undefined;

function track(items: string[]): number {
  items.forEach((it) => {
    hits += 1;
    last = it;
  });
  return hits;
}

export function probe(): string {
  track(["a", "b"]);
  track(["c"]);
  return JSON.stringify([hits, last]);
}

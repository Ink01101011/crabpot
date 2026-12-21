// A module-level `for (var ...)`: the var is a module binding, visible after the loop and to functions.
const fns: Array<() => number> = [];
for (var i = 0; i < 3; i++) {
  fns.push(() => i);
}

function seen(): number {
  return i;
}

export function probe(): string {
  return JSON.stringify([fns.map((f) => f()), i, seen()]);
}

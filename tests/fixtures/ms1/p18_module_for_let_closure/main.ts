// A module-level C-style `for (let ...)` making closures: one binding per iteration.
const fns: Array<() => number> = [];
for (let i = 0; i < 3; i++) {
  fns.push(() => i * 10);
}
const doubled: number[] = [];
for (const f of fns) {
  doubled.push(f());
}

export function probe(): string {
  return JSON.stringify([fns.map((f) => f()), doubled]);
}

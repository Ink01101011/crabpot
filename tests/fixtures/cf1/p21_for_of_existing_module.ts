// J105-CF1: a module-level for-of into a module `let` and a module `var`.
let last = "none";
let count = 0;
for (last of ["a", "b", "c"]) {
  count += 1;
}
for (var item of "xy") {
  count += 10;
}

export function probe(): string {
  return JSON.stringify([last, count, item]);
}

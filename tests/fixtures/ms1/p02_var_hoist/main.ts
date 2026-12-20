// A module `var` is hoisted: undefined before its assignment runs; typeof of it; redeclared.
const log: unknown[] = [];
log.push(typeof early, String(early));
var early = 5;
log.push(early);
var early = early + 1;
log.push(early);
var plain;
log.push(typeof plain);
plain = "set";

function bump(): number {
  early = early * 10;
  return early;
}

export function probe(): string {
  log.push(bump(), plain);
  return JSON.stringify(log);
}

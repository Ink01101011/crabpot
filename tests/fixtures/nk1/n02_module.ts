// Private module-level names (a const, a function, a let) that NFKC folds into one.
const ﬁx = 1;
const fix = 2;
function ｇo(): string { return "fullwidth"; }
function go(): string { return "ascii"; }
let ſum = 10;
let sum = 20;
function bump(): number { ſum += 1; sum += 2; return ſum * 100 + sum; }
export function probe(): string {
  return JSON.stringify([ﬁx, fix, ｇo(), go(), bump()]);
}

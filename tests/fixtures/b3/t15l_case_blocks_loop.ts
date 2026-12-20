// J105-MA2 (CPR F1): a closure in a loop over a `const` of a switch case block, whose name another
// case block declares again: each closure reads its own declaration.
export function probe(): string {
  const fs: Array<() => string> = [];
  for (const x of [1, 2]) { switch (x) { case 1: { const l = 'a'; fs.push(() => l); break; } default: { const l = 'b'; fs.push(() => l); } } }
  return JSON.stringify(fs.map((f) => f()));
}

// The comparator runs on the same pairs in the same order as in V8: `sort` insertion-sorts up to seven items, `toSorted` does not.
export function probe() {
  const out = [];
  for (const items of [[], [1], [3, 1, 2], [3, 2, 1], [1, 3, 2], [2, 4, 1, 3], [7, 6, 5, 4, 3, 2, 1], [5, 1, 4, 2, 3, 7, 6], [5, 1, 4, 2, 3, 7, 6, 0]]) {
    const pairs = [];
    const compare = (a, b) => { pairs.push(`${a}${b}`); return a - b; };
    out.push(items.toSorted(compare).join(''), pairs.join(' '));
    pairs.length = 0;
    out.push([...items].sort(compare).join(''), pairs.join(' '));
  }
  out.push([3, undefined, 1, 2].toSorted((a, b) => (a % 2) - (b % 2)).join());
  return out.join('\n');
}

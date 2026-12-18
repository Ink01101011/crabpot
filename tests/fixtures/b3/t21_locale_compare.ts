export function probe(): string {
  const words = ["b", "A", "a", "B", "_x", "-x", "x1", "x10", "x2", "Zebra", "apple", "a b", "a-b", "a_b", "ab", "aB", "Ab", "AB", "", " ", "~", "$", "0", "9"];
  const sorted = [...words].sort((a, b) => a.localeCompare(b));
  const pairs = [
    ["a", "A"],
    ["A", "a"],
    ["aB", "Ab"],
    ["a\u0001", "a"],
    ["abc", "abd"],
    ["", "a"],
    ["same", "same"],
  ].map(([x, y]) => x.localeCompare(y));
  return JSON.stringify([sorted, pairs]);
}

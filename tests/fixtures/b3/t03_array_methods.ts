export function probe(): string {
  const xs = [10, 20, 30];
  const nested: unknown[] = [1, [2, 3], [[4]], []];
  const out: unknown[] = [
    xs.at(0),
    xs.at(-1),
    xs.at(-4),
    xs.at(3),
    xs.at(1.7),
    "abc".at(-1),
    "abc".at(5),
    xs.findIndex((x) => x > 15),
    xs.findIndex((x) => x > 99),
    xs.findIndex((x, i) => i === 2),
    nested.flat(),
    [1, [2, [3, [4]]]].flat(2),
    [[]].flat().length,
  ];
  return JSON.stringify(out);
}

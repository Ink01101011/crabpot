export function probe(): string {
  const p = parseInt.bind(null, '10');
  return [String.call(null, 5), Math.max.apply(null, [1, 5, 2]), p(2), p.name, Number.call(undefined, '8') + 1].join(',');
}

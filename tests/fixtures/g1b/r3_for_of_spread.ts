export function probe(): string {
  const a = [, 'b'];
  const seen: unknown[] = [];
  for (const x of a) seen.push(x);
  return [JSON.stringify(seen), [...a].length, JSON.stringify([...a]), 0 in [...a]].join(' | ');
}

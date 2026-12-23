export function probe(): string {
  const s = new Set([, -0]);
  return [s.size, s.has(undefined), s.has(0)].join(' | ');
}

export function probe(): string {
  const m = new Map<unknown, number>([[String, 1], [Number, 2]]);
  const xs: unknown[] = [Number, String];
  return [m.get(String), m.get(Number), xs.indexOf(String), xs.includes(Boolean), new Set([Map, Map]).size].join(',');
}

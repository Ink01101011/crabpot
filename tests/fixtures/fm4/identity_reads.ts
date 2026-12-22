export function probe(): string {
  return [Array.isArray === Array.isArray, String === String, typeof Date, Date.name, Map.length, typeof Map, Number.name].join(',');
}

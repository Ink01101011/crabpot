export function probe(): string {
  try { return [Object.keys(String).length, Object.entries(Map).length].join(','); } catch (e) { return 'threw ' + (e as Error).message; }
}

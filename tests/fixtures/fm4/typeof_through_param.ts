function t(x: unknown): string { return typeof x; }
export function probe(): string {
  return [t(Map), t(Math.max), t(Object.keys), t(TypeError), t(parseInt)].join(',');
}

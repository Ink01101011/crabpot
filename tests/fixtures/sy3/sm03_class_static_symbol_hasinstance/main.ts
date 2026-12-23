class Even {
  static [Symbol.hasInstance](n: unknown): boolean { return typeof n === 'number' && n % 2 === 0; }
}
export function probe(): string {
  return JSON.stringify([(2 as any) instanceof Even, (3 as any) instanceof Even, ('x' as any) instanceof Even]);
}

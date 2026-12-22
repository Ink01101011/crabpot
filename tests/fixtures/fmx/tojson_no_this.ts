export function probe(): string {
  const o: any = { a: { toJSON(): number { return 2; } }, b: { toJSON: (k: string) => 'k=' + k } };
  return JSON.stringify(o);
}

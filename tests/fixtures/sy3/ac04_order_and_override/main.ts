export function probe(): string {
  const o: any = { a: 1, get b() { return 2; }, c: 3, b: 'data' as any, get a() { return 'acc'; } };
  return JSON.stringify([Object.keys(o), o.a, o.b, o]);
}

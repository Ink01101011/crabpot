class P { x: number; constructor(x: number) { this.x = x; } toJSON(key: string): string { return 'P' + this.x + '@' + key; } }
export function probe(): string {
  const inner: any = { toJSON(): any { return { toJSON(): number { return 9; }, z: 1 }; } };
  const o: any = { a: [new P(1), { toJSON: (k: string) => 'i' + k }], b: inner, c: { toJSON: 5 }, d: { toJSON(): undefined { return undefined; } } };
  return [JSON.stringify(o), JSON.stringify(new P(2)), JSON.stringify(o, null, 1).length, JSON.stringify({ k: new P(3) }, (k: string, v: any) => (k === 'k' ? v + '!' : v))].join('|');
}

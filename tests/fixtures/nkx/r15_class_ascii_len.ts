class len {
  v: number;
  constructor() { this.v = 3; }
}
export function probe(): string {
  const xs = [1, 2, 3, 4];
  const s = 'abcde';
  return JSON.stringify([new len().v, xs.length, s.length, xs.slice(1).length]);
}

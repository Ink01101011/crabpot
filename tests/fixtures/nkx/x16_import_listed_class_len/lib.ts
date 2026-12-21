class len {
  v: number;
  constructor() { this.v = 3; }
}
export { len };
export function empty(xs: number[]): string { return xs.length ? 'full' : 'empty'; }

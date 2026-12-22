function tick(this: any): string { return this === undefined ? 'undef' : 'inst' + this.n; }
class Clock {
  n = 1;
  t: any;
  constructor(t: any) { this.t = t; }
  now(): string { return this.t(); }
}
export function probe(): string {
  let r: string;
  try { r = new Clock(tick).now(); } catch (e) { r = 'E:' + (e as Error).message; }
  return r;
}

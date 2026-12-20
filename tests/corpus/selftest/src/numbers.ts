// A small generic package written for the harness's self-test (no third-party code).
export function sum(values: number[]): number {
  let total = 0;
  for (const v of values) total += v;
  return total;
}

export function ratio(a: number, b: number): number {
  return a / b;
}

export function negate(n: number): number {
  return -n;
}

export function clamp(n: number, lo: number, hi: number): number {
  return Math.min(Math.max(n, lo), hi);
}

export function half(n: number): number {
  return n / 2;
}

export function checked(flag: boolean): string {
  if (flag) throw new TypeError("flag was set");
  return "ok";
}

export function nothing(): undefined {
  return undefined;
}

export function empty(): null {
  return null;
}

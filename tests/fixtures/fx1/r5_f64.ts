// The shape of ms's parse (vercel/ms 4.0.0): a unit constant that is a proven float, times a proven number.
const s = 1000;
const m = s * 60;
const h = m * 60;
const d = h * 24;
const y = d * 365.25;
const mo = y / 12;
export function years(n: number): number {
  return n * y;
}
export function months(n: number): number {
  return n * mo;
}
export const half = (n: number): number => n * 0.5;
export function raw(): number {
  return 1000 * y / 1000;
}
export function oneYear(): number {
  return years(1);
}
export function fiftyThreeYears(): number {
  return years(53);
}
export function oneMonth(): number {
  return months(1);
}
export function halfOfFour(): number {
  return half(4);
}
export function closure(): number {
  const f = (k: number): number => k * y;
  return f(2);
}
export function fraction(): number {
  return years(1) / 7;
}
export function probe(): string {
  const n = 1000 * y;
  return JSON.stringify([String(n), n, `${n}`, n.toFixed(0), String(n / 2), typeof n, years(-0), 1 / years(-0)]);
}

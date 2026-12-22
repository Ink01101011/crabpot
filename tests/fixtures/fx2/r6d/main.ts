export function map(a: number, b: number): string { return "map"; }
export function filter(a: number, b: number): string { return "filter"; }
export function next(a: number, b: number): string { return "next"; }
export function sum(a: number, b: number): string { return "sum"; }
export function round(a: number, b: number): string { return "round"; }
export function zip(a: number, b: number): string { return "zip"; }
export function tuple(a: number, b: number): string { return "tuple"; }
export function hasattr(a: number, b: number): string { return "hasattr"; }
export function format(a: number, b: number): string { return "format"; }
function hexLen(xs: number[]): string {
  return xs.length.toString(16);
}
class P {
  q = 1;
}
export function main(): string {
  const o: Record<string, number[]> = { b: [2, 1], a: [3] };
  const out: string[] = [];
  out.push(JSON.stringify(o));
  out.push(Object.keys(o).sort().join());
  out.push((1.005).toFixed(2), (0.1 + 0.2).toString());
  out.push([3, 1, 2].sort((x, y) => x - y).join());
  out.push("a-b-c".replace(/-/g, "+"), "x1y2".match(/\d/g)!.join());
  out.push(String(new Map([["k", 1]]).size), Array.from(new Set([1, 1, 2])).join());
  out.push(hexLen([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]));
  out.push(String(new P().q), Object.entries({ x: 1 }).join());
  out.push(String(Math.round(2.5)), String(Math.max(1, 2)), [1, 2, 3].reduce((s, v) => s + v, 0).toString());
  out.push(map(1, 2), filter(1, 2), next(1, 2), sum(1, 2), round(1, 2), zip(1, 2), tuple(1, 2), hasattr(1, 2), format(1, 2));
  return JSON.stringify(out);
}

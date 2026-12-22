export function sum(xs: number[]): number { let s = 0; for (const x of xs) s += x; return s; }
export function next(n: number): number { return n + 1; }
export function map(xs: number[], f: (x: number) => number): number[] { const out: number[] = []; for (const x of xs) out.push(f(x)); return out; }
export function inner(): string {
  const o: Record<string, number> = { b: 2, a: 1 };
  const parts: string[] = [];
  parts.push(String(sum([1, 2, 3])), String(next(4)), map([1, 2], (x) => x * 3).join());
  parts.push(JSON.stringify(o), Object.keys(o).sort().join(), Object.entries(o).join(";"));
  parts.push([3, 1, 2].map((x) => x + 1).filter((x) => x > 2).join(), [1, 2, 3].reduce((a, b) => a + b, 0).toString());
  parts.push(Array.from(new Set([1, 1, 2])).join(), String(Math.round(2.5)), (1.005).toFixed(2));
  parts.push("a-b-c".replace(/-/g, "+"), "x1y2".match(/\d/g)!.join(), "abc".split("").reverse().join(""));
  return parts.join("|");
}

import { sum, next, map, inner } from "./lib.ts";
export function main(): string {
  const m = new Map<string, number>([["x", 1], ["y", 2]]);
  const ks: string[] = [];
  for (const [k, v] of m) ks.push(k + v);
  return [inner(), String(sum([4, 5])), String(next(9)), map([2, 3], (x) => x - 1).join(), ks.join(),
    JSON.stringify({ k: [1, 2] }), [5, 4].sort().join(), String(Math.max(...[1, 7, 3])), [..."héllo"].length].join(" / ");
}

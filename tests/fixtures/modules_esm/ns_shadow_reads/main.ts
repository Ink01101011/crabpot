import * as L from './lib.ts';
function f(L: { x: number }): number { return L.x; }
export function probe(): string {
  return JSON.stringify([f({ x: 9 }), L.x, L.twice(4), L.items.length, L.items[1], Object.keys(L)]);
}

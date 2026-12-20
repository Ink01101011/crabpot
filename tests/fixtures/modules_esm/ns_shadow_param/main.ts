import * as L from './lib.ts';
function f(L: { x: number }): number { return L.x; }
export function probe(): string { return JSON.stringify([f({ x: 9 }), L.x]); }

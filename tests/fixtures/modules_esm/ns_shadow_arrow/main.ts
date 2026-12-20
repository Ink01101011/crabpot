import * as L from './lib.ts';
const f = (L: { x: number }): number => L.x;
export function probe(): string { return JSON.stringify([f({ x: 9 }), L.x]); }

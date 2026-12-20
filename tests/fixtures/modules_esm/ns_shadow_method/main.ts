import * as L from './lib.ts';
class K { get(L: { x: number }): number { return L.x; } }
export function probe(): string { return JSON.stringify([new K().get({ x: 9 }), L.x]); }

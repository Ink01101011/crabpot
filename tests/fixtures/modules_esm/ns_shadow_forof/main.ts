import * as L from './lib.ts';
export function probe(): string { const r: number[] = []; for (const L of [{ x: 9 }]) { r.push(L.x); } r.push(L.x); return JSON.stringify(r); }

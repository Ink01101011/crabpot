import type {} from 'node:fs';
const xs: any[] = [1, 'a', null]; export const P = globalThis.parseFloat;
function globalish(globalThis: any) { return globalThis.Number(3); }
export function probe(): string { const f = globalThis.String; const h: any = {}; for (const x of xs) h[f(x)] = globalThis.Boolean(x); return JSON.stringify([h, P('2.5'), globalish({ Number: (x: any) => x * 2 }), f(...([5] as [number])), f.call(null, 3), f.apply(null, [4]), Reflect.apply(globalThis.Number, null, ['8'])]); }

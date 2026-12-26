const out: string[] = [];
const say = (f: () => unknown): void => { try { out.push(String(f())); } catch (e: any) { out.push(e.name); } };
// a stretch first cut under a condition starts before the array where the condition is not so
function above(b: Uint8Array): number { let x = 0; for (let r = 0; r < 2; r++) for (let i = 0; i < 32; i++) { if (r > 0) x = (x * 3 + b[r * 16 - 16 + i]!) & 65535; if (i < 16) x = (x * 3 + b[r * 16 + i]!) & 65535; } return x; }
function below(b: Uint8Array): number { let x = 0; for (let r = 0; r < 3; r++) for (let i = 0; i < 32; i++) { x = (x * 5 + b[r * 16 + i]!) & 65535; if (r > 0) x = (x * 3 + b[r * 16 - 16 + i]!) & 65535; } return x; }
function put(d: Uint8Array, k: number): number { let x = 0; for (let r = 0; r < 3; r++) for (let i = 0; i < 40; i++) { if (r >= 1) d[8 * r - 8 + i] = d[8 * r - 8 + i]! + k; if (i < 32) x = (x * 7 + d[8 * r + i]!) & 65535; } return x; }
// `!==` moves the start only where it is that number
function start(b: Uint8Array): number { let x = 0; for (let i = 0; i < b.length; i++) x = (x * 3 + (i !== 0 ? b[i - 1]! : 7)) & 65535; return x; }
function middle(b: Uint8Array): number { let x = 0; for (let i = 0; i < b.length; i++) x = (x * 3 + (i !== 5 ? b[i - 6]! : 0)) & 65535; return x; }
function first(b: Uint8Array): number { let x = 0; for (let i = 0; i < b.length; i++) x = (x * 3 + (i !== 5 ? b[i - 1]! : 0)) & 65535; return x; }
for (const n of [0, 16, 32, 40, 48, 56, 64, 100]) { const b = Uint8Array.from({ length: n }, (_, i) => (i * 7 + 1) & 255); say(() => above(b)); say(() => below(b)); say(() => start(b)); say(() => middle(b)); say(() => first(b)); say(() => put(b, 3)); say(() => Array.from(b).join('.')); }
export function probe(): string { return out.join('\n'); }

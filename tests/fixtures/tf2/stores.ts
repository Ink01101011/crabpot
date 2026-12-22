// J105-TF2X M1: the inline wrap of a typed body's proven float at a statement-level store.
export function pushVals(k: number): number[] { const out: number[] = []; let s = 0.5; s = s * k; out.push(s - 1); out.push(s * 0); out.push(s * 2); out.push(s / 0); out.push(s - s); out.push(0 / (s - s)); return out; }
export function pushNegZero(k: number): number[] { const out: number[] = []; let s = -0.5; s = s * k; out.push(s * 0); return out; }
export function pushBig(k: number): number[] { const out: number[] = []; let s = 0.5; s = s * k; out.push(s * 18014398509481984); out.push(s * 18014398509481988); out.push(s * 18014398509481980); return out; }
export function propVals(k: number): any { const o: any = { a: 0.5, b: 0.5, c: 0.5 }; let s = 0.5; s = s * k; o.a = s * 2; o.b = s - 0.25; o["c"] = s + s; return o; }
export function elemVals(k: number): number[] { const xs = [0.5, 0.5, 0.5]; let s = 0.5; s = s * k; for (let i = 0; i < 3; i++) { xs[i] = s * (i + 1); } return xs; }
export function mapVals(k: number): any { const m = new Map<string, number>(); let s = 0.5; s = s * k; m.set("a", s * 2); m.set("b", s + 0.25); return m; }
export function unshiftVals(k: number): number[] { const out: number[] = [9]; let s = 0.5; s = s * k; out.unshift(s * 4); return out; }
export function spliceVals(k: number): number[] { const out: number[] = [1, 2]; let s = 0.5; s = s * k; out.splice(1, 0, s * 4, s - 0.125); return out; }
export function loopPush(k: number): number[] { const out: number[] = []; let s = 0.25; for (let i = 0; i < 6; i++) { s = s * k; out.push(s); out.push(s - 0.5); } return out; }
export function closurePush(k: number): number[] { const out: number[] = []; let s = 0.5; s = s * k; const add = (d: number): void => { out.push(s * d); }; add(2); add(3); return out; }
export function forOfPush(k: number): number[] { const out: number[] = []; let s = 0.5; s = s * k; for (const d of [1, 2, 3]) { out.push(s * d); } return out; }
export function pushThenMap(k: number): number[] { const out: number[] = []; let s = 0.5; s = s * k; out.push(s * 2); return [s * 2].map((x) => x * 2).concat(out); }
export function nestedPush(k: number): number[][] { const out: number[][] = [[]]; let s = 0.5; s = s * k; out[0].push(s * 2); out.push([s * 2]); return out; }
export function pushExprValue(k: number): number { const out: number[] = []; let s = 0.5; s = s * k; const n = out.push(s * 2); return n + out[0]; }
export function condPush(k: number, f: boolean): number[] { const out: number[] = []; let s = 0.5; s = s * k; out.push(f ? s * 2 : s - 0.25); return out; }
class Acc { xs: number[] = []; add(k: number): number[] { let s = 0.5; s = s * k; this.xs.push(s * 2); return this.xs; } }
export function methodPush(k: number): number[] { return new Acc().add(k); }

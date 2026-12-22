// J105-TF2 row 1: the `canon` fact (never an integral float a Python caller would read as `1.0`):
// where it holds the wrap goes, and each near miss keeps it.
export function maxCount(n: number): number[] { let i = 0; while (i < n) i++; return [Math.max(i, 0), Math.min(i, 100)]; }
export function maxFloat(k: number): number[] { let s = 0.5; s += k - 0.5; return [Math.max(s, 0), Math.min(s, 100)]; }
export function maxLit(): number[] { return [Math.max(0.5, 1.5), Math.min(1, 2), Math.max(-0, 0), Math.min(0, -0)]; }
export function maxParam(x: any): number[] { return [Math.max(x, 0)]; }
export function maxSpread(k: number): number[] { let s = 0.5; s += k - 0.5; const xs = [s, 1]; return [Math.max(...xs)]; }
export function maxLen(t: string, xs: number[]): number[] { return [Math.max(t.length, 1), Math.min(xs.length, 9)]; }
export function maxOr(k: number): number[] { return [Math.max(k | 0, 0)]; }
export function maxSub(a: number, b: number): number[] { return [Math.max(a - b, 0)]; }
export function maxNegZero(k: number): number[] { return [Math.max(k * -1, -5), Math.min(0, k * -1)]; }
export function count(xs: number[]): number { let c = 0; for (const x of xs) if (x > 1) c++; return c; }
export function sum(xs: number[]): number { let s = 0; for (const x of xs) s += x; return s; }
export function negz(k: number): number { return -k; }
export function selfSub(k: number): number { return k - k; }
export function half(k: number): number { return k * 0.5; }
export function useHalf(k: number): number[] { return [Math.max(half(k), 0)]; }
export function useHalfRet(k: number): number { return Math.max(half(k), 0); }
export function big(k: number): number { let c = k; c = c + 1; return c; }
export function dep(k: number, f: boolean): number { return f ? k * 0.5 : k; }
export function pick(a: any): any { return a; }
export function usePick(): number[] { return [Math.max(pick(2.5), 0), Math.max(pick(3), 0)]; }
export function closureBump(): number[] { let c = 0; const bump = (): void => { c += 0.5; }; bump(); bump(); return [Math.max(c, 0)]; }
export function closureAfter(): number[] { let c = 0; c++; const bump = (): void => { c += 0.5; }; const before = Math.max(c, 0); bump(); bump(); return [before, Math.max(c, 0)]; }
export function cmp(a: string, b: string): number { return a < b ? -1 : a > b ? 1 : 0; }
export function zeroMul(k: number): number { return k * -1; }
export function mixedRet(k: number, f: boolean): number { let r = 0; if (f) r = k * 0.5; else r = k - 1; return r; }
export function negNeg(k: number): number[] { const z = k * -0.0; return [-z, -(-z)]; }
// J105-TF2X (TF2R m2): each producer with operands that are not numbers (a string, an array, an object
// with valueOf), through ToNumeric: the answer is still canon, so Math.max / Math.min keep no wrap.
export function subStr(a: string, b: number): number[] { return [Math.max((a as any) - b, -9)]; }
export function mulStr(a: string, b: string): number[] { return [Math.max((a as any) * (b as any), -9)]; }
export function divArr(b: number): number[] { const a: any = [6]; return [Math.max(a / b, -9)]; }
export function modStr(a: string, b: number): number[] { return [Math.max((a as any) % b, -9)]; }
export function negStr(a: string): number[] { return [Math.max(-(a as any), -9), -(a as any)]; }
export function maxStrs(a: string, b: string): number[] { return [Math.max(a as any, b as any)]; }
export function maxArr(): number[] { const a: any = [2]; return [Math.max(a, 1), Math.min(a, 3)]; }
class V { v: number; constructor(v: number) { this.v = v; } valueOf(): number { return this.v; } }
export function valueOfMul(x: number): number[] { const a: any = new V(x); return [Math.max(a * 2, -9), Math.max(a - 0.5, -9)]; }

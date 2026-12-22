// J105-TF2 row 1: a typed body's proven float leaves through a container int-when-exact; only the
// typed body's own `return` hands a native float on (to its guarded entry or a typed caller).
export function elem(k: number): number[] { let s = 0.5; s += k - 0.5; return [s - 1, s * 1, s / 1]; }
export function prop(k: number): { a: number; b: number } { let s = 0.5; s += k - 0.5; return { a: s - 1, b: s * 2 }; }
export function pushed(k: number): number[] { let s = 0.5; s += k - 0.5; const o: number[] = []; o.push(s - 1); o.unshift(s * 2); return o; }
export function mapSet(k: number): Map<string, number> { let s = 0.5; s += k - 0.5; const m = new Map<string, number>(); m.set("a", s - 1); return m; }
export function propWrite(k: number): { v: number } { let s = 0.5; s += k - 0.5; const o = { v: 0 }; o.v = s * 3; return o; }
export function closureAnswer(k: number): number[] { let s = 0.5; s += k - 0.5; return [1, 2].map((i) => s * i); }
export function nestedReturn(k: number): number[] { let s = 0.5; s += k - 0.5; const g = (): number => s - 1; return [g()]; }
export function ownRet(k: number): number { let s = 0.5; s += k - 0.5; return s * 2; }
export function ownBranch(k: number, f: boolean): number { let s = 0.5; s += k - 0.5; return f ? s * 2 : s - 1; }
export function ownBranchElem(k: number, f: boolean): number[] { let s = 0.5; s += k - 0.5; return [f ? s * 2 : s - 1]; }
export function viaTyped(k: number): number[] { return [ownRet(k) + 0.5 - 0.5]; }
export function zeroFloor(k: number): number[] { let s = 0.5; s += k - 0.5; return [Math.floor(s), Math.trunc(s), Math.trunc(s + 0.25)]; }
export function zeroTrunc(k: number): number { let s = 0.25; s += k; return Math.trunc(s); }
export function untypedElem(k: any): any[] { let s = 0.5; s += k - 0.5; return [s - 1]; }

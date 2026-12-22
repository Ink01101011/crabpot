// J105-TF2 row 2: a class declares array method names; a receiver proven an array calls the
// builtin directly, any other receiver still decides at run time.
import { mkList } from "./direct_lib.ts";
class Bag {
  items: string[] = ["b0", "b1"];
  shift(): string { return "own-shift"; }
  concat(x: string[]): string { return "own-concat:" + x.length; }
  indexOf(x: string): number { return 42; }
  join(sep: string): string { return "own-join" + sep; }
}
function local(): string[] { return ["a", "b", "c"]; }
function either(f: boolean): any { return f ? ["l0", "l1"] : new Bag(); }
let maker = (): any => ["m0"];
export function setMaker(): string { maker = (): any => new Bag(); return "set"; }
export function fresh(): any[] { const xs = ["a", "b"]; const h = xs.shift(); return [h, xs.length, xs.concat(["z"]).length]; }
export function viaLocal(): any[] { const xs = local(); return [xs.shift(), xs.length, local().indexOf("c"), local().join("+")]; }
export function viaImport(n: number): any[] { const xs = mkList(n); return [xs.shift(), xs.length, mkList(n).concat(["q"]).length]; }
export function bag(): any[] { const b = new Bag(); return [b.shift(), b.concat(["z"]), b.indexOf("x"), b.join("/")]; }
export function eitherList(f: boolean): any[] { const v = either(f); return [v.shift(), v.indexOf("l1")]; }
export function narrowed(f: boolean): any[] { const v = either(f); if (Array.isArray(v)) return [v.shift(), v.length]; return [v.shift()]; }
export function viaMaker(): any[] { const v = maker(); return [v.shift()]; }
export function holey(): any[] { const xs = new Array(3); xs[1] = "h"; return [xs.shift(), xs.length]; }
export function frozen(): any { const xs = Object.freeze(["a", "b"]); try { return (xs as any).shift(); } catch (e) { return (e as Error).constructor.name; } }
export function matchArr(s: string): any[] { const m = /(a)(b)?/.exec(s); if (m === null) return ["none"]; return [m.shift(), m.length, m.indexOf("a")]; }
export function extraArgs(): any[] { const xs = ["a", "b"]; return [(xs as any).shift(1, 2), xs.length]; }
export function nilRecv(): any { const xs: string[] | null = null as any; try { return (xs as any).shift(); } catch (e) { return (e as Error).constructor.name; } }
export function emptyShift(): any[] { const xs: string[] = []; return [xs.shift(), xs.length]; }
export function closureSwap(): any[] { let xs: any = ["c0", "c1"]; const swap = (): void => { xs = new Bag(); }; const first = xs.shift(); swap(); return [first, xs.shift()]; }

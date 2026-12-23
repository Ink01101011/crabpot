// Bindings another module (`t.ts`) imports; `o`, `k`, `t` and the default are assigned here after their declaration.
export const log: any[] = [];
export let o: any = { k: 1 };
export let k: any = 'k';
export let t: any = [1, 2];
export const c: any = { k: 1 };
export let never: any = { k: 1 };
let d: any = { k: 5 };
export { d as default };

export function reset(): any {
  o = { k: 1 };
  k = 'k';
  t = [1, 2];
  d = { k: 5 };
  log.length = 0;
  return o;
}
export function swap(): any {
  o = {
    k: 100,
    get g() { o = { g: 3 }; return 1; },
    set g(v: any) { log.push(v); },
  };
  t = [10, 20];
  d = { k: 50 };
  return 'k';
}
export function swapKey(v: any): any { k = 'j'; return v; }
export function now(): any { return [o, k, t, d, log]; }

// J105-CFX: V8's TypeError when an array pattern's value does not iterate, by form and by value.
function m(f: () => string): string {
  try { return f(); } catch (e) { return (e as Error).name + ":" + (e as Error).message; }
}
function p1([a]: any): string { return String(a); }
function p2(x: number, [a, b]: any): string { return String(a) + String(b); }
const n: any = null;
const u: any = undefined;
const five: any = 5;
const t: any = true;
const o: any = { a: 1 };
const fn: any = (): number => 1;
const big: any = 10n;
function mk(): any { return null; }
export function probe(): string {
  return [
    m(() => { const [a] = (null as any); return String(a); }),
    m(() => { const [a] = (undefined as any); return String(a); }),
    m(() => { const [a] = n; return String(a); }),
    m(() => { const [a] = u; return String(a); }),
    m(() => { let [a] = n; return String(a); }),
    m(() => { const [a, b] = five; return String(a) + String(b); }),
    m(() => { const [a] = t; return String(a); }),
    m(() => { const [a] = o; return String(a); }),
    m(() => { const [a] = fn; return String(a); }),
    m(() => { const [a] = big; return String(a); }),
    m(() => { const [a] = mk(); return String(a); }),
    m(() => p1(null)),
    m(() => p1(undefined)),
    m(() => p1(5)),
    m(() => p2(1, null)),
    m(() => { const [, b] = n; return String(b); }),
    m(() => { const [a] = o.a; return String(a); }),
    m(() => { const box = { v: null as any }; const [a] = box.v; return String(a); }),
    m(() => { const [a] = (n as any); return String(a); }),
    m(() => { const [a] = (null as unknown as number[]); return String(a); }),
    m(() => { let a: any; let b: any; [a, b] = n; return String(a); }),
  ].join(" | ");
}

// J105-CFX: an array pattern whose value does not iterate, in the forms V8 words by the value's kind (a literal, a member, parentheses, a parameter, an assignment pattern).
function m(f: () => string): string {
  try { return f(); } catch (e) { return (e as Error).name + ":" + (e as Error).message; }
}
function p1([a]: any): string { return String(a); }
function p2(x: number, [a, b]: any): string { return String(a) + String(b); }
const n: any = null;
const o: any = { a: 1 };
function mk(): any { return null; }
const obj = { mk: (): any => null };
export function probe(): string {
  return [
    m(() => { const [a] = (null as any); return String(a); }),
    m(() => { const [a] = (undefined as any); return String(a); }),
    m(() => { let [a, b] = (7 as any); return String(a) + String(b); }),
    m(() => p1(null)),
    m(() => p1(undefined)),
    m(() => p1(5)),
    m(() => p2(1, null)),
    m(() => { const [a] = o.a; return String(a); }),
    m(() => { const box = { v: null as any }; const [a] = box.v; return String(a); }),
    m(() => { const [a] = (n as any); return String(a); }),
    m(() => { const [a] = (mk()); return String(a); }),
    m(() => { const [a] = obj.mk(); return String(a); }),
    m(() => { let a: any; let b: any; [a, b] = n; return String(a) + String(b); }),
    m(() => { const [a, b] = "xy"; let c: any; let d: any; [c, d] = [1, 2]; return a + b + c + d; }),
  ].join(" | ");
}

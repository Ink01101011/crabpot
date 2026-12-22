const n: any = null;
function mk(): any { return null; }
const obj = { mk: (): any => null, v: null as any };
function m(f: () => string): string {
  try { return f(); } catch (e) { return (e as Error).name + ":" + (e as Error).message; }
}
export function probe(): string {
  return [
    m(() => { const [a] = (n); return String(a); }),
    m(() => { const [a] = (mk()); return String(a); }),
    m(() => { const [a] = obj.mk(); return String(a); }),
    m(() => { const [a] = n!; return String(a); }),
    m(() => { const r: string[] = []; for (const [k] of [null] as any) r.push(String(k)); return r.join(); }),
    m(() => { const [a, b] = "xy"; let c: any; let d: any; [c, d] = [1, 2]; return a + b + c + d; }),
  ].join(" | ");
}

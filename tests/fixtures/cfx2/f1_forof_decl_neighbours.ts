// J105-CFX2 row 2: a declaration-head for-of over values typed any: what iterates still does (by its own rules), what
// does not throws V8's TypeError naming the operand.
function m(f: () => string): string {
  try { return f(); } catch (e) { return (e as Error).name + ":" + (e as Error).message; }
}
function* gen(): Generator<number> { yield 1; yield 2; }
function mk(): any { return 7; }
export function probe(): string {
  const s: any = "a\u{1F600}b";
  const mp: any = new Map<string, number>([["k", 1], ["j", 2]]);
  const st: any = new Set<number>([3, 4]);
  const arr: any = [1, "x", null];
  const ta: any = new Uint8Array([5, 6]);
  const nul: any = null;
  const und: any = undefined;
  const num: any = 7;
  const obj: any = { a: 1 };
  const box: any = { v: { b: 2 } };
  const out: string[] = [];
  out.push(m(() => { const r: string[] = []; for (const c of s) r.push(c); return r.join(","); }));
  out.push(m(() => { const r: string[] = []; for (const e of mp) r.push(String(e)); return r.join(";"); }));
  out.push(m(() => { const r: string[] = []; for (const [k, v] of mp) r.push(k + "=" + v); return r.join(";"); }));
  out.push(m(() => { const r: string[] = []; for (const x of st) r.push(String(x)); return r.join(","); }));
  out.push(m(() => { const r: string[] = []; for (const x of gen()) r.push(String(x)); return r.join(","); }));
  out.push(m(() => { const r: string[] = []; for (const x of arr) r.push(String(x)); return r.join(","); }));
  out.push(m(() => { const r: string[] = []; for (const x of ta) r.push(String(x)); return r.join(","); }));
  out.push(m(() => { const r: string[] = []; for (const x of nul) r.push(String(x)); return r.join(","); }));
  out.push(m(() => { const r: string[] = []; for (const x of und) r.push(String(x)); return r.join(","); }));
  out.push(m(() => { const r: string[] = []; for (const x of num) r.push(String(x)); return r.join(","); }));
  out.push(m(() => { const r: string[] = []; for (const x of obj) r.push(String(x)); return r.join(","); }));
  out.push(m(() => { const r: string[] = []; for (const x of box.v) r.push(String(x)); return r.join(","); }));
  out.push(m(() => { const r: string[] = []; for (const x of mk()) r.push(String(x)); return r.join(","); }));
  out.push(m(() => { const r: string[] = []; for (const [a, b] of obj) r.push(String(a) + String(b)); return r.join(","); }));
  out.push(m(() => { const r: string[] = []; for (const { a } of num) r.push(String(a)); return r.join(","); }));
  out.push(m(() => { const r: string[] = []; for (let x of nul) r.push(String(x)); return r.join(","); }));
  return out.join(" | ");
}

class A { x = 1; }
export function probe(): string {
  const r: any[] = [];
  const vs: any[] = [new Date(0), /a/g, new Map(), new Set(), [1], new Uint8Array(2), new Error('e'), new A(), () => 1, Symbol];
  for (const v of vs.slice(0, 9)) { const s = Object.getOwnPropertySymbols(v); r.push([s.length, Array.isArray(s), s.concat([]).length, s]); s.push(Symbol('t')); r.push(Object.getOwnPropertySymbols(v).length); }
  return JSON.stringify(r);
}

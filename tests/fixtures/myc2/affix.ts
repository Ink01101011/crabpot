// J105-MYC2: `startsWith` / `endsWith` whose answer is kept: a boolean, not a number, in a compiled module too.
const NAME: string = 'alpha.md';
const HELD = NAME.endsWith('.md');
function direct(s: string): boolean { return s.startsWith('a'); }
function loose(s: any): any { return s.endsWith('b'); }
function narrowed(s: unknown): any { return typeof s === 'string' ? s.startsWith('a') : 'no string'; }
function early(s: unknown): any {
  if (typeof s !== 'string') return null;
  const kept = s.endsWith('b');
  return { kept, not: !s.endsWith('t9'), twice: !!s.endsWith('t9') };
}
function both(s: any): any { return s.length > 1 && s.startsWith('a') && s.endsWith('b'); }
function left(s: any, x: any): any { return s.startsWith('a') && x; }
function either(s: any): any { return s.startsWith('a') || s.endsWith('b'); }
function nullish(s: any): any { return s.startsWith('a') ?? 'never'; }
function strict(s: string): any { return [s.startsWith('a') === true, s.startsWith('a') !== false, s.endsWith('b') == true]; }
function text(s: any): any { return [`${s.startsWith('a')}`, String(s.endsWith('b')), typeof s.startsWith('a'), JSON.stringify([s.startsWith('a')])]; }
function chosen(s: any, c: boolean): any { return c ? s.startsWith('a') : s.endsWith('b'); }
function each(xs: any[]): any { return xs.map((x) => x.startsWith('a')); }
function later(s: any): any { const f = () => s.endsWith('b'); return [f(), f()]; }
function loop(xs: string[]): any { const out: any[] = []; for (const x of xs) { const y = x.startsWith('a'); out.push(y, x.endsWith('b')); } return out; }
function deep(s: string, n: number): any { return n === 0 ? [s.startsWith('a')] : [s.endsWith('b'), deep(s + 'b', n - 1)]; }
function counted(s: string): any { const m = new Map<any, number>(); m.set(s.startsWith('a'), 1); m.set(true, 2); return m.size; }
function assigned(s: any): any { let k: any = 0; k = s.startsWith('a'); const o: any = {}; o.x = s.endsWith('b'); return [k, o]; }
function cased(s: any): any { switch (true) { case s.startsWith('a'): return 'a'; case s.endsWith('b'): return 'b'; default: return 'none'; } }
// Only tested: the text stays Python's own word on the literal.
function tested(s: any, xs: any[]): any {
  const out: any[] = [];
  if (s.startsWith('t1')) out.push(1);
  if (!s.endsWith('t2') && (s.startsWith('t3') || xs.length > 0)) out.push(2);
  while (s.startsWith('t4')) s = s.slice(2);
  out.push(s.endsWith('t5') ? 'y' : 'n');
  return [out, xs.filter((x) => x.endsWith('t6')), xs.some((x) => x.endsWith('t7')), xs.every((x) => !x.endsWith('t8'))];
}
export function probe(): string {
  const rows: any[] = [HELD, narrowed(3), early(3), left('ab', 'x'), left('b', 'x'), each(['a', 'b']), loop(['ab', 'ba']), deep('ab', 2)];
  for (const s of ['ab', 'a', 'b', '']) {
    rows.push([s, direct(s), loose(s), narrowed(s), early(s), both(s), either(s), nullish(s), strict(s), text(s), chosen(s, true), chosen(s, false), later(s), counted(s), assigned(s), cased(s)]);
  }
  rows.push(tested('t1t5', ['xt6', 'xt7']), tested('t4t4t2', []), tested('t3', ['xt8']));
  return rows.map((r) => JSON.stringify(r)).join('\n');
}

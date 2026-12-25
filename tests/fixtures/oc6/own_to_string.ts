const er = (f: any) => { try { return f(); } catch (e: any) { return e.name + ': ' + e.message; } };
class K { toString: any = 5; }
class M { toString(): any { return 'm'; } }
const o: any = { toString: 1 }, n: any = { q: { toString: null } }, z: any = new K();
function p1(p: any): any { return p.toString(); }
function p2(p: any): any { return p.q.toString(); }
function p3(p: any): any { return p.toString(16); }
function probe(): any {
  const p: any = { toString: undefined }; const s: any = { a: 1 }; s.toString = 'x';
  const l: any = { toString: () => 'own' }; const i: any = { toLocaleString: null };
  return [er(() => o.toString()), er(() => p.toString()), er(() => z.toString()), er(() => n.q.toString()), er(() => s.toString()), er(() => p1(o)), er(() => p1({ toString: 1 })), er(() => p2(n)), p1(5), p1('s'), p1([1, 2]), p1({}), p1(l), p3(255), l.toString(), p1(new M()), er(() => p1(null)), er(() => p1(undefined)), er(() => `${o}`), er(() => ({ toString: 3 } as any).toString()), er(() => p1(z)), er(() => o.toString?.()), er(() => (o as any)['toString']())].join('\n');
}
console.log(probe());

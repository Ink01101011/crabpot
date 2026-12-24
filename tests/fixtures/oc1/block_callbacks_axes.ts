class Repo { xs = [{ id: 1, tags: new Set(['a']) }, { id: 2, tags: new Set(['b']) }]; find(p: (i: any) => boolean) { return this.xs.filter(p); }
  rep() { return ['a', 'b'].map((tag) => ({ tag, ids: this.find((i) => i.tags.has(tag)).map((i) => i.id) })); } }
export function loops(): any { const fs: any[] = []; for (let i = 0; i < 3; i++) { const k = i * 2; fs.push([1].map((x) => [2].map((y) => { return () => k + x + y; })[0])[0]); } return fs.map((f) => f()); }
export function rec(n: number): any { return n ? [n].map((x) => [0].map((y) => { return [x, y, rec(n - 1)]; })) : 0; }
export function shadow(x: any): any { return [1].map((y) => { const x = y + 1; return [x].map((y) => { const x = y * 2; return x; }); }).concat([x]); }
const t = (f: any) => { try { return f(); } catch (e: any) { return e.name + ':' + e.message; } };
export function probe(): string {
  const o: any = {}; let hits = 0; const inc = () => ++hits;
  const thr = t(() => [1].map((x) => [2].map((y) => { throw new RangeError('r' + x + y); }))); const un = t(() => o.xs.map((x: any) => { return x; }));
  const order: any[] = []; const src = () => { order.push('src'); return [1]; }; src().map((x) => [x].map((y) => { order.push('cb'); return y; })); const cond = hits ? [1].map((x) => { inc(); return x; }) : 'no';
  const same = [1, 1].map((x) => () => x); const args = [['a', 'b']].map((p) => p.map((q, i) => { return q + i; }));
  return JSON.stringify([new Repo().rep(), loops(), rec(2), shadow(7), thr, un, order, cond, hits, same[0] === same[1], args]);
}

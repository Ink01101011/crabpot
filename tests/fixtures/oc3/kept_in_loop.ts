class T { fs: any[] = []; some(f: any) { this.fs.push(f); return this; } sort(f: any) { this.fs.push(f); return this; } }
const own: any = { fs: [], map(f: any) { this.fs.push(f); }, reduce(f: any) { this.fs.push(f); }, find(f: any) { this.fs.push(f); } };
const run = (o: any) => JSON.stringify(o.fs.map((f: any) => { try { return f(); } catch (e: any) { return e.name; } }));
function any(o: any, n: number) { for (let i = 0; i < n; i++) { o.map((x: any) => [i, x]); const d = i * 2; o.find((x: any, y: any) => () => d + i); } }
export function probe(): string {
  const t = new T(), out: any[] = [];
  for (const [a, b] of [[1, 2], [3, 4]]) { t.some(() => a + b); t.sort((x: any, y: any) => ({ a, b, x })); }
  for (const k in { p: 1, q: 2 }) t.some(function () { return k; });
  let w = 0; while (w < 3) { const z = w++; own.reduce((s: any, x: any) => z + (s === undefined ? 10 : 0), 0); if (z === 1) continue; t.some(() => z); }
  for (let i = 0; i < 2; i++) for (let j = 0; j < 2; j++) own.map(() => i * 10 + j);
  any(own, 2); any({ map() {}, find() {} }, 1);
  const xs: any = [1, 2, 3]; let hit = 0; for (const k of xs) { if (xs.some((x: any) => x === k + 1)) hit++; xs.map((x: any) => x + k).find((x: any) => x > k); out.push(xs.reduce((s: any, x: any) => s + x * k, 0)); }
  const cond = own.fs.length > 0 ? own : xs; for (const k of ['m', 'n']) cond.map(() => k);
  for (const k of [7, 8]) { const g = [1].map(() => t.some(() => k)); out.push(g.length); }
  return JSON.stringify([run(t), run(own), own.fs.filter((f: any) => { const r = f(); return typeof r === 'function'; }).map((f: any) => f()()), hit, out]);
}

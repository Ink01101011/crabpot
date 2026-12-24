class I { some(...a: any[]) { return ['I', ...a.map((x: any) => typeof x)]; } forEach(f: any, t: any) { f.call(t, 1); } }
function mod(this: any, x: any) { return this ? this.k === x : 'none'; }
const own = { some: (...a: any[]) => ['O', ...a.map((x: any) => typeof x)] };
export function s1(o: any, t: any) { return o.some(mod, t); } export function s2(o: any, t: any) { return o.some((x: any) => x === 2, t); } export function s3(o: any, f: any, t: any) { return o.some(f, t); }
const er = (f: any) => { try { return f(); } catch (e: any) { return e.name + ':' + e.message; } };
export function probe(): string {
  const xs = [1, 2], i = new I(); const seen: any[] = [];
  i.forEach(function (this: any, x: any) { seen.push(this.q, x); }, { q: 'Q' }); xs.forEach(function (this: any, x: any) { seen.push(this.q, x); }, { q: 'A' });
  return JSON.stringify([[xs, i, own].map((o: any) => [s1(o, { k: 2 }), s2(o, 3), s3(o, mod, { k: 9 }), s3(o, (y: any) => y > 1, null)]), s3(i, 1, 2), s3(own, 'a', null), seen, new Map([[1, 2]]).size, er(() => s1(undefined, 1))]);
}

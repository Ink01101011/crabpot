class L { fs: any[] = []; forEach(f: any) { this.fs.push(f); return this; } map(f: any) { this.fs.push(f); return this; } find(f: any) { this.fs.push(f); return f(); } sort(f: any) { return f(); } reduce(f: any, z: any) { return [f(), f(1), f(1, 2, 3), z]; } run(...a: any[]) { return this.fs.map((f: any) => f(...a)); } }
const own: any = { some: (f: any) => f(), filter: (f: any, t: any) => [f(), f(4), t] };
class F { every = (f: any) => f(); }
const er = (f: any) => { try { return f(); } catch (e: any) { return e.name + ':' + e.message; } };
export function reg(o: any, k: any) { return o.map((x: any) => [k, x]); }
export function probe(): string {
  const l = new L(); l.forEach((x: any) => typeof x).map((x: any, i: any) => [x, i]); l.forEach((x: any) => (y: any) => [x, y].length); reg(l, 'k'); l.map((_: any, i: any) => i); l.map(([a]: any) => a);
  l.fs.pop(); const n = new L(); n.map(([a]: any) => a); const s = new L(); s.map(String); s.map(parseInt); s.map((...r: any[]) => r.length);
  return JSON.stringify([l.run().map((v: any) => typeof v === 'function' ? v() : v), l.run(5).length, l.find((x: any) => x === undefined), l.sort((a: any, b: any) => [a, b]), l.reduce((a: any, b: any) => [a, b], 0), own.some((x: any) => typeof x), own.filter((x: any) => typeof x, 9), new F().every((x: any) => x === undefined), er(() => n.run()).slice(0, 9), s.run(), s.run('12', 3), reg([1, 2], 'a'), [3, 1].sort((a: any, b: any) => a - b)]);
}

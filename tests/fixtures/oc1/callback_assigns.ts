let mod = 0; export let last: any = null;
class K { n = 0; #p = 0; add(xs: any[]) { xs.forEach((x) => (this.n += x)); xs.forEach((x) => (this.#p += x)); return [this.n, this.#p]; } }
function sum(xs: any[]) { let t = 0; const r = xs.map((x) => (t += x)); xs.forEach((x, i) => (t = x + i)); return [t, r]; }
async function defer() { let release: any; const p = new Promise((r) => (release = r)); let done = 0; const q = p.then((v: any) => (done = v)); release(5); await q; return done; }
export function probe(): string {
  const o: any = {}; let a: any = 1, b: any = 2, c = 0, s = '';
  [[1, 2], [3, 4]].forEach(([x, y]) => ([a, b] = [y, x]));
  [{ v: 7 }].forEach((z) => ({ v: c } = z));
  const ups = [1, 2, 3].map(() => c++), downs = [1, 2].map(() => --c);
  ['a', 'b'].forEach((k) => (s ||= k)); let nn: any = null; [1, 2].forEach((k) => (nn ??= k));
  [1, 2].forEach((x) => (mod += x)); [4].forEach((x) => (last = x));
  const red = [1, 2, 3].reduce((acc, x) => (acc += x), 10); let seen = 0; const redo = [1.5, 2].reduce((acc: any, x: any) => (seen = acc + x), 0);
  const srt = [3, 1, 2].sort((x, y) => (c = x - y));
  const fnd = [1, 2, 3].find((x) => (a = x > 1)), some = [0, 5].some((x) => (b = x)), flt = [0, 1, 2].filter((x) => (b = x));
  const fns = [1, 2].map((k) => { let m = 0; [1, 2, 3].forEach((x) => (m += x * k)); return () => m; }); let q = 0;
  for (const k of [1, 2]) [10, 20].forEach((x) => (q += x * k));
  [1, 2].forEach((x) => [10].forEach((y) => (q += x * y)));
  const rep = 'aXbX'.replace(/X/g, () => String(++q)); const deep = [1, 2].map((x) => (o['k' + x] = x) + (q = x));
  const sh = [5].map((mod) => (mod = mod + 1)); const cond = [1, 2, 3].map((x) => x > 1 && (c = x));
  return JSON.stringify([sum([1, 2, 3]), a, b, c, ups, downs, s, nn, mod, last, red, seen, redo, srt, fnd, some, flt, fns.map((f) => f()), q, rep, deep, o, sh, cond, new K().add([1, 2]), typeof defer]);
}

// J105-MYC2: an operand is held while a later one runs, and two blocks of a function each make their own function.
const wait = async (x: any): Promise<any> => { await null; return x; };
const list = (...xs: any[]): any[] => xs;
let shared = 1;

class Own {
  tail: string;
  constructor(tail: string) { this.tail = tail; }
  endsWith(x: string): string { return `own ${x}${this.tail}`; }
}
function ends(s: any): any { return s.endsWith('b'); }
function names(): any {
  let a: any = 1; const r: any[] = [];
  r.push(a + (a = 2)); r.push([a, (a = 3), a]); r.push(list(a, a++, a, ++a)); r.push({ x: a, y: (a = 9), z: a });
  r.push(a === (a = 10), a < (a = 11), `${a}${(a = 12)}${a}`);
  r.push(a - (a -= 5), (a = 1) + (a = 2), -a + (a = 5), [[a, (a = 6)], a, (a = 7)]);
  a += (a = 1); r.push(a); a -= (a = 3) + a; r.push(a); let s = 'p'; s += (s = 'q'); r.push(s, (s += (s = 'r')), s);
  return r;
}
function members(): any {
  let xs: any = ['a', 'b', 'c']; let k = 0; const keep = xs; const out: any[] = [];
  out.push(xs[k] + xs[++k] + xs[k++]); out.push(xs.includes((xs = ['q'], 'a')), xs); out.push(keep[k] === keep[(k = 0)]);
  const t: any[] = [0, 0, 0]; k = 0; t[k] = keep[k++]; t[k++] = k; out.push(t, k);
  let s: any = 'x'; out.push(s.replace('x', (s = 'y')) + s, s.concat(s, (s = 'z'), s));
  let f: any = (n: number) => n + 1; out.push(f((f = (n: number) => n * 10, 4)), f(4));
  return out;
}
function params(a: any, b: any = 2): any { return [a, b, (a = b), a, (b = 5), [a, b]]; }
function outer(): any { const r = [shared, (shared = 4), shared]; const up = () => { shared += 1; return shared; }; return [r, shared, up(), shared]; }
function rec(n: number): any { let m = n; return n === 0 ? [m, (m = -1)] : [m, rec(n - 1), (m = m * 2), m]; }
function loops(): any { const out: any[] = []; for (let i = 0; i < 3; i++) { let j = i; out.push([j, (j += 1), j]); } return out; }
function tests(): any { let a: any = 0; return [a || (a = 3), a && (a = 0), a ?? (a = 8), a ? (a = 1) : (a = 2), a]; }

function twins(c: boolean): any {
  const out: any[] = [];
  { const f = () => 1; out.push(f(), f.name, f.length); }
  { const f = (x: any) => [2, x]; out.push(f(7), f.name, f.length); }
  { const f = function () { return 3; }; out.push(f(), f.name, String(f)); }
  if (c) { const g = 5; out.push(g); } else { const g = () => 6; out.push(g()); }
  if (!c) { const g = 5; out.push(g); } else { const g = () => 6; out.push(g()); }
  { const h = String; out.push(h(1)); }
  { const h: any = (y: any) => 'mine'; out.push(h(1)); const j = () => h(2); out.push(j()); }
  const kept: any[] = [];
  for (const n of [1, 2]) { { const p = () => n; kept.push(p); } { const p = () => n * 10; kept.push(p); } }
  out.push(kept.map((p) => p()));
  return out;
}

async function awaits(): Promise<any> {
  let k: any = 0; const out: any[] = [];
  out.push([await wait(1), await wait(2), await wait(3)]);
  out.push((await wait(3)) + (await wait(4)));
  out.push({ a: await wait('a'), b: await wait('b') });
  out.push(list(await wait(1), list(await wait(2), await wait(3))));
  out.push(`${await wait('s')}-${await wait('t')}`);
  out.push([(k = await wait(5)), await wait(6), k]);
  out.push([k, (k = await wait(7)), k]);
  out.push((await wait('m')).concat(await wait('n'), await wait('o')));
  out.push((await wait(1)) < (await wait(2)));
  out.push((await wait(true)) ? await wait('y') : await wait('n'));
  out.push((await wait(['u', 'v']))[await wait(1)]);
  out.push([await wait(1), 5, k]);
  k += await wait(1); k += (k = await wait(2)); out.push(k);
  return out;
}
async function* agen(): any { const r = [yield 1, yield 2]; yield r; }

export function probe(): string {
  return [ends('ab'), ends('a'), ends(new Own('?')), names(), members(), params(1), params(1, 3), outer(), rec(2), loops(), tests(), twins(true), twins(false)].map((r) => JSON.stringify(r)).join('\n');
}
export async function late(out: any): Promise<void> {
  const all = await awaits();
  out(JSON.stringify(all));
  const g = agen(); const seen: any[] = [];
  for (const x of [0, 'x', 'y', 'z']) { const step = await g.next(x); seen.push(step); }
  out(JSON.stringify(seen));
}

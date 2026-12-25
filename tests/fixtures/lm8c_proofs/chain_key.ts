// J105-LMR6 B2: `v?.[key]` ends at a nullish `v`; JS never runs the key.
const log: any[] = [];
const act = (k: any): any => { log.push(k); return k; };
const boom = (): any => { throw new Error('boom'); };
const make = (): any => ({ a: { b: (x: any) => ['b', x], c: 1, a: { a: 5 } }, it: [5, 6], g: null });
const pass = (v: any): any => { log.push('pass'); return v; };

const top: any = (null as any)?.[act('top')];
const early = log.slice();

class K {
  s: any;
  constructor(s: any) { this.s = s; }
  read(): any { return this.s?.[act('a')]; }
  static q: any = (null as any)?.[act('static')];
}

function forms(v: any): any[] {
  const nul: any = null;
  let k: any = 'a';
  let n: any = 0;
  return [
    () => v?.[act('a')],
    () => (v?.[act('a')]) ?? 'none',
    () => (v?.[act('a')] ? 1 : 2),
    () => !v?.[act('a')],
    () => typeof v?.[act('a')],
    () => v?.[act('a')] === undefined,
    () => `${v?.[act('g')]}`,
    () => [1, v?.[act('a')], act('y')].length,
    () => v?.[boom()],
    () => v?.[nul.k],
    () => [v?.[n++], n],
    () => v?.['' + act('g')],
    () => v?.[k ? act('a') : 'g'],
    () => pass(v)?.[act('a')],
    () => v?.g?.[act('a')],
    () => v?.a?.[act('a')],
    () => v?.[act('a')]?.[act('a')]?.[act('a')],
    () => v?.[act('a')].c,
    () => v?.[k].b(act('z')),
    () => [1, 2].map((x) => v?.[act(x)]).length,
    () => (v?.[act('it')] ?? [1, 2]).map((x: any) => x + 1),
    () => (v?.it?.[act(0)] ?? 'none'),
    () => [...(v?.[act('it')] ?? [3])],
    () => new K(v).read(),
  ];
}

function deep(v: any, n: number): any { return n ? v?.[deep(v, n - 1) ? act('a') : act('g')] : act('e'); }

export function probe(): string {
  const out: any[] = [top === undefined, early, K.q === undefined];
  for (const v of [null, undefined, make()] as any[]) {
    for (const f of forms(v)) {
      log.length = 0;
      let got: any;
      try { got = f(); } catch (e) { got = (e as Error).name; }
      out.push([got === undefined ? 'U' : got, log.slice()]);
    }
    log.length = 0;
    out.push([deep(v, 3) === undefined, log.slice()]);
  }
  log.length = 0;
  let i = 0;
  for (const v of [null, make(), undefined, make()] as any[]) {
    const got: any = v?.[i++ ? 'g' : 'a'];
    out.push([got === undefined, i, v?.[act(i)] === undefined, log.length]);
  }
  const later: any[] = [];
  for (const v of [null, make()] as any[]) later.push(() => v?.[act('g')]);
  out.push([later[0]() === undefined, later[1](), log.length]);
  return JSON.stringify(out);
}

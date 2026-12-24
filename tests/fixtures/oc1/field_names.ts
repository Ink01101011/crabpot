export const outer = 'module';
export const fooBar = 'fb';
class S {
  r: any; k = 1;
  constructor(reducer: any, state: any, cb: any = 0) { this.r = reducer; const local = state; let x = local; { const blk = 3; x = blk + cb; } this.k = x; }
  d = (a: any) => { const reducer = 1; return this.r(a, reducer); };
  e = (reducer: any, state = reducer) => [reducer, state];
  f = { st(state: any) { return state + 1; }, g: (cb: any) => { let x = cb; { const local = x * 2; x = local; } return x; } };
  h = [1, 2].map((state) => state * 10);
  i = ({ reducer }: any) => reducer;
  j = ([state, cb]: any) => state + cb;
  l = (a: any) => this.r.state ?? this.r(a, 'state reducer');
  m = function (this: any, blk: any) { const g = () => blk; return g(); };
  n = (v: any) => { for (const x of v) { if (x > 1) return x; } return 0; };
  o = (local: any) => [local].filter((reducer) => reducer).map((cb: any) => { const state = cb; return state + 1; });
}
export function probe(): string {
  const f: any = (a: any, b: any) => [a, b]; const xs = [new S(f, 1), new S((a: any) => a, 2, 9)];
  return JSON.stringify(xs.map((s: any) => [s.k, s.d(5), s.e(1), s.e(1, 2), s.f.st(1), s.f.g(4), s.h, s.i({ reducer: 7 }), s.j([1, 2]), s.l(3), s.m(8), s.n([1, 2, 3]), s.o(6)]).concat([[xs[0].d !== xs[1].d] as any]));
}

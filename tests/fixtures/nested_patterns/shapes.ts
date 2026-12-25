// shapes
const s = (x: any[]) => x.map((e) => (e === undefined ? 'U' : JSON.stringify(e))).join();
const over = (vs: any[], ...fs: any[]) => vs.map((v) => fs.map((f) => { try { return f(v); } catch (e: any) { return e.name + ': ' + e.message; } }));
function shapes() {
  const nul = [{}, null, { a: null }];
  return JSON.stringify([
    over([...nul, { a: { b: 1 } }], ({ a: { b } = {} }: any) => s([b]), (v: any) => { const { a: { b: c } = { b: 2 } } = v; return s([c]); },
      (v: any) => { for (const { a: { b } = {} } of [v]) return s([b]); }, (v: any) => { let b; ({ a: { b } = {} } = v); return s([b]); }, ([{ a: { b } = {} }]: any = [{}]) => s([b])),
    over([...nul, undefined, { a: { b: 1 } }], ({ a: { ['b']: c } }: any) => s([c]), (v: any) => { const { a: { ['b']: c } } = v; return s([c]); }, ({ a: { ...c } }: any) => s([c]),
      (v: any) => { const { ['a']: c = 1 } = v; return s([c]); }, ({ ['a']: c = 1 }: any) => s([c]), (v: any) => { const [{ ['a']: c }] = [v]; return s([c]); }),
    over([...nul, { a: 0 }], (v: any) => { for (const { a: {} } of [v]) return 'ok'; }, (v: any) => { for (const { a: [] } of [v]) return 'ok'; }, (v: any) => { for (const { a: [b] } of [v]) return s([b]); }),
    over([{ 0: 1, 1: { 2: 3 }, '1.5': 'xy' }, [1, [2, 3, 4]], {}, null, { 1: null }], ({ 0: a, 1: { 2: b } }: any) => s([a, b]), (v: any) => { const { 1: {}, 0: a = 9 } = v; return s([a]); }, (v: any) => { const { 1.5: [a] = 'q', ...r } = v; return s([a, r]); }),
  ]);
}

export function probe(): string {
  return JSON.stringify([JSON.parse(shapes())]);
}

const O = Object;
function run(): any { const out: any[] = [O.keys({ a: 1 })]; try { throw new Error('zz'); } catch (O: any) { out.push(O.message, typeof O.keys); } const f = function (O: any) { return O.keys({ b: 1 }); }; out.push(f({ keys: () => 'own' })); for (const O of [{ keys: () => 'lp' }]) out.push(O.keys()); { const O: any = { keys: () => 'blk' }; out.push(O.keys()); } return out; }
export function probe(): string {
  return JSON.stringify(run());
}

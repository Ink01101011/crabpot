const t = (f: any) => { try { return JSON.stringify(f()); } catch (e: any) { return e.name + ': ' + e.message; } };
const message = 'mod'; let tm: any; try { throw { message: 'tl', cause: { code: 7 } }; } catch ({ message, cause: { code } }: any) { tm = [message, code]; }
export function probe() {
  const out: any[] = [tm, message]; const code = 'outer'; const fs: any[] = [];
  try { throw new TypeError('m1', { cause: { code: 'C' } }); } catch ({ message, name, cause: { code }, ...rest }: any) { out.push(message, name, code, rest); }
  try { null!.x; } catch ({ message }: any) { out.push(message); } out.push(message, code);
  try { throw [1, { z: 2 }, 3, 4]; } catch ([a, { z, y = a + z }, ...r]: any) { a += 1; r.push(a); out.push(a, z, y, r); }
  for (const i of [1, 2]) { try { throw { i, k: undefined }; } catch ({ i: n, k = n * 10 }: any) { fs.push(() => [n, k]); const code = n + 5; out.push(code); } }
  try { try { throw { a: 1 }; } catch ({ a }: any) { throw { a: a + 1 }; } } catch ({ a }: any) { { const a = 'in'; out.push(a); } out.push(a, [1].map((q) => q + a), (() => { const a = 0; return a; })()); }
  const vs: any[] = [{}, { a: null }, 5];
  for (const v of vs) out.push(t(() => { try { throw v; } catch ({ a }: any) { return a; } }), t(() => { try { throw v; } catch ([a]: any) { return a; } }), t(() => { try { throw v; } catch ({ a: { b } }: any) { return b; } }), t(() => { try { throw v; } catch ({ a: [b] }: any) { return b; } }), t(() => { try { throw v; } catch ({ a = 1 }: any) { return a; } }), t(() => { try { throw v; } catch ({ a: { b } = {} }: any) { return b; } }), t(() => { try { throw v; } catch ({}: any) { return 1; } }), t(() => { try { throw v; } catch ({ ...r }: any) { return r; } }), t(() => { try { throw v; } catch ({ ['a']: b }: any) { return b; } }));
  return JSON.stringify([out, fs.map((f) => f())]);
}

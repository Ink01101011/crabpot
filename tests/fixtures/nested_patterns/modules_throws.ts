const t = (f: any) => { try { return JSON.stringify(f()); } catch (e: any) { return e.name + ': ' + e.message; } };
let nul: any = null; const u: any = undefined; let msg: any = ''; let got: any = 'none';
try { const { q: { r } } = nul; got = r; } catch (e: any) { msg = e.message; }
try { const [q] = u; got = q; } catch (e: any) { msg += e.message; }
export function probe() { return JSON.stringify([msg, got, t(() => { const {} = nul; }), t(() => { const {} = u; return 1; }), t(({}: any) => 1), t(() => (({}: any) => 1)(null)), t(() => { for (const {} of [null] as any) return 1; }), t(() => { for (const {} of [1] as any) return 1; })]); }

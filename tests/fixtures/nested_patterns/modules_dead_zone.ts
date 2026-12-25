const out: any[] = []; const t = (f: any) => { try { return f(); } catch (e: any) { return e.name + ': ' + e.message; } };
const rd = () => t(() => ta); const rd2 = () => t(() => tb); const rl = () => t(() => tl); const rm = () => t(() => tm);
out.push(rd());
const { ta = rd(), x2 = rd() } = {} as any; const [tb = rd2(), x3 = rd2()] = [] as any[]; let { tl = rl(), x4 = rl() } = {} as any; let [tm = rm(), x5 = rm()] = [] as any[];
export function probe() { return JSON.stringify([out, ta, x2, tb, x3, tl, x4, tm, x5]); }

const log: any[] = []; const d = (n: any) => (log.push(n), n);
const o: any = { get g() { log.push('get g'); return undefined; }, get h() { log.push('get h'); return { i: 1 }; } };
const { g = d('dg'), h: { i, j = d('dj') }, [d('ck')]: ck = d('dck') } = (log.push('init'), o);
let [e1 = d('e1'), [e2 = d('e2')] = [], e3 = e1 + e2] = [] as any[];
export function probe() { return JSON.stringify([g, i, j, ck, e1, e2, e3, log]); }

export function probe() {
  const log: any[] = []; const src = new Proxy({ a: 1, b: 2 } as any, { get(o, k) { log.push('get ' + (typeof k === 'symbol' ? 'sy' : k)); return o[k]; } });
  const tg: any = { set a(v: any) { log.push('set a'); }, set b(v: any) { log.push('set b'); } }; Object.assign(tg, src);
  class G { a = 1; b = 2; } const g: any = new G(); Object.defineProperty(g, 'c', { get() { log.push('get c'); return 3; }, enumerable: true }); const o: any = Object.assign({}, g); return JSON.stringify([log, o]);
}

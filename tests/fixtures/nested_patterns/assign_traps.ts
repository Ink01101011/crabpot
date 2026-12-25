export function probe() {
  const log: any[] = []; const h: any = { ownKeys(o: any) { log.push('keys'); return Reflect.ownKeys(o); }, getOwnPropertyDescriptor(o: any, k: any) { log.push('gopd ' + (typeof k === 'symbol' ? 'sy' : k)); return Reflect.getOwnPropertyDescriptor(o, k); }, get(o: any, k: any) { log.push('get ' + (typeof k === 'symbol' ? 'sy' : k)); return o[k]; } };
  const sy = Symbol('s'); const r: any = Object.assign({ [sy]: 0 } as any, new Proxy({ a: 1, b: 2, [sy]: 3 } as any, h)); return JSON.stringify([log, r, r[sy]]);
}

// J105-EV2: probes of `global_own`; the answers beside it are Node v26.13.0's.
const T = (f: () => any): any => { try { const v = f(); return v === undefined ? 'undefined' : v; } catch (e: any) { return 'E:' + e.name + ':' + e.message; } };
// glob-destr
function p0(): string {
  const r: any[] = [];
  const g: any = globalThis; g.__a8 = 5; const { __a8, __a9 = 6 } = g; r.push(__a8, __a9);
  return JSON.stringify(r);
}
// glob-fn
function p1(): string {
  const r: any[] = [];
  const g: any = globalThis; g.__a3 = (x: number) => x + 1; r.push(g.__a3(2), g['__a3'](3)); const k: any = '__a3'; r.push(typeof g[k]);
  return JSON.stringify(r);
}
// glob-frozen
function p2(): string {
  const r: any[] = [];
  const g: any = globalThis; g.__b2 = [1]; g.__b2.push(2); r.push(g.__b2, g?.__b3?.x === undefined);
  return JSON.stringify(r);
}
// glob-null
function p3(): string {
  const r: any[] = [];
  const g: any = globalThis; g.__a2 = null; r.push(g.__a2, g.__a2 === undefined); g.__a2 = undefined; r.push(g.__a2 === undefined); g.__a2 = 'process'; r.push(g.__a2, typeof g.__a2); g.__a2 = 0; g.__a2 ||= 7; g.__a2++; r.push(g.__a2);
  return JSON.stringify(r);
}
// glob-own
function p4(): string {
  const r: any[] = [];
  const g: any = globalThis; r.push(g.__a1 === undefined); g.__a1 ??= { n: 1 }; r.push(g.__a1.n, (globalThis as any).__a1 === g.__a1, (globalThis as any).globalThis.__a1.n); g.__a1.n += 1; r.push((globalThis as any).__a1.n);
  return JSON.stringify(r);
}
// glob-this
function p5(): string {
  const r: any[] = [];
  const g: any = globalThis; g.__a4 = function (this: any) { return this === globalThis; }; r.push(g.__a4());
  return JSON.stringify(r);
}
export function probe(): string {
  return [
    'glob-destr ' + p0(),
    'glob-fn ' + p1(),
    'glob-frozen ' + p2(),
    'glob-null ' + p3(),
    'glob-own ' + p4(),
    'glob-this ' + p5(),
  ].join('\n');
}

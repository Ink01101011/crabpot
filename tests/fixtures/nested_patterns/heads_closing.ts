const log: any[] = [];
function* src() { try { yield [1]; yield [2]; } finally { log.push('closed'); } }
const it = (n: number): any => ({ [Symbol.iterator]() { let i = 0; return { next() { i++; return { done: i > n, value: [i] }; }, return() { log.push('ret' + i); return {}; } }; } });
export function probe() {
  let a: any, i: any; const f = () => { for ([a] of src()) return a; };
  for ([a] of src()) break; log.push(a); log.push(f()); for ([a] of it(3)) { if (a === 2) break; } log.push(a); for ([a] of it(2)) { } log.push(a);
  try { for ([a] of it(3)) throw new Error('x'); } catch (e: any) { log.push(e.message); }
  try { for ([[a]] of it(3) as any) log.push('no'); } catch (e: any) { log.push(e.name); }
  for (i of it(3)) break; log.push(i);
  const m = new Map<any, any>([['a', 1], ['b', 2]]); let k: any, v: any; for ([k, v] of m) { if (k === 'a') m.set('c', 3); log.push(k, v); }
  const xs: any[] = [[1], [2]]; for ([k] of xs) { if (xs.length < 4) xs.push([k + 10]); log.push(k); }
  return JSON.stringify(log);
}

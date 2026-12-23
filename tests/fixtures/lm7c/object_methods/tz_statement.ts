function run(): any { const log: any[] = []; const o: any = { set: (...a: any[]) => { log.push(a.length); }, delete: (...a: any[]) => { log.push(a.length); } }; o.set(1); o.delete(1, 2); o.set(1, 2, 3); o.set(1, 2); return log; }
export function probe(): string {
  return JSON.stringify(run());
}

function run(): any { const log: any[] = []; const o: any = { toString: (k: any) => 'first' + k }; const r = o.toString((o.toString = (k: any) => 'second' + k, log.push('arg'), 'x')); return [r, log, o.toString(1)]; }
export function probe(): string {
  return JSON.stringify(run());
}

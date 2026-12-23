function run(): any { let o: any = { toString: (k: any) => 'one' + k }; const r = o.toString((o = { toString: (k: any) => 'two' + k }, 'x')); return [r, o.toString('y')]; }
export function probe(): string {
  return JSON.stringify(run());
}

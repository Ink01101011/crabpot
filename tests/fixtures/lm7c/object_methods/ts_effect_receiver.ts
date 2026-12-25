function run(): any { let n = 0; const mk = (): any => { n++; return { toString: (k: any) => 'm' + k + n }; }; return [mk().toString(4), n]; }
export function probe(): string {
  return JSON.stringify(run());
}

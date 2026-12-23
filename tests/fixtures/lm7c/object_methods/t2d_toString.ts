function run(): any { const o = { toString: (...x: any[]) => 'O' + x.length + x[0] }; return [o.toString(16), o.toString(), o.toString(1, 2, 3)]; }
export function probe(): string {
  return JSON.stringify(run());
}

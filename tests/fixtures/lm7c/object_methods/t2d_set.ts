function run(): any { const o = { set: (...x: any[]) => 'O' + x.length + x[0] }; return [o.set(16), o.set(), o.set(1, 2, 3)]; }
export function probe(): string {
  return JSON.stringify(run());
}

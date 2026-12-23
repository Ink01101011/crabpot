function run(): any { const o = { call: (...x: any[]) => 'O' + x.length + x[0] }; return [o.call(16), o.call(), o.call(1, 2, 3)]; }
export function probe(): string {
  return JSON.stringify(run());
}

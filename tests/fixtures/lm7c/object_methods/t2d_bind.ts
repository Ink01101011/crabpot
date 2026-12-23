function run(): any { const o = { bind: (...x: any[]) => 'O' + x.length + x[0] }; return [o.bind(16), o.bind(), o.bind(1, 2, 3)]; }
export function probe(): string {
  return JSON.stringify(run());
}

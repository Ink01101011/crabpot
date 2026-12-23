function run(): any { const h: any = { a: { toString: (k: any) => 'h' + k } }; return [h.a.toString(3), h['a'].toString(4), h.a['toString'](5)]; }
export function probe(): string {
  return JSON.stringify(run());
}

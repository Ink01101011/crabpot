function run(): any { const o: any = { has: (a: any, b: any) => a === b, delete: (a: any, b: any) => a + b }; return [o.has(1, 1) ? 'y' : 'n', o.has(1, 2) && 3, !o.has(2, 2), o.delete(1, 2)]; }
export function probe(): string {
  return JSON.stringify(run());
}

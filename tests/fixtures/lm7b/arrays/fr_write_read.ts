function go(b: any, n: number): any { { const a: any[] = [0, 0]; a.push(1); } { const a = b; let s: any = 0; for (let i = 0; i < n; i++) { a[i] = 'x'; s = s + b[i]; } return s; } }
function run(): any { return go([1, 2, 3], 3); }
export function probe(): string {
  return JSON.stringify(run());
}

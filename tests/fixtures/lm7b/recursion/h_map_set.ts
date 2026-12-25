function f(n: number): any { const m = new Map(); if (n > 0) { m.set('k', f(n - 1)); m.set('l', [f(n - 1)]); } return m; }
function run(): any { return [f(2).get('k').size, f(2).get('l')[0].get('k').size]; }
export function probe(): string {
  return JSON.stringify(run());
}

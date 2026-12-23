function f(n: number): any { return n === 0 ? 'x' : [f(n - 1)]; }
function run(): any { const [a] = f(6); const [b] = a; const [c] = b; const [d] = c; const [e] = d; const [g] = e; return [g + 1, g.length, a.length]; }
export function probe(): string {
  return JSON.stringify(run());
}

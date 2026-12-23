function go(b: any, d: any): any { let n = 0; { const a: any[] = [0]; a.push(1); } { const a = d; for (let i = 0; i < b.length; i++) { n = n + b[i]; if (i < 5) { a.push(b[i]); } } } return [n, b.length]; }
function run(): any { const z = [1, 2]; return go(z, z); }
export function probe(): string {
  return JSON.stringify(run());
}

function go(): any { const out: any[] = []; { const a: any[] = [1, 2, 3]; const b = a; for (let i = 0; i < 3; i++) { a[i] = a[i] * 2; } out.push(b); } { const z: any[] = [1, 2]; const a = z; for (let i = 0; i < 2; i++) { a[i] = 'w' + z[i]; out.push(z[i]); } a.push('p'); out.push(z, z.length); } return out; }
function run(): any { return go(); }
export function probe(): string {
  return JSON.stringify(run());
}

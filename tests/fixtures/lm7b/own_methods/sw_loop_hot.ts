class T { n = 0; push(x: any) { this.n += x; return 'p'; } set(a: any, b: any) { this.n += b; return 's'; } get(a: any) { return 'g' + a; } has(a: any) { return 'h' + a; } }
function go(r: any): any { const out: any[] = []; for (let i = 0; i < 2; i++) { const k = 'k' + i; r.push(i); r.set(k, i); out.push(r.push(i), r.get(k), r.has(k), r.set(k, i)); } return [out, r.n]; }
function run(): any { return go(new T()); }
export function probe(): string {
  return JSON.stringify(run());
}

function run(): any { const out: any[] = []; for (const [w] of Object.entries({ a: 1, b: 2 })) { out.push(w); } for (const [w] of ['x', 'y'].entries()) { out.push(w); } return out; }
export function probe(): string {
  return JSON.stringify(run());
}

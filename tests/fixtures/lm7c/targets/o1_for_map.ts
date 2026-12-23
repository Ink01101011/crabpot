function run(): any { const out: any[] = []; for (const [w] of new Map([['a', 1], ['b', 2]])) { out.push(w); } for (const [w] of new Set([['s']])) { out.push(w); } return out; }
export function probe(): string {
  return JSON.stringify(run());
}

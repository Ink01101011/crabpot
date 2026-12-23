const out: any[] = [];
for (const [w] of [['a'], ['b']]) { out.push(w); }
function run(): any { return out; }
export function probe(): string {
  return JSON.stringify(run());
}

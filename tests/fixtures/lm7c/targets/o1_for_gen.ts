function* g(): any { for (const [w] of [['a'], ['b']]) { yield w; } }
function run(): any { return [...g()]; }
export function probe(): string {
  return JSON.stringify(run());
}

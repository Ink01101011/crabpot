function run(): any { const fs: any[] = []; for (const [w] of [['a'], ['b']]) { fs.push(() => w); } return fs.map((f) => f()); }
export function probe(): string {
  return JSON.stringify(run());
}

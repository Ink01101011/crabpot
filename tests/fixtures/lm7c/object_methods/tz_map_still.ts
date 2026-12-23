function go(m: any): any { m.set('k'); m.set('j', 1); return [m.has('k'), m.get('k') === undefined, m.delete('j'), m.size]; }
function run(): any { const o: any = { set: () => 1, has: () => 2 }; return [go(new Map()), o.set(1)]; }
export function probe(): string {
  return JSON.stringify(run());
}

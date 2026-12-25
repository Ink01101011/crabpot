function run(): any { const xs = [['a'], ['b']]; return [xs.map(([w]) => w), xs.filter(([w]) => w === 'a'), xs.some(([w]) => w === 'b'), xs.find(([w]) => w === 'b'), xs.reduce((a: any, [w]) => a + w, ''), xs.sort(([a], [b]) => (a < b ? 1 : -1))]; }
export function probe(): string {
  return JSON.stringify(run());
}

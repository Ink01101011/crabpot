function go(x: any): any { const [w] = x; return w; }
function run(): any { return [go([['kk']]), go(['kk']), go('mn'), go(new Set([4])), go([])]; }
export function probe(): string {
  return JSON.stringify(run());
}

class T { startsWith(...x: any[]) { return 'T' + x.length; } }
function go(r: any): any { return [r.startsWith('a'), r.startsWith('a', 1), r.endsWith('b')]; }
function run(): any { return [go('ab'), go('b'), new T().startsWith(1, 2)]; }
export function probe(): string {
  return JSON.stringify(run());
}

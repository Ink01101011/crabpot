function go(s: any): any { return [s.trim(), s.split(','), s.includes('b')]; }
function run(): any { class K { trim() { return 't'; } split(x: any) { return 'p'; } includes(x: any) { return 'i'; } } return [go('a,b '), go(new K())]; }
export function probe(): string {
  return JSON.stringify(run());
}

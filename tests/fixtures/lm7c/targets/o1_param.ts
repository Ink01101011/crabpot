function f([w]: any): any { return w; }
const g = ([w]: any) => w;
const h = function ([w]: any): any { return w; };
class K { m([w]: any) { return w; } }
function run(): any { return [f([['a']]), g([['b']]), h([['c']]), new K().m([['d']]), f('xy')]; }
export function probe(): string {
  return JSON.stringify(run());
}

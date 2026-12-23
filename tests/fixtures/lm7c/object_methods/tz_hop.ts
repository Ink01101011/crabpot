function go(r: any): any { return [r.hasOwnProperty('a'), r.hasOwnProperty('b'), r.propertyIsEnumerable('a')]; }
function run(): any { const fake: any = { hasOwnProperty: (k: any) => 'mine' + k, a: 1 }; const n: any = Object.create(null); n.a = 1; let e = ''; try { go(n); } catch (x: any) { e = x.message; } return [go(fake), go({ a: 1 }), go([1]), go('ab'), e]; }
export function probe(): string {
  return JSON.stringify(run());
}

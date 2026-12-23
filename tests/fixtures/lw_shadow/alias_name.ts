// A nearer binding of an alias's own name is not the alias, and an entries arrow reads the module's `Object`.
const M = Map;
const own: any = function M(this: any, x: any): any {
  if (x) return typeof M + (M === x);
  return 'own';
};
const Object: any = { entries(_x: any): any { return [['q', 1]]; } };
const pairs = (v: any) => Object.entries(v);
export function probe(): string {
  const m = new Map<any, any>(pairs({ a: 1 }));
  return JSON.stringify([own(own), own(M), own(0), new M([[1, 2]]).size, m.has('q'), m.has('a')]);
}

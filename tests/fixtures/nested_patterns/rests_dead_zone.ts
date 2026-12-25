const x = 'mod';
function f({ q: { a = x } = {} as any }: any, [b = x]: any = [], ...[c = x]: any[]) { const x = 2; return [a, b, c, x]; }
export function probe() {
  const w = [1]; const v: any = {};
  const { a = w.map(([p]: any) => 1).length, b = 3 } = { b: 4, a: 5 } as any;
  return JSON.stringify([f({}), a, b, x, v]);
}
